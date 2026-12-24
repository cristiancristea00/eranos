//! Settling up: turning balances into payments between members.
//!
//! Every strategy pays out exactly the members' net balances: what a member
//! pays less what they receive is what they owe. The strategies differ in how
//! many payments they need and how much work that takes, and all but
//! [`SettlementStrategy::Direct`] have a member only pay or only receive.
//!
//! An internal crate of eranos: depend on `eranos`, which re-exports the
//! types callers use. [`Settlements`], the group's cache of plans,
//! [`settle`], and [`settle_async`] are the group's, and the facade does not
//! re-export them; nor does it re-export [`FromSettlementError`] and
//! [`FromSettlementStrategy`], through which a crate that tells every variant
//! apart converts a failure or a strategy without the wildcard arm a `match`
//! outside this crate would need.
#![forbid(unsafe_code)]
#![doc(test(attr(deny(warnings))))]

mod adaptive;
mod direct;
mod error;
mod greedy;
mod minimum;
mod opposites;

use std::future::Future;
use std::sync::OnceLock;

use eranos_core::MemberId;
use eranos_core::cooperative::Cooperative;
use eranos_ledger::{Ledger, MemberPair, MemberSummary};
use eranos_money::{CurrencyCode, Money};

pub use error::{FromSettlementError, SettlementError};

/// How `ExpenseGroup::settlement` turns balances into payments.
///
/// There is no default: the strategies trade the number of payments against
/// computation time, and the caller chooses; an app that wants the fewest
/// payments without risking a long computation chooses
/// [`Adaptive`](Self::Adaptive). `n` below is the number of members with a
/// non-zero balance.
///
/// # Examples
///
/// ```
/// use eranos::{CurrencyCode, CalendarDate, ExpenseGroup, Member, Money, SettlementStrategy, Transfer};
///
/// let mut group = ExpenseGroup::builder("Flat", CurrencyCode::EUR).build()?;
/// let ana = group.add_member(Member::builder("Ana").build()?)?;
/// let bob = group.add_member(Member::builder("Bob").build()?)?;
/// let day = CalendarDate::new(2026, 9, 23)?;
/// // Bob paid Ana 20.00 too much.
/// group.add_transfer(Transfer::builder(bob, ana, Money::parse("20.00", CurrencyCode::EUR)?, day).build()?)?;
///
/// for &strategy in SettlementStrategy::all() {
///     let settlement = group.settlement(strategy)?;
///     assert_eq!(settlement.payments().len(), 1);
///     assert_eq!(settlement.payments()[0].sender(), ana);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SettlementStrategy {
    /// The fewest payments while they are quick to find, Greedy's beyond.
    ///
    /// Exact opposite balances are paired first. When at most 20 balances are
    /// left, the exact solver settles them and the plan is the one
    /// [`MinimumTransfers`](Self::MinimumTransfers) gives; when more are left,
    /// or when the solver's table of 2ⁿ bytes cannot be allocated, the plan is
    /// the one [`Greedy`](Self::Greedy) gives. [`SettlementPlan::strategy`] names
    /// the strategy whose plan it is. It never fails, and it yields only while
    /// the exact solver fills its table.
    ///
    /// Within the limit it takes the time of
    /// [`MinimumTransfers`](Self::MinimumTransfers) for at most 20 balances
    /// and a table of at most 1 MiB, and beyond it the time of
    /// [`Greedy`](Self::Greedy).
    ///
    /// The limit is part of the numbers the library promises: another limit
    /// would give some groups other payments, so it changes only in a
    /// breaking release.
    Adaptive,
    /// The fewest payments possible.
    ///
    /// Finding them is NP-hard, and this solves it exactly: exact opposite
    /// balances are paired first (always optimal), then a dynamic program
    /// over all subsets of the remaining `n` balances finds the largest
    /// number of groups that each sum to zero; every such group settles with
    /// one payment fewer than its size. It needs O(2ⁿ·n) time and 2ⁿ bytes
    /// of memory, with no size limit, so every extra open balance doubles
    /// both: 20 balances take 1 MiB and 30 take 1 GiB. The operating system
    /// may end the process before an allocation fails, so
    /// prefer [`Adaptive`](Self::Adaptive), which settles large groups
    /// greedily.
    MinimumTransfers,
    /// The largest debtor pays the largest creditor, repeatedly, after exact
    /// opposites pay each other where that saves a payment.
    ///
    /// Two plans are computed: the largest debtor paying the largest creditor
    /// throughout, and the same after every debtor who owes exactly what a
    /// creditor is owed has paid them; the one with fewer payments is kept,
    /// the first on a tie. O(n log n) time and at most n − 1 payments,
    /// within 3/2 of [`MinimumTransfers`](Self::MinimumTransfers) and
    /// usually as few, but not always.
    Greedy,
    /// No simplification: everyone pays back the people who paid for them.
    ///
    /// Every participant owes every payer of each expense their share of what
    /// that payer paid; the debts between each pair of members are netted
    /// across all entries. Each payment traces back to shared expenses, at
    /// the cost of up to one payment per pair, and of members who pay one
    /// person and are paid by another. O(p) time for p pairs with a debt,
    /// which the group keeps current as entries change.
    Direct,
}

