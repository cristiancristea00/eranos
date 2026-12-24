//! An expense records who paid, who shares the cost, and any tip on top.
//! These tests keep every constructor setting its payers and its split, keep
//! invalid expenses out (a blank name, a non-positive amount, items or
//! shares that do not add up), keep the payers covering the amount plus the
//! tip while the participants divide the amount alone, keep the last setter
//! in force, also between the forms of payers and of splits, keep a
//! replaced cost's rate only when the new cost has one, keep an expense's
//! identifier, given or generated, through every edit, and keep the way a
//! cost is shared through `FromExpenseSplit`.

mod amounts;
mod builder;
mod edits;
mod reading;

use eranos_money::{CurrencyCode, Percentage, Quantity};

use super::*;

// Four members, in identifier order.

fn ana() -> MemberId {
    MemberId::new("ana").unwrap()
}

fn bob() -> MemberId {
    MemberId::new("bob").unwrap()
}

fn carol() -> MemberId {
    MemberId::new("carol").unwrap()
}

fn dan() -> MemberId {
    MemberId::new("dan").unwrap()
}

fn euros(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

fn per_cent(text: &str) -> Percentage {
    Percentage::parse(text).unwrap()
}

fn september_23() -> CalendarDate {
    CalendarDate::new(2026, 9, 23).unwrap()
}

/// A 90.00 EUR dinner on 23 September 2026 that Ana paid and shared with
/// Bob and Carol; tests replace the payers and the split they check.
fn dinner() -> ExpenseBuilder {
    Expense::builder(
        "Dinner",
        euros(9_000),
        ana(),
        Split::equal([ana(), bob(), carol()]),
        september_23(),
    )
}

/// A line of `minor_units` shared by Ana.
fn item(name: &str, minor_units: i64) -> ExpenseItem {
    ExpenseItem::builder(name, euros(minor_units), [ana()])
        .build()
        .unwrap()
}

/// The dinner with every optional field set and converted at 1 EUR =
/// 4.9765 RON: a 10 % tip, Ana and Bob paying the 99.00 total between them,
/// and three members sharing the 90.00 by percentage.
fn full_expense() -> Expense {
    dinner()
        .cost(euros(9_000).at(ExchangeRate::parse("4.9765").unwrap()))
        .payers(Split::amounts([
            MemberAmount::new(ana(), euros(5_000)),
            MemberAmount::new(bob(), euros(4_900)),
        ]))
        .split(Split::percentages([
            MemberPercentage::new(ana(), per_cent("50")),
            MemberPercentage::new(bob(), per_cent("25")),
            MemberPercentage::new(carol(), per_cent("25")),
        ]))
        .tip(TipRule::percentage(per_cent("10")))
        .time(TimeOfDay::new(20, 30).unwrap())
        .category(CategoryId::new("food").unwrap())
        .note("Birthday")
        .build()
        .unwrap()
}

/// The dinner as a receipt paid by Bob: a pizza for Ana and two glasses of
/// wine for Ana and Carol.
fn itemised_expense() -> Expense {
    let wine = ExpenseItem::builder("Wine", euros(2_000), [ana(), carol()])
        .quantity(Quantity::from_whole(2).unwrap())
        .build()
        .unwrap();

    dinner()
        .paid_by(bob())
        .items([item("Pizza", 5_000), wine])
        .build()
        .unwrap()
}
