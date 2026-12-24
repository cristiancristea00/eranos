//! The group's totals and balances, kept current with every change.
//!
//! Every mutation of a group becomes one [`Change`], which the ledger takes
//! whole or not at all. It sums in 128-bit arithmetic, which no group's
//! entries overflow, so it adds every amount first, checks the values that
//! moved against the range of an amount, and takes the change back, exactly,
//! when one is outside it.
//!
//! An internal crate of eranos: depend on `eranos`, which re-exports the
//! types callers use. [`Ledger`], [`Change`], [`Posting`], [`Tally`], the
//! pair types, and the functions that make and fill a [`MemberShare`] are the
//! machinery the group writes through, and the facade does not
//! re-export them; nor does it re-export [`FromBalance`], through which a crate that
//! tells every standing apart converts a balance without the wildcard arm a
//! `match` outside this crate would need.
#![forbid(unsafe_code)]
#![doc(test(attr(deny(warnings))))]

mod table;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fmt;

use eranos_core::{CategoryId, CategoryKey, MemberId};
use eranos_money::{CurrencyCode, Money, MoneyError};

use crate::table::{Slot, Table};

/// The group's running totals, in the group currency.
///
/// Updated in place by every change to the group's entries, so reading it
/// never recomputes anything.
///
/// # Examples
///
/// ```
/// use eranos::{Balance, CurrencyCode, CalendarDate, Expense, ExpenseGroup, Member, Money, Split};
///
/// let mut group = ExpenseGroup::builder("Weekend", CurrencyCode::EUR).build()?;
/// let ana = group.add_member(Member::builder("Ana").build()?)?;
/// let bob = group.add_member(Member::builder("Bob").build()?)?;
/// let (amount, day) = (Money::parse("30.00", CurrencyCode::EUR)?, CalendarDate::new(2026, 9, 23)?);
/// group.add_expense(Expense::builder("Groceries", amount, ana, Split::equal([ana, bob]), day).build()?)?;
///
/// let summary = group.summary();
/// assert_eq!(summary.total_spent(), Money::parse("30.00", CurrencyCode::EUR)?);
/// assert_eq!(summary.member(ana).paid(), Money::parse("30.00", CurrencyCode::EUR)?);
/// assert_eq!(summary.member(ana).balance(), Balance::GetsBack(Money::parse("15.00", CurrencyCode::EUR)?));
/// assert_eq!(summary.member(bob).balance(), Balance::Owes(Money::parse("15.00", CurrencyCode::EUR)?));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct Summary {
    currency: CurrencyCode,
    total_spent: i128,
    // Rows whose values are all zero are removed, so the tables hold the same
    // rows for the same totals, however they were reached.
    members: Table<MemberId, MemberRow>,
    categories: Table<CategoryKey, i128>,
}

impl Summary {
    const fn new(currency: CurrencyCode) -> Self {
        Self {
            currency,
            total_spent: 0,
            members: Table::new(),
            categories: Table::new(),
        }
    }

    /// The sum of every expense's total (amount plus tip); transfers are not
    /// spending and do not count.
    #[must_use]
    pub fn total_spent(&self) -> Money {
        self.money(self.total_spent)
    }