impl SettlementStrategy {
    /// Every strategy, in the order they are declared.
    #[must_use]
    pub const fn all() -> &'static [Self] {
        &[
            Self::Adaptive,
            Self::MinimumTransfers,
            Self::Greedy,
            Self::Direct,
        ]
    }
}

/// Builds a value from a [`SettlementStrategy`], one method per strategy.
pub trait FromSettlementStrategy: Sized {
    /// The value for the adaptive strategy.
    fn adaptive() -> Self;

    /// The value for the strategy of the fewest payments.
    fn minimum_transfers() -> Self;

    /// The value for the greedy strategy.
    fn greedy() -> Self;

    /// The value for the direct strategy.
    fn direct() -> Self;

    /// The value for `strategy`, from the method of its variant.
    #[must_use]
    fn from_settlement_strategy(strategy: SettlementStrategy) -> Self {
        match strategy {
            SettlementStrategy::Adaptive => Self::adaptive(),
            SettlementStrategy::MinimumTransfers => Self::minimum_transfers(),
            SettlementStrategy::Greedy => Self::greedy(),
            SettlementStrategy::Direct => Self::direct(),
        }
    }
}

/// The payments that settle a group, all in the group currency.
///
/// Recording every payment as a transfer, with
/// `Transfer::builder_from_payment`, brings every balance to zero.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettlementPlan {
    payments: Vec<Payment>,
    strategy: SettlementStrategy,
}

impl SettlementPlan {
    /// The payments, ordered by payer and then by recipient.
    #[must_use]
    pub fn payments(&self) -> &[Payment] {
        &self.payments
    }

    /// The number of payments.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.payments.len()
    }

    /// Whether everyone is already settled.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.payments.is_empty()
    }

    /// The strategy that produced the payments: the one asked for, or, when
    /// [`SettlementStrategy::Adaptive`] was, the one whose plan it chose,
    /// [`SettlementStrategy::MinimumTransfers`] or
    /// [`SettlementStrategy::Greedy`].
    #[must_use]
    pub const fn strategy(&self) -> SettlementStrategy {
        self.strategy
    }
}

/// One payment of a [`SettlementPlan`]: `sender` pays `amount` to `receiver`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Payment {
    members: MemberPair,
    amount: Money,
}

impl Payment {
    /// The member who pays.
    #[must_use]
    pub const fn sender(&self) -> MemberId {
        self.members.from
    }

    /// The member who is paid.
    #[must_use]
    pub const fn receiver(&self) -> MemberId {
        self.members.to
    }

    /// The amount, in the group currency.
    #[must_use]
    pub const fn amount(&self) -> Money {
        self.amount
    }
}

/// Two members by their positions in a list of members in identifier order:
/// the member who pays, then the member paid. The direct strategy names every
/// member of the summary, and the others those with an open balance.
/// Positions compare as the identifiers do, at the cost of two integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Positions {
    from: usize,
    to: usize,
}

/// A payment in minor units between two members named by their positions,
/// before it becomes a [`Payment`] in the group currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Flow {
    members: Positions,
    amount: i64,
}

impl Flow {
    /// The payment this flow makes, in `currency`, between the members of
    /// `members` at its positions; none for a position past their end, which
    /// no strategy writes, since each names only the balances it was given.
    fn into_payment(self, members: &[MemberId], currency: CurrencyCode) -> Option<Payment> {
        members
            .get(self.members.from)
            .zip(members.get(self.members.to))
            .map(|(&from, &to)| Payment {
                members: MemberPair { from, to },
                amount: Money::from_minor_units(self.amount, currency),
            })
    }
}

/// The payments of one strategy, in minor units, and the strategy whose
/// plan they are.
#[derive(Debug)]
struct Plan {
    flows: Vec<Flow>,
    strategy: SettlementStrategy,
}

/// A member's net balance in minor units while it is open: positive when the
/// member is owed, negative when they owe. The member is named by their
/// position among the open balances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OpenBalance {
    member: usize,
    net: i64,
}

/// One settlement per strategy, computed on first request and kept until
/// the balances change.
///
/// The cache holds no ledger: its owner asks with the same ledger every
/// time and clears it whenever a balance changes, as the group does. A plan
/// is kept once it is computed, never while it is: no request waits for
/// another's computation, and one dropped before it completes keeps
/// nothing. A refusal is never kept: the exact solver's table, which the
/// allocator refused, may fit on a later request.
#[derive(Debug, Clone, Default)]
pub struct Settlements {
    adaptive: OnceLock<SettlementPlan>,
    minimum_transfers: OnceLock<SettlementPlan>,
    greedy: OnceLock<SettlementPlan>,
    direct: OnceLock<SettlementPlan>,
}

impl Settlements {
    /// The settlement of `ledger` by `strategy`, computed the first time it
    /// is asked for.
    ///
    /// # Errors
    ///
    /// As for [`settle`], computed on every request that fails.
    pub fn get(
        &self,
        strategy: SettlementStrategy,
        ledger: &Ledger,
    ) -> Result<&SettlementPlan, SettlementError> {
        self.get_async(strategy, ledger).complete()
    }

