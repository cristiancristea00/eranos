//! Replaying the entries of a file. A load that held its thread to the end,
//! refused an accepted group for a sum between two entries, or took an order
//! or a repeated entry as it stood would fail on a good file, or load another
//! group than the one saved.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use eranos::cooperative::block_on;
use eranos::error::ExpenseGroupError;
use eranos::{
    CurrencyCode, Expense, ExpenseGroup, ExpenseId, Member, MemberId, Money, SavedExpenseGroup,
    Split, Transfer, TransferId,
};
use serde_json::json;

use crate::{day, eur, json_of, trip};

/// A load would hold its thread for the whole file, or leave half a group
/// behind when it is dropped: it yields once per 1 024 replayed steps, a
/// dropped load leaves nothing, and a copy of the saved form loads the
/// same group.
#[test]
fn a_saved_group_loads_asynchronously() {
    // 3 members, 2 000 expenses, and 100 transfers: 2 103 steps, so the
    // load yields after the 1 024th and the 2 048th.
    let mut group = ExpenseGroup::builder("Club", CurrencyCode::EUR)
        .build()
        .unwrap();
    let members: Vec<MemberId> = ["Ana", "Bob", "Carol"]
        .into_iter()
        .map(|name| {
            group
                .add_member(Member::builder(name).build().unwrap())
                .unwrap()
        })
        .collect();
    let everyone = Split::equal(members.iter().copied());

    for _ in 0..2_000 {
        let expense = Expense::builder("Coffee", eur("3.00"), members[0], everyone.clone(), day());
        group.add_expense(expense.build().unwrap()).unwrap();
    }

    for _ in 0..100 {
        let transfer = Transfer::builder(members[1], members[0], eur("1.00"), day());
        group.add_transfer(transfer.build().unwrap()).unwrap();
    }

    let saved: SavedExpenseGroup = serde_json::from_value(json_of(&group)).unwrap();

    let mut context = Context::from_waker(Waker::noop());

    {
        let mut load = pin!(saved.clone().into_expense_group_async().into_future());
        assert!(load.as_mut().poll(&mut context).is_pending());
    }

    let mut load = pin!(saved.clone().into_expense_group_async().into_future());

    for _ in 0..2 {
        assert!(load.as_mut().poll(&mut context).is_pending());
    }

    let Poll::Ready(Ok(loaded)) = load.as_mut().poll(&mut context) else {
        panic!("the load did not complete after its two yields");
    };
    assert_eq!(loaded, group);
    assert_eq!(loaded.summary(), group.summary());
    assert_eq!(block_on(saved.into_expense_group_async()), Ok(group));
}

/// A group the library accepted must load: the entries replay in the order
/// of their identifiers, not the order they were added in, and the sums
/// between two of them can leave the range of an amount where the group's
/// never did, so the totals are range-checked once, after the last entry.
#[test]
fn a_group_the_library_accepted_loads_whatever_order_its_entries_replay_in() {
    let mut group = ExpenseGroup::builder("Edge", CurrencyCode::EUR)
        .build()
        .unwrap();
    let maria = group
        .add_member(
            Member::builder_with_id(MemberId::new("maria").unwrap(), "Maria")
                .build()
                .unwrap(),
        )
        .unwrap();
    let nina = group
        .add_member(
            Member::builder_with_id(MemberId::new("nina").unwrap(), "Nina")
                .build()
                .unwrap(),
        )
        .unwrap();
    let huge = Money::from_minor_units(i64::MAX - 2, CurrencyCode::EUR);

    // M pays one cent for N, sends N nearly the range, gets it back, and
    // pays ten cents for N: every total stays in range in this order.
    let expenses = ["first", "second"].map(|id| {
        Expense::builder_with_id(
            ExpenseId::new(id).unwrap(),
            id,
            eur("0.01"),
            maria,
            Split::equal([nina]),
            day(),
        )
        .build()
        .unwrap()
    });
    let [first, second] = expenses;
    let second = second.to_builder().cost(eur("0.10")).build().unwrap();

    group.add_expense(first).unwrap();
    group
        .add_transfer(
            Transfer::builder_with_id(TransferId::new("t1").unwrap(), maria, nina, huge, day())
                .build()
                .unwrap(),
        )
        .unwrap();
    group
        .add_transfer(
            Transfer::builder_with_id(TransferId::new("t2").unwrap(), nina, maria, huge, day())
                .build()
                .unwrap(),
        )
        .unwrap();
    group.add_expense(second).unwrap();

    // Replayed as saved, both expenses come before the first transfer, whose
    // amount then leaves the range for a moment.
    let loaded: ExpenseGroup =
        serde_json::from_str(&serde_json::to_string(&group).unwrap()).unwrap();

    assert_eq!(loaded, group);

    // A file whose entries together leave the range is still refused, as
    // the typed error, once every entry has been checked.
    let mut value = json_of(&group);
    let mut again = value["transfers"][0].clone();

    again["id"] = json!("t3");
    value["transfers"].as_array_mut().unwrap().push(again);
    let refused = serde_json::from_value::<SavedExpenseGroup>(value)
        .unwrap()
        .into_expense_group()
        .map(|refused_group| refused_group.id());

    assert_eq!(refused, Err(ExpenseGroupError::Overflow));
}

/// Where a list of a file names its first entry again: at `position`, after
/// all but its first `kept` entries are dropped.
struct Repetition {
    kept: usize,
    position: usize,
}

/// A file whose entries another program wrote in an order of its own would
/// load with its lists out of order, or an entry that stands twice in it,
/// side by side or apart, would replace the other.
#[test]
fn a_file_with_its_entries_out_of_order_loads_and_a_repeated_entry_is_refused() {
    let group = trip().group;
    let mut file = json_of(&group);

    for list in ["expenses", "transfers"] {
        // Three entries, the first two of them the file's own.
        let entries = file[list].as_array_mut().unwrap();
        let mut last = entries[0].clone();

        last["id"] = json!("zz");
        entries.push(last);
    }

    let in_order: ExpenseGroup = serde_json::from_value(file.clone()).unwrap();

    for list in ["expenses", "transfers"] {
        file[list].as_array_mut().unwrap().reverse();
    }

    let reversed: ExpenseGroup = serde_json::from_value(file.clone()).unwrap();
    assert_eq!(reversed, in_order);
    assert_eq!(reversed.summary(), in_order.summary());
    assert!(reversed.expenses().map(Expense::id).is_sorted());

    let refusal = |list: &str, repetition: &Repetition| {
        let mut repeated = file.clone();
        let entries = repeated[list].as_array_mut().unwrap();
        let entry = entries[0].clone();

        entries.truncate(repetition.kept);
        entries.insert(repetition.position, entry);

        serde_json::from_value::<SavedExpenseGroup>(repeated)
            .unwrap()
            .into_expense_group()
            .map(|loaded| loaded.id())
    };

    // Side by side and apart in a list out of order, then alone, where only
    // the repetition itself tells that the list is not in order.
    let repetitions = [
        Repetition {
            kept: 3,
            position: 1,
        },
        Repetition {
            kept: 3,
            position: 2,
        },
        Repetition {
            kept: 1,
            position: 1,
        },
    ];

    for repetition in &repetitions {
        assert_eq!(
            refusal("expenses", repetition),
            Err(ExpenseGroupError::DuplicateExpense(
                ExpenseId::new("zz").unwrap()
            ))
        );
        assert_eq!(
            refusal("transfers", repetition),
            Err(ExpenseGroupError::DuplicateTransfer(
                TransferId::new("zz").unwrap()
            ))
        );
    }
}
