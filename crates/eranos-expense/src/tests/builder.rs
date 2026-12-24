//! Building an expense: a constructor that set another payer or split, a
//! setter that lost to an earlier one, a detail nobody entered, or a blank
//! name or note kept as text would save another expense than the one
//! entered.

use super::*;

/// A plain expense would gain details nobody entered, or lose required ones.
#[test]
fn a_minimal_expense_keeps_its_fields_and_defaults() {
    let expense = dinner()
        .paid_by(ana())
        .split(Split::equal([ana(), bob(), carol()]))
        .build()
        .unwrap();

    // Required fields; a plain amount is a local cost, at a rate of 1.
    assert_eq!(expense.name(), "Dinner");
    assert_eq!(expense.cost(), Cost::from(euros(9_000)));
    assert_eq!(expense.amount(), euros(9_000));
    assert_eq!(expense.exchange_rate(), ExchangeRate::ONE);
    assert_eq!(expense.date(), september_23());
    assert_eq!(expense.payers(), &Split::equal([ana()]));
    assert_eq!(
        expense.split(),
        &ExpenseSplit::Whole(Split::equal([ana(), bob(), carol()]))
    );

    // Optional fields are absent or at their defaults: the built-in
    // category and no tip.
    assert_eq!(expense.note(), None);
    assert_eq!(expense.category(), CategoryId::UNCATEGORISED);
    assert_eq!(expense.tip(), TipRule::NONE);
    assert_eq!(expense.time(), None);

    // Without a tip, the total is the amount.
    assert_eq!(expense.total(), euros(9_000));
    assert_eq!(expense.tip_amount(), euros(0));
}