    /// The totals of every member with a non-zero total, ordered by member;
    /// each names its member.
    pub fn members(&self) -> impl ExactSizeIterator<Item = MemberSummary> + '_ {
        self.members
            .iter()
            .map(|member| self.member_summary(member.key, &member.row.totals))
    }

    /// The totals of one member; all zero for a member without entries.
    #[must_use]
    pub fn member(&self, member: MemberId) -> MemberSummary {
        self.members.get(&member).map_or_else(
            || self.member_summary(member, &Totals::default()),
            |row| self.member_summary(member, &row.totals),
        )
    }

    /// The spending of every category with expenses: Uncategorised first,
    /// then the others in identifier order.
    pub fn category_totals(&self) -> impl ExactSizeIterator<Item = CategoryTotal> + '_ {
        self.categories.iter().map(|category| CategoryTotal {
            category: category.key.id(),
            total: self.money(category.row),
        })
    }

    /// The spending in one category.
    #[must_use]
    pub fn category_total(&self, category: CategoryId) -> Money {
        self.money(
            self.categories
                .get(&CategoryKey::new(category))
                .copied()
                .unwrap_or_default(),
        )
    }

    /// One member's share of the spending in every category they have
    /// expenses in: Uncategorised first, then the others in identifier
    /// order.
    pub fn member_category_totals(
        &self,
        member: MemberId,
    ) -> impl Iterator<Item = CategoryTotal> + '_ {
        let mut filed = self
            .members
            .get(&member)
            .map_or_else(Default::default, |row| row.categories.iter())
            .peekable();

        // The member's rows follow the order of the categories, so one walk
        // of both finds the identifier of each.
        self.categories.iter().filter_map(move |category| {
            filed
                .next_if(|filed| category.slot == filed.category)
                .map(|filed| CategoryTotal {
                    category: category.key.id(),
                    total: self.money(filed.total),
                })
        })
    }

    /// One member's share of the spending in one category.
    #[must_use]
    pub fn member_category_total(&self, member: MemberId, category: CategoryId) -> Money {
        let filed = self
            .categories
            .slot(&CategoryKey::new(category))
            .zip(self.members.get(&member))
            .and_then(|(slot, row)| row.categories.iter().find(|filed| slot == filed.category));

        self.money(filed.map_or(0, |filed| filed.total))
    }

    /// `minor_units` of the group currency.
    fn money(&self, minor_units: i128) -> Money {
        Money::from_minor_units(narrow(minor_units), self.currency)
    }

    /// The totals of `member` as callers read them.
    fn member_summary(&self, member: MemberId, totals: &Totals) -> MemberSummary {
        MemberSummary {
            member,
            paid: narrow(totals.paid),
            share: narrow(totals.share),
            sent: narrow(totals.sent),
            received: narrow(totals.received),
            net: narrow(totals.net()),
            currency: self.currency,
        }
    }
}

impl PartialEq for Summary {
    /// Summaries are equal when their totals are; the slots of the rows
    /// depend on the order the entries came in.
    fn eq(&self, other: &Self) -> bool {
        self.currency == other.currency
            && self.total_spent == other.total_spent
            && self.members().eq(other.members())
            && self.category_totals().eq(other.category_totals())
            && self.members.iter().all(|member| {
                self.member_category_totals(member.key)
                    .eq(other.member_category_totals(member.key))
            })
    }
}

impl Eq for Summary {}

/// One member's totals in the group currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberSummary {
    member: MemberId,
    paid: i64,
    share: i64,
    sent: i64,
    received: i64,
    net: i64,
    currency: CurrencyCode,
}

impl MemberSummary {
    /// The member the totals belong to.
    #[must_use]
    pub const fn member(&self) -> MemberId {
        self.member
    }

    /// What the member paid towards expenses.
    #[must_use]
    pub const fn paid(&self) -> Money {
        Money::from_minor_units(self.paid, self.currency)
    }

    /// The member's share of the expenses: what they consumed.
    #[must_use]
    pub const fn share(&self) -> Money {
        Money::from_minor_units(self.share, self.currency)
    }

    /// What the member transferred to others.
    #[must_use]
    pub const fn sent(&self) -> Money {
        Money::from_minor_units(self.sent, self.currency)
    }

    /// What others transferred to the member.
    #[must_use]
    pub const fn received(&self) -> Money {
        Money::from_minor_units(self.received, self.currency)
    }

    /// `paid − share + sent − received`: positive when the group owes the
    /// member, negative when the member owes the group.
    #[must_use]
    pub const fn net(&self) -> Money {
        Money::from_minor_units(self.net, self.currency)
    }

    /// The net amount as a [`Balance`].
    #[must_use]
    pub const fn balance(&self) -> Balance {
        let net = self.net;
        match net.signum() {
            // The ledger keeps every value above i64::MIN, so negating fits.
            -1 => Balance::Owes(Money::from_minor_units(-net, self.currency)),
            1 => Balance::GetsBack(Money::from_minor_units(net, self.currency)),
            _ => Balance::Settled,
        }
    }
}

/// The spending in one category, of the whole group or of one member, in
/// the group currency.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CategoryTotal {
    category: CategoryId,
    total: Money,
}

impl CategoryTotal {
    /// The category.
    #[must_use]
    pub const fn category(self) -> CategoryId {
        self.category
    }

    /// The spending in it.
    #[must_use]
    pub const fn total(self) -> Money {
        self.total
    }
}

