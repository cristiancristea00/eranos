//! The group handle, which every binding's group object forwards to. The
//! two forms of a call answering differently, a synchronous call that failed
//! instead of waiting, a trying form that waited, a cancelled call that
//! changed the group or kept its lock, or a load that took a saved group the
//! library refuses would reach every binding at once.

mod changes;
mod loading;
mod locks;
mod reads;

use eranos::CurrencyCode;

use super::*;
use crate::calendar::CalendarDate;
use crate::expense::{Expense, ExpenseSplit, Split};
use crate::member::{Category, Member};
use crate::money::{Cost, Currency, Money};
use crate::transfer::Transfer;
use crate::{category_id_uncategorised, identifier_generate, tip_rule_none};

/// A group of two with a category, an expense, and a transfer, and the
/// identifiers the group gave them.
struct Flat {
    ana: String,
    bob: String,
    dinner: String,
    food: String,
    handle: ExpenseGroupHandle,
    repayment: String,
}

fn euros(minor_units: i64) -> Money {
    Money {
        minor_units,
        currency: Currency::from(CurrencyCode::EUR),
    }
}

fn rate(currency: &str, rate: &str) -> CurrencyRate {
    CurrencyRate {
        currency: currency.into(),
        rate: rate.into(),
    }
}

fn new_group() -> NewExpenseGroup {
    NewExpenseGroup {
        id: identifier_generate().into(),
        name: "Flat".into(),
        currency: "EUR".into(),
        note: Some("Rent".into()),
        language: Some("pt-pt".into()),
    }
}

fn new_member(first_name: &str) -> Member {
    Member {
        id: identifier_generate().into(),
        first_name: first_name.into(),
        last_name: None,
        email: None,
        phone: None,
        accounts: Vec::new(),
    }
}

fn new_category(name: &str) -> Category {
    Category {
        id: identifier_generate().into(),
        name: name.into(),
    }
}

/// An expense of 30.00 EUR that `payer` paid and `members` share equally.
fn new_expense(name: &str, payer: &str, members: &[&str]) -> Expense {
    Expense {
        id: identifier_generate().into(),
        name: name.into(),
        cost: Cost::Local {
            amount: euros(3_000),
        },
        payers: Split::Equal {
            members: vec![payer.into()],
        },
        split: ExpenseSplit::Whole {
            split: Split::Equal {
                members: members.iter().map(|&member| member.into()).collect(),
            },
        },
        date: CalendarDate {
            year: 2026,
            month: 9,
            day: 23,
        },
        tip: tip_rule_none(),
        time: None,
        category: category_id_uncategorised(),
        note: None,
    }
}

fn new_transfer(sender: &str, receiver: &str, minor_units: i64) -> Transfer {
    Transfer {
        id: identifier_generate().into(),
        sender: sender.into(),
        receiver: receiver.into(),
        cost: Cost::Local {
            amount: euros(minor_units),
        },
        date: CalendarDate {
            year: 2026,
            month: 9,
            day: 24,
        },
        time: None,
        note: None,
    }
}

fn flat() -> Flat {
    let handle = ExpenseGroupHandle::new(&new_group()).unwrap();
    let ana = handle.add_member(&new_member("Ana")).unwrap();
    let bob = handle.add_member(&new_member("Bob")).unwrap();
    let food = handle.add_category(&new_category("Food")).unwrap();

    let dinner = Expense {
        category: food.clone().into(),
        ..new_expense("Dinner", &ana, &[&ana, &bob])
    };
    let dinner = handle.add_expense(&dinner).unwrap();

    let repayment = handle
        .add_transfer(&new_transfer(&bob, &ana, 1_000))
        .unwrap();

    Flat {
        ana,
        bob,
        dinner,
        food,
        handle,
        repayment,
    }
}

fn library_day() -> eranos::CalendarDate {
    eranos::CalendarDate::new(2026, 9, 23).unwrap()
}

/// A group in which `payers` members each paid a different amount for one
/// more: with 16, seventeen open balances, so the exact settlement yields
/// once, holding the shared lock; with 63, a table the solver cannot hold.
fn owed_by_a_hub(payers: i64) -> ExpenseGroupHandle {
    let mut group = ExpenseGroup::builder("Club", CurrencyCode::EUR)
        .build()
        .unwrap();
    let hub = group
        .add_member(eranos::Member::builder("Hub").build().unwrap())
        .unwrap();

    for minor_units in 1..=payers {
        let payer = group
            .add_member(eranos::Member::builder("Payer").build().unwrap())
            .unwrap();
        let amount = eranos::Money::from_minor_units(minor_units, CurrencyCode::EUR);
        let split = eranos::Split::equal([hub]);
        let expense = eranos::Expense::builder("Share", amount, payer, split, library_day())
            .build()
            .unwrap();

        group.add_expense(expense).unwrap();
    }

    ExpenseGroupHandle::from(group)
}