/// Expenses would be listed with stray spaces or with no name at all.
#[test]
fn the_expense_name_is_trimmed_and_required() {
    let expense = Expense::builder(
        "  Dinner \n",
        euros(9_000),
        ana(),
        Split::equal([ana()]),
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(expense.name(), "Dinner");

    for name in ["", "   "] {
        assert_eq!(
            dinner()
                .name(name)
                .paid_by(ana())
                .split(Split::equal([ana()]))
                .build(),
            Err(ExpenseError::EmptyName),
            "{name:?}"
        );
    }
}

/// An expense started with one constructor would come out with the payers
/// or the split of another.
#[test]
fn every_constructor_sets_its_payers_and_its_split() {
    let pizza = || item("Pizza", 9_000);
    let payers = Split::amounts([
        MemberAmount::new(ana(), euros(5_000)),
        MemberAmount::new(bob(), euros(4_000)),
    ]);
    let everyone = Split::equal([ana(), bob(), carol()]);

    // One payer and a whole split.
    let whole = Expense::builder(
        "Dinner",
        euros(9_000),
        bob(),
        everyone.clone(),
        september_23(),
    )
    .build()
    .unwrap();

    assert_eq!(whole.payers(), &Split::equal([bob()]));
    assert_eq!(whole.split(), &ExpenseSplit::Whole(everyone.clone()));

    // Several payers and a whole split.
    let shared = Expense::builder(
        "Dinner",
        euros(9_000),
        payers.clone(),
        everyone.clone(),
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(shared.payers(), &payers);
    assert_eq!(shared.split(), &ExpenseSplit::Whole(everyone));

    // One payer and items.
    let itemised = Expense::builder("Dinner", euros(9_000), bob(), [pizza()], september_23())
        .build()
        .unwrap();
    assert_eq!(itemised.payers(), &Split::equal([bob()]));
    assert_eq!(itemised.split(), &ExpenseSplit::Itemised(vec![pizza()]));

    // Several payers and items.
    let shared_receipt = Expense::builder(
        "Dinner",
        euros(9_000),
        payers.clone(),
        [pizza()],
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(shared_receipt.payers(), &payers);
    assert_eq!(
        shared_receipt.split(),
        &ExpenseSplit::Itemised(vec![pizza()])
    );
}

/// Correcting the payers or the split before saving would keep what the
/// constructor or an earlier call set.
#[test]
fn the_last_setter_wins() {
    let payers = || Split::amounts([MemberAmount::new(bob(), euros(9_000))]);

    // A list of payers after a single payer, and the reverse.
    let listed = dinner().paid_by(ana()).payers(payers()).build().unwrap();

    assert_eq!(listed.payers(), &payers());

    let single = dinner().payers(payers()).paid_by(carol()).build().unwrap();
    assert_eq!(single.payers(), &Split::equal([carol()]));

    // Items after a whole split, and the reverse.
    let receipt = dinner()
        .split(Split::equal([ana()]))
        .items([item("Pizza", 9_000)])
        .build()
        .unwrap();
    assert_eq!(
        receipt.split(),
        &ExpenseSplit::Itemised(vec![item("Pizza", 9_000)])
    );

    let whole = dinner()
        .items([item("Pizza", 9_000)])
        .split(Split::equal([bob()]))
        .build()
        .unwrap();
    assert_eq!(whole.split(), &ExpenseSplit::Whole(Split::equal([bob()])));

    // The same setter twice: `paid_by`.
    let expense = dinner()
        .paid_by(ana())
        .paid_by(bob())
        .split(Split::equal([ana()]))
        .build()
        .unwrap();
    assert_eq!(expense.payers(), &Split::equal([bob()]));

    // `payers` twice.
    let payers_twice = dinner()
        .payers(Split::amounts([MemberAmount::new(ana(), euros(9_000))]))
        .payers(Split::amounts([MemberAmount::new(bob(), euros(9_000))]))
        .split(Split::equal([ana()]))
        .build()
        .unwrap();
    assert_eq!(
        payers_twice.payers(),
        &Split::amounts([MemberAmount::new(bob(), euros(9_000))])
    );

    // `split` twice.
    let split_twice = dinner()
        .paid_by(ana())
        .split(Split::equal([ana()]))
        .split(Split::equal([bob()]))
        .build()
        .unwrap();
    assert_eq!(
        split_twice.split(),
        &ExpenseSplit::Whole(Split::equal([bob()]))
    );

    // `items` twice.
    let items_twice = dinner()
        .paid_by(ana())
        .items([item("Pizza", 9_000)])
        .items([item("Wine", 9_000)])
        .build()
        .unwrap();
    assert_eq!(
        items_twice.split(),
        &ExpenseSplit::Itemised(vec![item("Wine", 9_000)])
    );
}

/// A note left blank would be stored as an empty string and shown as
/// an empty line.
#[test]
fn the_description_is_trimmed_and_blank_clears_it() {
    let builder = || dinner().paid_by(ana()).split(Split::equal([ana()]));

    let expense = builder().note("  Birthday \n").build().unwrap();

    assert_eq!(expense.note(), Some("Birthday"));

    // Blank text is no note.
    let blank_description_expense = builder().note("   ").build().unwrap();
    assert_eq!(blank_description_expense.note(), None);

    // Blank text clears a note set before.
    let cleared_description_expense = full_expense().to_builder().note("").build().unwrap();
    assert_eq!(cleared_description_expense.note(), None);
}

/// An app could remove a note only by passing blank text, or a note set before
/// the clear, or after it, would end up otherwise than the last call says.
#[test]
fn clearing_the_description_removes_it_and_the_last_call_wins() {
    let cleared = full_expense().to_builder().clear_note().build().unwrap();
    assert_eq!(cleared.note(), None);

    let builder = || dinner().paid_by(ana()).split(Split::equal([ana()]));
    let set_after = builder().clear_note().note("Birthday").build().unwrap();

    assert_eq!(set_after.note(), Some("Birthday"));

    let cleared_after = builder().note("Birthday").clear_note().build().unwrap();
    assert_eq!(cleared_after.note(), None);
}

/// Optional details could not be added, or not removed once added.
#[test]
fn optional_fields_are_set_and_cleared_with_none() {
    let expense = full_expense();
    assert_eq!(expense.category(), CategoryId::new("food").unwrap());
    assert_eq!(expense.time(), Some(TimeOfDay::new(20, 30).unwrap()));

    let expense = expense
        .to_builder()
        .category(CategoryId::UNCATEGORISED)
        .time(None)
        .build()
        .unwrap();
    assert_eq!(expense.category(), CategoryId::UNCATEGORISED);
    assert_eq!(expense.time(), None);
}