/// Where a member stands with the group.
///
/// The text form is `owes 12.00 EUR`, `settled`, or `gets back 12.00 EUR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Balance {
    /// The member owes this much to the others.
    Owes(Money),
    /// The member owes nothing and is owed nothing.
    Settled,
    /// The others owe this much to the member.
    GetsBack(Money),
}

impl fmt::Display for Balance {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Owes(amount) => write!(formatter, "owes {amount}"),
            Self::Settled => formatter.write_str("settled"),
            Self::GetsBack(amount) => write!(formatter, "gets back {amount}"),
        }
    }
}

/// Builds a value from a [`Balance`], one method per standing.
pub trait FromBalance: Sized {
    /// The value for a member who owes the others `amount`.
    fn owes(amount: Money) -> Self;

    /// The value for a member who owes nothing and is owed nothing.
    fn settled() -> Self;

    /// The value for a member the others owe `amount`.
    fn gets_back(amount: Money) -> Self;

    /// The value for `balance`, from the method of its variant.
    #[must_use]
    fn from_balance(balance: Balance) -> Self {
        match balance {
            Balance::Owes(amount) => Self::owes(amount),
            Balance::Settled => Self::settled(),
            Balance::GetsBack(amount) => Self::gets_back(amount),
        }
    }
}

/// How one expense divides, in the group currency.
///
/// # Examples
///
/// ```
/// use eranos::{CurrencyCode, CalendarDate, Expense, ExpenseGroup, Member, Money, Split};
///
/// let mut group = ExpenseGroup::builder("Trip", CurrencyCode::EUR).build()?;
/// let ana = group.add_member(Member::builder("Ana").build()?)?;
/// let bob = group.add_member(Member::builder("Bob").build()?)?;
/// let carol = group.add_member(Member::builder("Carol").build()?)?;
/// let (amount, day) = (Money::parse("10.00", CurrencyCode::EUR)?, CalendarDate::new(2026, 9, 23)?);
/// let everyone = Split::equal([ana, bob, carol]);
/// let taxi = group.add_expense(Expense::builder("Taxi", amount, ana, everyone, day).build()?)?;
///
/// let shares = group.expense_shares(taxi).expect("the expense was just added");
/// let cents: Vec<i64> = shares.members().iter().map(|share| share.share().minor_units()).collect();
/// assert_eq!(cents.iter().sum::<i64>(), 1000); // 3.34 + 3.33 + 3.33 in some order
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpenseShares {
    /// Sorted by member.
    pub(crate) members: Vec<MemberShare>,
    pub(crate) total: Money,
    pub(crate) tip: Money,
}

impl ExpenseShares {
    /// What every involved member paid and consumed, ordered by member.
    #[must_use]
    pub fn members(&self) -> &[MemberShare] {
        &self.members
    }

    /// What one member paid and consumed; `None` when the expense does not
    /// involve them.
    #[must_use]
    pub fn member(&self, member: MemberId) -> Option<&MemberShare> {
        self.members
            .binary_search_by(|share| share.member.cmp(&member))
            .ok()
            .and_then(|index| self.members.get(index))
    }

    /// The expense's total (amount plus tip).
    #[must_use]
    pub const fn total(&self) -> Money {
        self.total
    }

    /// The part of the total that is tip.
    #[must_use]
    pub const fn tip(&self) -> Money {
        self.tip
    }
}

/// What one member paid towards and consumed of one expense.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemberShare {
    member: MemberId,
    paid: i64,
    share: i64,
    currency: CurrencyCode,
}

impl MemberShare {
    /// The member.
    #[must_use]
    pub const fn member(&self) -> MemberId {
        self.member
    }

    /// What the member paid.
    #[must_use]
    pub const fn paid(&self) -> Money {
        Money::from_minor_units(self.paid, self.currency)
    }

    /// What the member consumed, their tip portion included.
    #[must_use]
    pub const fn share(&self) -> Money {
        Money::from_minor_units(self.share, self.currency)
    }
}

/// Returns the share of `member`, who consumed `share` minor units of
/// `currency` and paid nothing.
///
/// This, [`set_paid`], and [`set_share`] are the resolution's, which works out
/// an expense's shares in the list that becomes its [`ExpenseShares`].
#[must_use]
pub const fn unpaid_share(member: MemberId, share: i64, currency: CurrencyCode) -> MemberShare {
    MemberShare {
        member,
        paid: 0,
        share,
        currency,
    }
}

/// Sets what the member of `share` paid, in minor units.
pub const fn set_paid(share: &mut MemberShare, paid: i64) {
    share.paid = paid;
}