    /// The settlement of `ledger` by `strategy`, computed with
    /// [`settle_async`] the first time it is asked for.
    ///
    /// # Errors
    ///
    /// As for [`settle`], computed on every request that fails.
    pub fn get_async(
        &self,
        strategy: SettlementStrategy,
        ledger: &Ledger,
    ) -> Cooperative<impl Future<Output = Result<&SettlementPlan, SettlementError>> + Send> {
        let slot = self.slot(strategy);
        Cooperative::new(async move {
            if let Some(kept) = slot.get() {
                return Ok(kept);
            }
            let computed = settle_async(strategy, ledger).await?;
            // Of two requests computing at once, the first to complete
            // keeps its plan, which equals the other's.
            Ok(slot.get_or_init(|| computed))
        })
    }

    /// Drops every kept settlement.
    pub fn clear(&mut self) {
        self.adaptive.take();
        self.minimum_transfers.take();
        self.greedy.take();
        self.direct.take();
    }

    const fn slot(&self, strategy: SettlementStrategy) -> &OnceLock<SettlementPlan> {
        match strategy {
            SettlementStrategy::Adaptive => &self.adaptive,
            SettlementStrategy::MinimumTransfers => &self.minimum_transfers,
            SettlementStrategy::Greedy => &self.greedy,
            SettlementStrategy::Direct => &self.direct,
        }
    }
}

/// Settles the balances of `ledger` with `strategy`.
///
/// # Errors
///
/// [`SettlementError::OutOfMemory`] when the exact solver's table does not
/// fit in memory, for [`SettlementStrategy::MinimumTransfers`] only:
/// [`SettlementStrategy::Adaptive`] settles greedily instead.
pub fn settle(
    strategy: SettlementStrategy,
    ledger: &Ledger,
) -> Result<SettlementPlan, SettlementError> {
    settle_async(strategy, ledger).complete()
}

/// Settles the balances of `ledger` with `strategy`, yielding as it works.
///
/// The exact solver yields while it fills its table, for the adaptive
/// strategy's exact plans and for the fewest payments; the greedy and direct
/// strategies never yield.
///
/// # Errors
///
/// As for [`settle`].
pub fn settle_async(
    strategy: SettlementStrategy,
    ledger: &Ledger,
) -> Cooperative<impl Future<Output = Result<SettlementPlan, SettlementError>> + Send + '_> {
    Cooperative::new(settle_paced(strategy, ledger))
}

/// The computation of [`settle_async`].
async fn settle_paced(
    strategy: SettlementStrategy,
    ledger: &Ledger,
) -> Result<SettlementPlan, SettlementError> {
    let currency = ledger.currency();
    let Plan {
        mut flows,
        strategy: computed_by,
    } = match strategy {
        SettlementStrategy::Adaptive => adaptive::settle(&balances(ledger)).await,
        SettlementStrategy::MinimumTransfers => Plan {
            flows: minimum::settle(&balances(ledger)).await?,
            strategy,
        },
        SettlementStrategy::Greedy => Plan {
            flows: greedy::settle(&balances(ledger)),
            strategy,
        },
        SettlementStrategy::Direct => Plan {
            flows: direct::settle(ledger.debts()),
            strategy,
        },
    };
    // By payer, then recipient, as `SettlementPlan::payments` promises, since
    // positions follow the identifiers. The direct strategy makes one payment
    // per pair of members, and every other clears a debtor or a creditor with
    // every payment, so each pays a pair of members at most once, and the pair
    // alone orders the flows.
    flows.sort_unstable_by_key(|flow| flow.members);
    let mut members: Vec<MemberId> = Vec::with_capacity(ledger.summary().members().len());

    if SettlementStrategy::Direct == strategy {
        members.extend(ledger.summary().members().map(|member| member.member()));
    } else {
        members.extend(open(ledger).map(|member| member.member()));
    }

    let mut payments = Vec::with_capacity(flows.len());
    payments.extend(
        flows
            .into_iter()
            .filter_map(|flow| flow.into_payment(&members, currency)),
    );
    Ok(SettlementPlan {
        payments,
        strategy: computed_by,
    })
}

/// The members of `ledger` with a non-zero net balance, in identifier
/// order, whose positions name them in the open balances.
fn open(ledger: &Ledger) -> impl Iterator<Item = MemberSummary> + '_ {
    ledger
        .summary()
        .members()
        .filter(|member| 0 != member.net().minor_units())
}

/// The open balances of `ledger`, each naming its member by their position
/// among them.
fn balances(ledger: &Ledger) -> Vec<OpenBalance> {
    let mut balances = Vec::with_capacity(ledger.summary().members().len());
    balances.extend(
        open(ledger)
            .enumerate()
            .map(|(position, member)| OpenBalance {
                member: position,
                net: member.net().minor_units(),
            }),
    );

    balances
}

#[cfg(test)]
mod tests;
