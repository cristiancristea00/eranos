//! Resolving expenses into group-currency shares.
//!
//! Every figure a user entered is in the expense's own currency and is
//! divided there first; a foreign expense's total is then converted once,
//! and its shares are re-divided from the converted total, so both sides
//! still add up exactly. Each division rotates its ties by the text of the
//! expense identifier and a pass number, so the same expense resolves
//! identically on every device.

use eranos_core::MemberId;
use eranos_ledger::{Debt, MemberShare, ResolvedExpense, set_paid, set_share, unpaid_share};
use eranos_money::allocation::{Rotations, allocate};
use eranos_money::{CurrencyCode, ExchangeRate, Money, MoneyError};

use crate::split::{Share, reallocate};
use crate::{Expense, ExpenseSplit, TipDistribution, listed_participants};

/// An allocation pass over an expense.
#[derive(Debug, Clone, Copy)]
enum Pass {
    Split,
    Tip,
    Payers,
    ConvertedShares,
    ConvertedPayers,
    ConvertedTip,
    /// The division of the item at this position.
    Item(u64),
    /// The division of what the payer at this position paid.
    Debts(u64),
}

impl Pass {
    /// The number that gives the pass a tie rotation of its own. The shares
    /// depend on it, so a pass keeps its number.
    const fn number(self) -> u64 {
        match self {
            Self::Split => 0,
            Self::Tip => 1,
            Self::Payers => 2,
            Self::ConvertedShares => 3,
            Self::ConvertedPayers => 4,
            Self::ConvertedTip => 5,
            Self::Item(position) => (1 << 32) + position,
            Self::Debts(position) => (2 << 32) + position,
        }
    }
}

/// Divides one expense among its members in the group currency.
///
/// The group has checked the kind of the expense's cost against
/// `currency` (`ExpenseGroup::check_cost`, or the rates of a currency change).
///
/// # Errors
///
/// [`MoneyError::Overflow`] when the conversion leaves the range of an
/// amount.
pub fn resolve_expense(
    expense: &Expense,
    currency: CurrencyCode,
) -> Result<ResolvedExpense, MoneyError> {
    resolve_expense_at(expense, expense.cost().conversion(), currency)
}

/// Divides one expense as [`resolve_expense`] does, at the rate `conversion`.
///
/// The rate replaces the expense's own, and `None` makes it a local cost:
/// a currency change resolves each expense at its new rate before it gives
/// the expense that rate.
///
/// The caller has checked the kind of cost that `conversion` makes against
/// `currency`, as a currency change does with its rates.
///
/// # Errors
///
/// [`MoneyError::Overflow`] when the conversion leaves the range of an
/// amount.
pub fn resolve_expense_at(
    expense: &Expense,
    conversion: Option<ExchangeRate>,
    currency: CurrencyCode,
) -> Result<ResolvedExpense, MoneyError> {
    let rotations = Rotations::of(expense.id().as_str());
    let rotation = |pass: Pass| rotations.pass(pass.number());
    let amount = expense.amount().minor_units();
    let tip = expense.tip_amount().minor_units();
    let total = expense.total().minor_units();

    let mut members = base_shares(expense, amount, currency, rotation);

    if 0 < tip {
        // `build` refuses an amount that is not positive, and the base
        // shares add up to it with none below zero, so at least one share is
        // positive and one weight is not zero: `allocate` never receives the
        // all-zero weights it would count as equal.
        let distribution = expense.tip().distribution();
        allocate(
            tip,
            &mut members,
            |share| match distribution {
                TipDistribution::Proportional => consumed(share).unsigned_abs(),
                TipDistribution::Equal => u64::from(0 < consumed(share)),
            },
            // Shares and tips add up to the total, so no sum overflows.
            |share, portion| set_share(share, consumed(share) + portion),
            rotation(Pass::Tip),
        );
    }

    // A member who paid alone paid the total, whatever kind of split names
    // them, so only several payers divide it.
    let payers = expense.payers();
    let sole_payer = payers.members().next().filter(|_| 1 == payers.len());
    let mut paid = if sole_payer.is_some() {
        Vec::new()
    } else {
        payers.divide(total, rotation(Pass::Payers))
    };

    let (resolved_total, resolved_tip) =
        convert(expense.total(), conversion, currency)?.map_or((total, tip), |converted| {
            // The converted total split back into amount and tip.
            let mut halves = [amount, tip];
            allocate(
                converted,
                &mut halves,
                |half| half.unsigned_abs(),
                |half, part| *half = part,
                rotation(Pass::ConvertedTip),
            );

            let [_, converted_tip] = halves;
            divide_again(converted, &mut members, rotation(Pass::ConvertedShares));
            reallocate(converted, &mut paid, rotation(Pass::ConvertedPayers));

            (converted, converted_tip)
        });
    let money = |minor_units| Money::from_minor_units(minor_units, currency);

    Ok(if let Some(payer) = sole_payer {
        let Involved { position, .. } = involve(&mut members, payer, resolved_total, currency);

        ResolvedExpense::paid_by_one(
            members,
            money(resolved_total),
            money(resolved_tip),
            position,
        )
    } else {
        let debts = debts(&mut members, &paid, currency, |position| {
            rotation(Pass::Debts(position))
        });

        ResolvedExpense::new(members, money(resolved_total), money(resolved_tip), debts)
    })
}

/// What the member of `share` consumed, in minor units.
const fn consumed(share: &MemberShare) -> i64 {
    share.share().minor_units()
}