/// Sets what the member of `share` consumed, in minor units.
pub const fn set_share(share: &mut MemberShare, consumed: i64) {
    share.share = consumed;
}

/// Two members in a direction: `from` owes or pays `to`.
// Derived: by `from`, then `to`. The derived comparisons are `#[inline]`,
// which the crates above need: they sort and search by pair, and without the
// attribute each comparison is a call into this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MemberPair {
    /// The member who owes or pays.
    pub from: MemberId,
    /// The member who is owed or paid.
    pub to: MemberId,
}

impl MemberPair {
    /// The same two members the other way round.
    #[must_use]
    pub const fn reversed(self) -> Self {
        Self {
            from: self.to,
            to: self.from,
        }
    }
}

/// An amount one member owes another.
///
/// It names each by their position in a list of members, the
/// [`members`](ExpenseShares::members) of an expense or those of a
/// [`Summary`], since a member's identifier takes 64 bytes and positions
/// compare as the identifiers do, at the cost of two integers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Debt {
    /// The position of the member who owes.
    from: u32,
    /// The position of the member who is owed.
    to: u32,
    /// The amount, in minor units of the group currency.
    amount: i64,
}

impl Debt {
    /// What the member at the position `from` owes the one at `to`.
    #[must_use]
    pub fn new(from: usize, to: usize, amount: i64) -> Self {
        // No list of members that fits in memory has 2^32 of them.
        let narrow = |position| u32::try_from(position).unwrap_or(u32::MAX);

        Self {
            from: narrow(from),
            to: narrow(to),
            amount,
        }
    }

    /// The position of the member who owes.
    #[must_use]
    pub fn from(self) -> usize {
        usize::try_from(self.from).unwrap_or(usize::MAX)
    }

    /// The position of the member who is owed.
    #[must_use]
    pub fn to(self) -> usize {
        usize::try_from(self.to).unwrap_or(usize::MAX)
    }

    /// The amount, in minor units of the group currency.
    #[must_use]
    pub const fn amount(self) -> i64 {
        self.amount
    }
}

/// A [`Debt`] with the members it names: `members.from` owes `members.to`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PairDebt {
    /// Who owes whom.
    pub members: MemberPair,
    /// The amount, in minor units of the group currency.
    pub amount: i64,
}

/// An expense divided in the group currency: the shares callers read, and
/// what each participant owes each payer, which only the direct settlement
/// reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedExpense {
    /// What every involved member paid and consumed.
    pub shares: ExpenseShares,
    /// What each participant owes each payer, for the direct settlement.
    debts: Debts,
}

/// The debts an expense leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Debts {
    /// Every other member owes the one at this position, who paid alone, their
    /// share, so the shares hold the debts already.
    ToOnePayer(usize),
    /// What each participant owes each of several payers, payer by payer.
    Listed(Vec<Debt>),
}

impl ResolvedExpense {
    /// Returns the expense that several members paid, with these debts and, in
    /// `members`, sorted by member, what each involved member paid and
    /// consumed.
    #[must_use]
    pub const fn new(
        members: Vec<MemberShare>,
        total: Money,
        tip: Money,
        debts: Vec<Debt>,
    ) -> Self {
        Self {
            shares: ExpenseShares {
                members,
                total,
                tip,
            },
            debts: Debts::Listed(debts),
        }
    }

    /// Returns the expense that the member at the position `payer` of
    /// `members` paid alone, so that every other member owes them their share;
    /// `members` as for [`new`](Self::new).
    #[must_use]
    pub const fn paid_by_one(
        members: Vec<MemberShare>,
        total: Money,
        tip: Money,
        payer: usize,
    ) -> Self {
        Self {
            shares: ExpenseShares {
                members,
                total,
                tip,
            },
            debts: Debts::ToOnePayer(payer),
        }
    }

    /// What each participant owes each payer, payer by payer.
    pub fn debts(&self) -> impl Iterator<Item = PairDebt> {
        let member = |position| self.shares.members.get(position).map(MemberShare::member);

        self.debts_by_position().filter_map(move |debt| {
            member(debt.from())
                .zip(member(debt.to()))
                .map(|(from, to)| PairDebt {
                    members: MemberPair { from, to },
                    amount: debt.amount,
                })
        })
    }

