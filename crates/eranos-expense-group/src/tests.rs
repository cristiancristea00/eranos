//! Tests for the group aggregate. The group is the only way the apps change
//! data, so these pin its consistency rules: references are checked, a
//! failed change leaves the group exactly as it was, the incremental totals
//! always equal a full rebuild, archived members follow their rules, cached
//! settlements are dropped exactly when balances change, and a currency
//! change re-converts every entry. The random-operations property drives
//! all of it at once.

mod categories;
mod currency_change;
mod details;
mod entries;
mod members;
mod random_changes;
mod range;
mod settlements;

use eranos_calendar::CalendarDate;
use eranos_expense::{ExpenseBuilder, Split};
use eranos_transfer::TransferBuilder;

use super::*;

fn eur(text: &str) -> Money {
    Money::parse(text, CurrencyCode::EUR).unwrap()
}

fn day() -> CalendarDate {
    CalendarDate::new(2026, 9, 23).unwrap()
}

fn person(name: &str) -> Member {
    Member::builder(name).build().unwrap()
}

/// A group with three members, and the members in creation order.
struct Trip {
    group: ExpenseGroup,
    ana: MemberId,
    bob: MemberId,
    carol: MemberId,
}

/// A group with three members, in creation order.
fn trip() -> Trip {
    let mut group = ExpenseGroup::builder("Trip", CurrencyCode::EUR)
        .build()
        .unwrap();
    let ana = group.add_member(person("Ana")).unwrap();
    let bob = group.add_member(person("Bob")).unwrap();
    let carol = group.add_member(person("Carol")).unwrap();

    Trip {
        group,
        ana,
        bob,
        carol,
    }
}

fn shared(amount: &str, payer: MemberId, participants: &[MemberId]) -> Expense {
    Expense::builder(
        "Shared",
        eur(amount),
        payer,
        Split::equal(participants.iter().copied()),
        day(),
    )
    .build()
    .unwrap()
}

fn transfer(sender: MemberId, receiver: MemberId, amount: &str) -> Transfer {
    Transfer::builder(sender, receiver, eur(amount), day())
        .build()
        .unwrap()
}

/// A new version of the group's expense `id`, made as an app makes one: the
/// stored expense's builder, changed by `edit`.
fn edited_expense(
    group: &ExpenseGroup,
    id: ExpenseId,
    edit: impl FnOnce(ExpenseBuilder) -> ExpenseBuilder,
) -> Expense {
    edit(group.expense(id).unwrap().to_builder())
        .build()
        .unwrap()
}

/// A new version of the group's transfer `id`, made as an app makes one:
/// the stored transfer's builder, changed by `edit`.
fn edited_transfer(
    group: &ExpenseGroup,
    id: TransferId,
    edit: impl FnOnce(TransferBuilder) -> TransferBuilder,
) -> Transfer {
    edit(group.transfer(id).unwrap().to_builder())
        .build()
        .unwrap()
}

/// The ledger recomputed from scratch from the group's entries, checking
/// that every entry is kept under its own identifier along the way.
fn rebuilt(group: &ExpenseGroup) -> Ledger {
    let mut tally = Tally::new(group.currency);

    for (&id, expense) in &group.expenses {
        assert_eq!(id, expense.id());

        let resolved = resolve_expense(expense, group.currency).unwrap();
        tally.add(posting(&resolved, expense));
    }

    for (&id, transfer) in &group.transfers {
        assert_eq!(id, transfer.id());

        tally.add(transfer_posting(transfer, group.currency).unwrap());
    }

    tally.into_ledger().unwrap()
}

/// Asserts that `change` fails with `expected` and leaves the group,
/// including its derived totals, exactly as it was.
fn assert_unchanged<Returned: std::fmt::Debug>(
    group: &mut ExpenseGroup,
    expected: &ExpenseGroupError,
    change: impl FnOnce(&mut ExpenseGroup) -> Result<Returned, ExpenseGroupError>,
) {
    let before = group.clone();
    let result = change(group);

    assert_eq!(result.err().as_ref(), Some(expected));
    assert_eq!(*group, before);
    assert_eq!(group.ledger, before.ledger);
}

/// Whether `group` keeps the plan of some strategy.
fn keeps_a_plan(group: &ExpenseGroup) -> bool {
    format!("{:?}", group.settlements) != format!("{:?}", Settlements::default())
}

fn cents(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

fn paid_for(amount: Money, payer: MemberId, participant: MemberId) -> Expense {
    Expense::builder("Large", amount, payer, Split::equal([participant]), day())
        .build()
        .unwrap()
}

fn sent(sender: MemberId, receiver: MemberId, amount: Money) -> Transfer {
    Transfer::builder(sender, receiver, amount, day())
        .build()
        .unwrap()
}

fn two() -> ExchangeRate {
    ExchangeRate::parse("2").unwrap()
}
