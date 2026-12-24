//! Tests for the running totals. The summary is what the apps show as the
//! group's spending and everyone's balance, and it is never recomputed: a
//! change applied twice, a row left behind at zero, a pair named the wrong
//! way round, a slot reused while a row still names it, or a half-applied
//! change after an overflow would leave the numbers permanently wrong. A
//! balance converted through `FromBalance` keeps its standing.

mod categories;
mod changes;
mod random_changes;
mod range;
mod summary;

use super::*;

/// The member `number`; members sort by number.
fn member(number: u8) -> MemberId {
    MemberId::new(&format!("member-{number:03}")).unwrap()
}

/// The category `number`; categories sort by number, after Uncategorised.
fn category(number: u8) -> CategoryId {
    CategoryId::new(&format!("category-{number:03}")).unwrap()
}

const fn eur(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

/// The pair of `from` owing or paying `to`.
const fn pair(from: MemberId, to: MemberId) -> MemberPair {
    MemberPair { from, to }
}

/// What one participant of an expense consumed, in minor units.
#[derive(Debug, Clone, Copy)]
struct Share {
    member: MemberId,
    amount: i64,
}

/// The share of `member`: `amount` minor units.
const fn share(member: MemberId, amount: i64) -> Share {
    Share { member, amount }
}

/// An expense of `total` paid by `payer` and consumed by `participants`,
/// with the payer owed every other share.
fn expense(total: i64, payer: MemberId, participants: &[Share]) -> ResolvedExpense {
    let unpaid = |member| unpaid_share(member, 0, CurrencyCode::EUR);
    let mut members: BTreeMap<MemberId, MemberShare> = BTreeMap::new();

    set_paid(members.entry(payer).or_insert_with(|| unpaid(payer)), total);

    for &Share { member, amount } in participants {
        set_share(
            members.entry(member).or_insert_with(|| unpaid(member)),
            amount,
        );
    }

    let position = |member| members.keys().position(|&key| member == key).unwrap();
    let debts = participants
        .iter()
        .filter(|participant| participant.member != payer)
        .map(|debtor| Debt::new(position(debtor.member), position(payer), debtor.amount))
        .collect();

    ResolvedExpense::new(members.into_values().collect(), eur(total), eur(0), debts)
}

/// What the expense `resolved`, filed under `category`, adds.
const fn filed(resolved: &ResolvedExpense, category: CategoryId) -> Posting<'_> {
    Posting::Expense { resolved, category }
}

/// What a transfer of `amount` minor units adds.
const fn transfer(members: MemberPair, amount: i64) -> Posting<'static> {
    Posting::Transfer { members, amount }
}

/// The ledger of `postings`, added one by one.
fn ledger_of(postings: &[Posting<'_>]) -> Ledger {
    let mut ledger = Ledger::new(CurrencyCode::EUR);

    for &posting in postings {
        ledger.apply(&Change::Add(posting)).unwrap();
    }

    ledger
}

/// A netted debt with the members it names, as the settlement reads it.
fn netted(ledger: &Ledger) -> Vec<PairDebt> {
    let members: Vec<_> = ledger.summary().members().collect();
    let mut debts: Vec<_> = ledger
        .debts()
        .map(|debt| PairDebt {
            members: pair(members[debt.from()].member(), members[debt.to()].member()),
            amount: debt.amount(),
        })
        .collect();

    debts.sort_by_key(|debt| debt.members);

    debts
}

/// What `from` owes `to`, netted.
const fn debt(from: MemberId, to: MemberId, amount: i64) -> PairDebt {
    PairDebt {
        members: pair(from, to),
        amount,
    }
}