    /// What each participant owes each payer, payer by payer, each member by
    /// their position in the shares.
    fn debts_by_position(&self) -> impl Iterator<Item = Debt> {
        let (payer, listed) = match &self.debts {
            Debts::ToOnePayer(payer) => (Some(*payer), [].as_slice()),
            Debts::Listed(debts) => (None, debts.as_slice()),
        };
        let owed_to = move |creditor| {
            self.shares
                .members
                .iter()
                .enumerate()
                .filter(move |&(position, share)| creditor != position && 0 != share.share)
                .map(move |(position, share)| Debt::new(position, creditor, share.share))
        };

        payer
            .into_iter()
            .flat_map(owed_to)
            .chain(listed.iter().copied())
    }
}

/// What the ledger keeps about one member.
#[derive(Debug, Clone, Default)]
struct MemberRow {
    totals: Totals,
    /// The member's spending in each category that has some, in the order of
    /// the categories.
    categories: Vec<Filed>,
}

/// One member's spending in one category, in minor units.
#[derive(Debug, Clone, Copy)]
struct Filed {
    /// The category's slot.
    category: Slot,
    total: i128,
}

/// The totals of one member, in minor units.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
struct Totals {
    paid: i128,
    share: i128,
    sent: i128,
    received: i128,
}

impl Totals {
    fn is_zero(&self) -> bool {
        Self::default() == *self
    }

    /// What the group owes the member, below zero for what the member owes
    /// the group. Each total is in the range of an amount, so the sum is
    /// far from the end of `i128`, though it can leave the range itself.
    const fn net(&self) -> i128 {
        self.paid - self.share + self.sent - self.received
    }

    /// Whether every total and the net are in the range of an amount.
    fn is_in_range(&self) -> bool {
        [self.paid, self.share, self.sent, self.received, self.net()]
            .into_iter()
            .all(fits)
    }
}

/// Two members by their slots, the lower one first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct SlotPair {
    lower: Slot,
    upper: Slot,
}

/// What an entry adds to the ledger, in the group currency.
#[derive(Debug, Clone, Copy)]
pub enum Posting<'entry> {
    /// An expense.
    Expense {
        /// The expense, divided among its members.
        resolved: &'entry ResolvedExpense,
        /// The category it is filed under.
        category: CategoryId,
    },
    /// A transfer.
    Transfer {
        /// The sender, as `from`, and the receiver, as `to`.
        members: MemberPair,
        /// The amount, in minor units.
        amount: i64,
    },
}

impl Posting<'_> {
    /// Whether the entry leaves a member owing another.
    fn has_debts(self) -> bool {
        match self {
            Self::Expense { resolved, .. } => {
                resolved.debts_by_position().any(|debt| 0 != debt.amount)
            }
            Self::Transfer { amount, .. } => 0 != amount,
        }
    }

    /// Whether this entry and `other` leave the same members owing the same
    /// amounts to each other.
    fn has_debts_of(self, other: Self) -> bool {
        match (self, other) {
            (
                Self::Expense { resolved, .. },
                Self::Expense {
                    resolved: other, ..
                },
            ) => resolved.debts().eq(other.debts()),
            (
                Self::Transfer { members, amount },
                Self::Transfer {
                    members: other_members,
                    amount: other_amount,
                },
            ) => members == other_members && amount == other_amount,
            (Self::Expense { .. }, Self::Transfer { .. })
            | (Self::Transfer { .. }, Self::Expense { .. }) => false,
        }
    }
}

/// One change to a group's entries, as the ledger takes it.
#[derive(Debug, Clone, Copy)]
pub enum Change<'entry> {
    /// An entry the group gains.
    Add(Posting<'entry>),
    /// An entry the group loses, as it was added.
    Remove(Posting<'entry>),
    /// An entry the group holds in another version.
    Replace {
        /// The version it held, as it was added.
        previous: Posting<'entry>,
        /// The version it holds from here on.
        replacement: Posting<'entry>,
    },
}

impl Change<'_> {
    /// Whether the change moves what a member owes or is owed, over all or
    /// towards one other member, which is all a settlement depends on. An
    /// edit of an expense's note, name, date, or category does not. A
    /// member's net total is what others owe them less what they owe, so no
    /// balance moves where no debt does.
    fn moves_debts(&self) -> bool {
        match *self {
            Self::Add(posting) | Self::Remove(posting) => posting.has_debts(),
            Self::Replace {
                previous,
                replacement,
            } => !previous.has_debts_of(replacement),
        }
    }
}