/// Every participant's part of the `amount` of `expense`, in its own currency
/// though the shares already name `currency`, sorted by member and with room
/// for the payers.
fn base_shares(
    expense: &Expense,
    amount: i64,
    currency: CurrencyCode,
    rotation: impl Fn(Pass) -> u64,
) -> Vec<MemberShare> {
    let payers = expense.payers().len();

    match expense.split() {
        ExpenseSplit::Whole(split) => {
            let mut members = Vec::with_capacity(split.len() + payers);
            // Each share holds its member's weight until the division puts the
            // amount in its place.
            split
                .weigh(|weight| members.push(unpaid_share(weight.member, weight.amount, currency)));
            sort(&mut members);
            divide_again(amount, &mut members, rotation(Pass::Split));

            members
        }
        ExpenseSplit::Itemised(items) => {
            let listed = items.iter().map(|item| item.split().len()).sum::<usize>();
            let mut members = Vec::with_capacity(listed + payers);

            members.extend(
                listed_participants(expense.split())
                    .map(|member| unpaid_share(member, 0, currency)),
            );
            sort(&mut members);
            members.dedup_by(|second, first| first.member() == second.member());

            let mut line = Vec::new();

            for (position, item) in (0_u64..).zip(items) {
                item.split().divide_into(
                    &mut line,
                    item.line_total().minor_units(),
                    rotation(Pass::Item(position)),
                );
                // Both lists are sorted by member, and every member of the line
                // is among `members`, so one walk finds every share.
                let mut shares = line.iter().peekable();

                for row in &mut members {
                    if let Some(share) = shares.next_if(|share| share.member == row.member()) {
                        // The line totals add up to the amount, so no sum
                        // overflows.
                        set_share(row, consumed(row) + share.amount);
                    }
                }
            }

            members
        }
    }
}

/// Sorts `members` by member, the order every division starts from.
fn sort(members: &mut [MemberShare]) {
    members.sort_unstable_by_key(MemberShare::member);
}

/// Divides `total` among `members` in proportion to what they consumed, none
/// of which is negative, and puts each member's part of it in its place.
fn divide_again(total: i64, members: &mut [MemberShare], rotation: u64) {
    allocate(
        total,
        members,
        |share| consumed(share).unsigned_abs(),
        set_share,
        rotation,
    );
}

/// Where a payer is among the members of an expense.
struct Involved {
    position: usize,
    /// Whether the payer consumed nothing, and so was not among them.
    is_new: bool,
}

/// Records in `members`, sorted by member, that `payer` paid `amount`, adding
/// them if they consumed nothing.
fn involve(
    members: &mut Vec<MemberShare>,
    payer: MemberId,
    amount: i64,
    currency: CurrencyCode,
) -> Involved {
    let participant = members
        .iter_mut()
        .enumerate()
        .find(|(_, share)| payer == share.member());

    if let Some((position, share)) = participant {
        set_paid(share, amount);

        return Involved {
            position,
            is_new: false,
        };
    }

    let position = members.partition_point(|share| share.member() < payer);
    let mut share = unpaid_share(payer, 0, currency);

    set_paid(&mut share, amount);
    members.insert(position, share);

    Involved {
        position,
        is_new: true,
    }
}

/// Converts `amount` at `rate` into `currency`: `None` for an amount without
/// a rate, which the group's checks have kept to amounts in `currency`.
fn convert(
    amount: Money,
    rate: Option<ExchangeRate>,
    currency: CurrencyCode,
) -> Result<Option<i64>, MoneyError> {
    rate.map(|rate| Ok(rate.convert(amount, currency)?.minor_units()))
        .transpose()
}

/// Records in `members`, the participants, what every payer of `paid` paid,
/// and returns what every participant owes every payer, by their positions in
/// `members`.
///
/// Each payer's amount is divided among the participants in proportion to
/// what they have left to cover, payer by payer in member order. Every
/// participant's debts then add up to their share and every payer's credits
/// to what they paid, exactly: the last payer receives exactly what is left.
fn debts(
    members: &mut Vec<MemberShare>,
    paid: &[Share],
    currency: CurrencyCode,
    rotation: impl Fn(u64) -> u64,
) -> Vec<Debt> {
    let mut owed: Vec<Owed> = members
        .iter()
        .enumerate()
        .map(|(position, share)| Owed {
            position,
            left: consumed(share),
            portion: 0,
        })
        .collect();

    for payment in paid {
        let payer = involve(members, payment.member, payment.amount, currency);

        if payer.is_new {
            // The participants after the payer moved up by one.
            let first = owed.partition_point(|part| part.position < payer.position);

            for part in owed.iter_mut().skip(first) {
                part.position += 1;
            }
        }
    }

    let mut debts = Vec::with_capacity(paid.len() * owed.len());
    let mut payments = (0_u64..)
        .zip(paid)
        .filter(|(_, payment)| 0 != payment.amount)
        .peekable();

    while let Some((position, payment)) = payments.next() {
        let is_last = payments.peek().is_none();

        if !is_last {
            allocate(
                payment.amount,
                &mut owed,
                |part| part.left.unsigned_abs(),
                |part, portion| {
                    // No portion exceeds what is left, so `left` stays ≥ 0.
                    part.left -= portion;
                    part.portion = portion;
                },
                rotation(position),
            );
        }

        let to = members.partition_point(|share| share.member() < payment.member);

        for part in &owed {
            let amount = if is_last { part.left } else { part.portion };

            if to != part.position && 0 < amount {
                debts.push(Debt::new(part.position, to, amount));
            }
        }
    }

    debts
}

/// What a participant, at a position among the members, has left to cover, and
/// their portion of the payment in turn.
struct Owed {
    position: usize,
    left: i64,
    portion: i64,
}

#[cfg(test)]
mod tests;
