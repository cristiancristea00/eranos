//! Editing an expense: an edit that gave it another identifier, dropped a
//! field nobody edited, refused a new form of payers or of split, or kept the
//! rate of a replaced cost would save another expense than the one shown.

use super::*;

/// Correcting an expense's amount would keep a rate the new cost does not
/// have, or drop the rate of a corrected conversion.
#[test]
fn a_replaced_cost_brings_its_own_rate() {
    let expense = full_expense();
    let rate = ExchangeRate::parse("4.9765").unwrap();

    assert_eq!(expense.cost(), euros(9_000).at(rate));
    assert_eq!(expense.exchange_rate(), rate);

    // A plain amount makes the cost local; Ana pays the new total.
    let local_expense = expense
        .to_builder()
        .cost(euros(4_000))
        .paid_by(ana())
        .build()
        .unwrap();
    assert_eq!(local_expense.cost(), Cost::from(euros(4_000)));

    // A corrected conversion keeps its rate.
    let corrected_expense = expense
        .to_builder()
        .cost(expense.cost().with_amount(euros(4_000)))
        .paid_by(ana())
        .build()
        .unwrap();
    assert_eq!(corrected_expense.cost(), euros(4_000).at(rate));
}

/// Two expenses would share an identifier, and with it their tie rotation,
/// or an edited expense would become another entry.
#[test]
fn an_expense_keeps_its_identifier_through_edits() {
    let expense = full_expense();
    assert_ne!(full_expense().id(), expense.id());

    let renamed = expense.to_builder().name("Supper").build().unwrap();
    assert_eq!(renamed.id(), expense.id());
}

/// An expense from an app's own store would get another identifier than its
/// key, and so another tie rotation on every device, a constructor that
/// generates one would repeat it, or an edit would lose it or keep it when
/// the edit gives another.
#[test]
fn an_expense_takes_the_identifier_it_is_given() {
    let id = ExpenseId::new("Ωmega dinner").unwrap();
    let (amount, date) = (euros(9_000), september_23());
    let (payers, split) = (Split::equal([ana()]), Split::equal([ana(), bob()]));
    let items = [item("Soup", 9_000)];

    // Each constructor that takes an identifier keeps it.
    for builder in [
        Expense::builder_with_id(id, "Dinner", amount, ana(), split.clone(), date),
        Expense::builder_with_id(id, "Dinner", amount, payers.clone(), split.clone(), date),
        Expense::builder_with_id(id, "Dinner", amount, ana(), items.clone(), date),
        Expense::builder_with_id(id, "Dinner", amount, payers.clone(), items.clone(), date),
    ] {
        assert_eq!(builder.build().unwrap().id(), id);
    }

    // Each of their twins generates one of its own.
    let generated: BTreeSet<ExpenseId> = [
        Expense::builder("Dinner", amount, ana(), split.clone(), date),
        Expense::builder("Dinner", amount, payers.clone(), split, date),
        Expense::builder("Dinner", amount, ana(), items.clone(), date),
        Expense::builder("Dinner", amount, payers, items, date),
    ]
    .into_iter()
    .map(|builder| builder.build().unwrap().id())
    .collect();
    assert_eq!(generated.len(), 4);
    assert!(!generated.contains(&id));

    let expense = dinner().id(id).build().unwrap();
    assert_eq!(expense.id(), id);

    // An edit keeps it.
    let renamed = expense.to_builder().name("Supper").build().unwrap();
    assert_eq!(renamed.id(), id);

    // The last call wins, and nothing else changes.
    let other = ExpenseId::new("zz").unwrap();
    let moved = expense.to_builder().id(other).build().unwrap();

    assert_eq!(moved.id(), other);
    assert_eq!(moved.to_builder().id(id).build().unwrap(), expense);
}

/// Editing an expense would silently drop fields that were not edited.
#[test]
fn to_builder_rebuilds_an_equal_expense() {
    // Every optional field set, whole split.
    let expense = full_expense();
    assert_eq!(expense.to_builder().build().unwrap(), expense);

    let itemised = itemised_expense();
    assert_eq!(itemised.to_builder().build().unwrap(), itemised);
}

/// Turning a whole expense into a receipt, or back, would be refused as a
/// conflict with the split it already has.
#[test]
fn a_rebuilt_expense_accepts_a_new_form_of_split() {
    // Whole into itemised.
    let expense = full_expense()
        .to_builder()
        .items([item("Pizza", 9_000)])
        .build()
        .unwrap();
    assert_eq!(
        expense.split(),
        &ExpenseSplit::Itemised(vec![item("Pizza", 9_000)])
    );

    // Itemised into whole.
    let whole_expense = itemised_expense()
        .to_builder()
        .split(Split::equal([bob()]))
        .build()
        .unwrap();
    assert_eq!(
        whole_expense.split(),
        &ExpenseSplit::Whole(Split::equal([bob()]))
    );
}