/// Whether an entry's amounts are added or taken away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sign {
    Plus,
    Minus,
}

impl Sign {
    /// `amount` with this sign.
    fn of(self, amount: i64) -> i128 {
        match self {
            Self::Plus => i128::from(amount),
            Self::Minus => -i128::from(amount),
        }
    }
}

/// The most members of an expense whose slots a change keeps on the stack.
const FEW_MEMBERS: usize = 16;

/// Everything the group derives from its entries: the [`Summary`] and the
/// netted debt between every pair of members.
///
/// Its sums are 128-bit integers. An amount has 64 bits, and no group has the
/// 2^63 entries it takes to fill the rest, so a sum is exact even while it is
/// outside the range of an amount.
#[derive(Debug, Clone)]
pub struct Ledger {
    summary: Summary,
    /// What the lower slot's member owes the upper one's, negative when the
    /// upper owes the lower; no pair without a debt.
    pairs: BTreeMap<SlotPair, i128>,
}

impl Ledger {
    /// Returns an empty ledger in `currency`.
    #[must_use]
    pub const fn new(currency: CurrencyCode) -> Self {
        Self {
            summary: Summary::new(currency),
            pairs: BTreeMap::new(),
        }
    }

    /// The group's totals.
    #[must_use]
    pub const fn summary(&self) -> &Summary {
        &self.summary
    }

    /// The group currency, which every total is in.
    #[must_use]
    pub const fn currency(&self) -> CurrencyCode {
        self.summary.currency
    }

    /// The netted debt of every pair of members with one, in no particular
    /// order, each naming the two by their positions among the
    /// [`members`](Summary::members) of the summary.
    pub fn debts(&self) -> impl ExactSizeIterator<Item = Debt> + '_ {
        let positions = self.summary.members.positions();

        self.pairs.iter().map(move |(pair, &amount)| {
            let position = |slot: Slot| positions.get(slot.number()).copied().unwrap_or_default();
            let (lower, upper) = (position(pair.lower), position(pair.upper));
            let amount = narrow(amount);

            if 0 < amount {
                Debt::new(lower, upper, amount)
            } else {
                // The ledger keeps every value above i64::MIN, so negating
                // fits.
                Debt::new(upper, lower, -amount)
            }
        })
    }

    /// Moves every total of the category `from` to the category `to`, in
    /// the group and per member; no balance changes.
    ///
    /// Category rows are never negative, the group's add up to the total
    /// spent and one member's to their share, and both are in range, so the
    /// sums moved into `to` are in range too.
    pub fn move_category(&mut self, from: CategoryId, to: CategoryId) {
        if from == to {
            return;
        }

        let (from, to) = (CategoryKey::new(from), CategoryKey::new(to));
        let Summary {
            members,
            categories,
            ..
        } = &mut self.summary;
        let Some(moved) = categories.find(&from, 0).map(|category| category.slot) else {
            return;
        };
        let target = categories.insert(to, 0).slot;

        for member in members.iter_mut() {
            let rows = &mut member.row.categories;

            if let Some(position) = rows.iter().position(|row| moved == row.category) {
                let total = rows.remove(position).total;
                file(rows, target, total, categories);
            }
        }

        let total = categories.remove(&from, 0).unwrap_or_default();
        *categories.insert(to, 0).row += total;
    }

    /// Applies `change` if every resulting value is in the range of an amount;
    /// otherwise changes nothing.
    ///
    /// Returns whether a balance, or a debt between two members, may have
    /// moved: a settlement stays right while none has.
    ///
    /// # Errors
    ///
    /// [`MoneyError::Overflow`] when a resulting value would leave the range
    /// of an amount; the ledger is unchanged then.
    pub fn apply(&mut self, change: &Change<'_>) -> Result<bool, MoneyError> {
        let is_in_range = match *change {
            Change::Add(posting) => self.post(posting, Sign::Plus),
            Change::Remove(posting) => self.post(posting, Sign::Minus),
            Change::Replace {
                previous,
                replacement,
            } => self.post(previous, Sign::Minus) & self.post(replacement, Sign::Plus),
        };

        // A value that the previous version leaves out of range can be back in
        // it with the replacement, so the ledger is looked over before the
        // change is refused.
        if is_in_range || self.is_in_range() {
            return Ok(change.moves_debts());
        }

        // The sums are exact, so the opposite postings restore every value.
        match *change {
            Change::Add(posting) => self.post(posting, Sign::Minus),
            Change::Remove(posting) => self.post(posting, Sign::Plus),
            Change::Replace {
                previous,
                replacement,
            } => self.post(replacement, Sign::Minus) & self.post(previous, Sign::Plus),
        };

        Err(MoneyError::Overflow)
    }

    /// Adds the amounts of `posting`, or takes them away, and removes the rows
    /// that reach zero. Returns whether every value it moved is in the range
    /// of an amount.
    fn post(&mut self, posting: Posting<'_>, sign: Sign) -> bool {
        match posting {
            Posting::Expense { resolved, category } => {
                self.post_expense(resolved, CategoryKey::new(category), sign)
            }
            Posting::Transfer { members, amount } => self.post_transfer(members, sign.of(amount)),
        }
    }

    /// Adds one expense, or takes it away, as [`post`](Self::post) does.
    fn post_expense(
        &mut self,
        resolved: &ResolvedExpense,
        category: CategoryKey,
        sign: Sign,
    ) -> bool {
        let Summary {
            total_spent,
            members,
            categories,
            ..
        } = &mut self.summary;
        let shares = &resolved.shares;
        let total = sign.of(shares.total.minor_units());
        *total_spent += total;
        let mut is_in_range = fits(*total_spent);
        let filed_under = categories.insert(category, 0);
        *filed_under.row += total;
        is_in_range &= fits(*filed_under.row);
        let category_is_empty = 0 == *filed_under.row;
        let category_slot = filed_under.slot;

        // The debts name the members by their positions in the shares, so the
        // slots are kept by position: on the stack for an everyday expense.
        let mut few = [Slot::default(); FEW_MEMBERS];
        let mut many = Vec::new();
        let slots = if FEW_MEMBERS < shares.members.len() {
            many.resize(shares.members.len(), Slot::default());
            many.as_mut_slice()
        } else {
            few.as_mut_slice()
        };
        let mut has_zero_row = false;
        let mut expected = 0;

        for (share, slot) in shares.members.iter().zip(slots.iter_mut()) {
            let member = members.insert(share.member, expected);
            expected = member.position + 1;
            *slot = member.slot;
            let consumed = sign.of(share.share);
            let totals = &mut member.row.totals;
            totals.paid += sign.of(share.paid);
            totals.share += consumed;
            is_in_range &= totals.is_in_range();
            has_zero_row |= totals.is_zero();

            if 0 != consumed {
                is_in_range &= file(
                    &mut member.row.categories,
                    category_slot,
                    consumed,
                    categories,
                );
            }
        }

        for debt in resolved.debts_by_position() {
            let slot = |position: usize| slots.get(position).copied().unwrap_or_default();
            is_in_range &= add_debt(
                &mut self.pairs,
                slot(debt.from()),
                slot(debt.to()),
                sign.of(debt.amount),
            );
        }

        // A member's totals are sums of amounts that are not negative, so a
        // member without totals has no debts and nothing filed, and their slot
        // can go to another; the same holds for a category.
        if has_zero_row {
            members.retain(|row| !row.totals.is_zero());
        }

        if category_is_empty {
            categories.remove(&category, 0);
        }

        is_in_range
    }

    /// Adds one transfer of `amount` from `pair.from` to `pair.to`, as
    /// [`post`](Self::post) does.
    fn post_transfer(&mut self, pair: MemberPair, amount: i128) -> bool {
        let members = &mut self.summary.members;
        let mut is_in_range = true;
        let mut has_zero_row = false;
        let mut moved = |member, change: fn(&mut Totals, i128)| {
            let member = members.insert(member, 0);
            let totals = &mut member.row.totals;
            change(totals, amount);
            is_in_range &= totals.is_in_range();
            has_zero_row |= totals.is_zero();

            member.slot
        };
        let sender = moved(pair.from, |totals, sent| totals.sent += sent);
        let receiver = moved(pair.to, |totals, received| {
            totals.received += received;
        });
        // Pairwise, a transfer is a debt of the recipient to the sender.
        is_in_range &= add_debt(&mut self.pairs, receiver, sender, amount);

        if has_zero_row {
            members.retain(|row| !row.totals.is_zero());
        }

        is_in_range
    }

    /// Whether every value is in the range of an amount.
    fn is_in_range(&self) -> bool {
        let summary = &self.summary;

        fits(summary.total_spent)
            && summary.categories.iter().all(|category| fits(category.row))
            && summary.members.iter().all(|member| {
                member.row.totals.is_in_range()
                    && member.row.categories.iter().all(|filed| fits(filed.total))
            })
            && self.pairs.values().copied().all(fits)
    }
}