/// Changing who paid an expense would be refused as a conflict with the
/// payers it already has.
#[test]
fn a_rebuilt_expense_accepts_a_new_form_of_payers() {
    // A single payer into a list.
    let expense = itemised_expense()
        .to_builder()
        .payers(Split::amounts([
            MemberAmount::new(ana(), euros(4_500)),
            MemberAmount::new(bob(), euros(4_500)),
        ]))
        .build()
        .unwrap();
    assert_eq!(
        expense.payers(),
        &Split::amounts([
            MemberAmount::new(ana(), euros(4_500)),
            MemberAmount::new(bob(), euros(4_500))
        ])
    );

    // A list into a single payer.
    let single_payer_expense = full_expense()
        .to_builder()
        .paid_by(carol())
        .build()
        .unwrap();
    assert_eq!(single_payer_expense.payers(), &Split::equal([carol()]));
}

/// Editing an expense's name, cost, or date would be lost or skip
/// validation.
#[test]
fn builder_setters_replace_each_field() {
    let base = || {
        dinner()
            .paid_by(ana())
            .split(Split::equal([ana(), bob()]))
            .build()
            .unwrap()
    };

    // Name, cost, and date replaced.
    let lunch_date = CalendarDate::new(2026, 9, 24).unwrap();
    let lunch = base()
        .to_builder()
        .name("Lunch")
        .cost(euros(3_000))
        .date(lunch_date)
        .build()
        .unwrap();

    assert_eq!(lunch.name(), "Lunch");
    assert_eq!(lunch.amount(), euros(3_000));
    assert_eq!(lunch.total(), euros(3_000));
    assert_eq!(lunch.date(), lunch_date);

    // A replaced cost is validated again.
    assert_eq!(
        base().to_builder().cost(euros(0)).build(),
        Err(ExpenseError::NonPositiveAmount)
    );
}

/// The exchange rate fixed when a group changes currency would not be
/// stored, could not be removed, or would change something else.
#[test]
fn a_rate_is_replaced_or_cleared_in_place() {
    let rate = ExchangeRate::parse("0.2011").unwrap();

    // Replaced, and only the cost changes.
    let expense = full_expense();
    let mut converted = expense.clone();

    rerate(&mut converted, Some(rate));

    assert_eq!(converted.cost(), euros(9_000).at(rate));
    assert_eq!(
        converted,
        expense
            .to_builder()
            .cost(euros(9_000).at(rate))
            .build()
            .unwrap()
    );

    let mut local = converted;
    rerate(&mut local, None);

    assert_eq!(local.cost(), Cost::from(euros(9_000)));
}

/// The expenses of a removed category would lose their identifier or
/// another detail when they move to Uncategorised.
#[test]
fn an_expense_moves_to_a_category_in_place_and_keeps_the_rest() {
    let expense = full_expense();
    let mut moved = expense.clone();

    recategorise(&mut moved, CategoryId::UNCATEGORISED);

    assert_eq!(moved.category(), CategoryId::UNCATEGORISED);
    assert_eq!(
        moved,
        expense
            .to_builder()
            .category(CategoryId::UNCATEGORISED)
            .build()
            .unwrap()
    );
}

/// An edit that moves money would leave the group's totals as they were, or
/// one that changes only the words would divide the expense again.
#[test]
fn versions_have_the_same_totals_unless_an_edit_moves_money() {
    let original = dinner().build().unwrap();
    let keeps_totals =
        |edited: ExpenseBuilder| has_same_totals(&original, &edited.build().unwrap());
    let edit = || original.to_builder();

    assert!(keeps_totals(edit()));
    assert!(keeps_totals(
        edit()
            .name("Supper")
            .note("Late")
            .date(CalendarDate::new(2026, 9, 24).unwrap())
            .time(TimeOfDay::new(21, 30).unwrap())
    ));

    for moved in [
        // The identifier decides who gets a leftover cent.
        edit().id(ExpenseId::new("supper").unwrap()),
        edit().cost(euros(9_001)),
        edit().cost(euros(9_000).at(ExchangeRate::ONE)),
        edit().tip(TipRule::percentage(per_cent("10"))),
        edit().category(CategoryId::new("food").unwrap()),
        edit().paid_by(bob()),
        edit().split(Split::equal([ana(), bob()])),
    ] {
        assert!(!keeps_totals(moved.clone()), "{moved:?}");
    }
}