impl PartialEq for Ledger {
    /// Ledgers are equal when their totals and debts are; the slots of the
    /// members depend on the order the entries came in.
    fn eq(&self, other: &Self) -> bool {
        let sorted = |ledger: &Self| {
            let mut debts: Vec<Debt> = ledger.debts().collect();
            debts.sort_unstable_by_key(|debt| (debt.from, debt.to));

            debts
        };

        self.summary == other.summary && sorted(self) == sorted(other)
    }
}

impl Eq for Ledger {}

/// A ledger being summed from many entries, whose values are checked once,
/// after the last of them, and cannot be read before.
///
/// A load and a currency change add the entries in the order of their
/// identifiers, not the order the group was built in, so the sums between two
/// of them can leave the range of an amount where the group's never did.
#[derive(Debug, Clone)]
pub struct Tally {
    ledger: Ledger,
}

impl Tally {
    /// Returns a tally without entries, in `currency`.
    #[must_use]
    pub const fn new(currency: CurrencyCode) -> Self {
        Self {
            ledger: Ledger::new(currency),
        }
    }

    /// Adds the amounts of `posting`.
    pub fn add(&mut self, posting: Posting<'_>) {
        self.ledger.post(posting, Sign::Plus);
    }

    /// The ledger of the entries added.
    ///
    /// # Errors
    ///
    /// [`MoneyError::Overflow`] when a value is outside the range of an
    /// amount.
    pub fn into_ledger(self) -> Result<Ledger, MoneyError> {
        if self.ledger.is_in_range() {
            Ok(self.ledger)
        } else {
            Err(MoneyError::Overflow)
        }
    }
}

/// Adds `amount` to the row of `category` among `rows`, a member's, and
/// removes the row when that leaves zero; `categories` gives the order of the
/// rows. Returns whether the row is in the range of an amount.
fn file(
    rows: &mut Vec<Filed>,
    category: Slot,
    amount: i128,
    categories: &Table<CategoryKey, i128>,
) -> bool {
    // A member has spending in a few categories, so a scan of their slots
    // finds one sooner than a search by identifier would.
    if let Some(row) = rows.iter_mut().find(|row| category == row.category) {
        row.total += amount;
        let total = row.total;

        if 0 == total {
            rows.retain(|kept| category != kept.category);
        }

        return fits(total);
    }

    // The rows before the new one are those of the categories before its own.
    let position = categories
        .iter()
        .take_while(|before| category != before.slot)
        .filter(|before| rows.iter().any(|row| before.slot == row.category))
        .count();
    rows.insert(
        position,
        Filed {
            category,
            total: amount,
        },
    );

    fits(amount)
}

/// Adds to `pairs` that the member at the slot `from` owes the one at `to`
/// another `amount`, and removes the pair when that leaves no debt. Returns
/// whether the debt is in the range of an amount.
fn add_debt(pairs: &mut BTreeMap<SlotPair, i128>, from: Slot, to: Slot, amount: i128) -> bool {
    // A foreign amount can convert to nothing, which is no debt to keep.
    if 0 == amount {
        return true;
    }

    let (pair, amount) = if from < to {
        (
            SlotPair {
                lower: from,
                upper: to,
            },
            amount,
        )
    } else {
        (
            SlotPair {
                lower: to,
                upper: from,
            },
            -amount,
        )
    };

    match pairs.entry(pair) {
        Entry::Occupied(mut entry) => {
            let debt = entry.get_mut();
            *debt += amount;
            let debt = *debt;

            if 0 == debt {
                entry.remove();
            }

            fits(debt)
        }
        Entry::Vacant(entry) => {
            entry.insert(amount);

            fits(amount)
        }
    }
}

/// Whether `value` fits in the ledger's range, ±`i64::MAX`: symmetric, so
/// every value can be negated.
fn fits(value: i128) -> bool {
    i64::try_from(value).is_ok_and(|value| i64::MIN != value)
}

/// `value`, which [`fits`] holds for, in 64 bits.
fn narrow(value: i128) -> i64 {
    i64::try_from(value).unwrap_or_default()
}

#[cfg(test)]
mod tests;
