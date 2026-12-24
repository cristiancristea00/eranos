//! The categories of a group. Two that users see as one, a built-in one that
//! was removed or renamed, or a removed one that took its expenses' totals
//! with it would show spending under the wrong name.

use super::*;

/// Category names are unique under canonical caseless matching, renames
/// keep that rule, and an unused category is removed.
#[test]
fn categories_keep_unique_names() {
    let Trip { mut group, .. } = trip();
    let food = group.add_category(Category::new("Food").unwrap()).unwrap();
    let fuel = group.add_category(Category::new("Fuel").unwrap()).unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: food },
        |group| group.add_category(Category::new("FOOD").unwrap()),
    );

    // Renaming to its own name in another case is fine; to another's is not.
    let renamed = group.category(food).unwrap().renamed("food").unwrap();
    group.replace_category(renamed).unwrap();

    let clashing = group.category(fuel).unwrap().renamed("Food").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: food },
        |group| group.replace_category(clashing),
    );

    // The same category is added once.
    let again = group.category(fuel).unwrap().renamed("Other").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(fuel),
        |group| group.add_category(again),
    );

    // An unused one goes, and unknown ones are reported.
    let removed = group.remove_category(fuel).unwrap();
    assert_eq!(removed.name(), "Fuel");

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownCategory(fuel),
        |group| group.remove_category(fuel),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownCategory(fuel),
        |group| group.replace_category(removed),
    );

    assert_eq!(
        group.categories().map(Category::id).collect::<Vec<_>>(),
        vec![CategoryId::UNCATEGORISED, food]
    );
    assert_eq!(group.category(food).map(Category::name), Some("food"));
}

/// A group would hold `Straße` and `STRASSE`, or a composed and a
/// decomposed `Café`, as two categories that users see as one.
#[test]
fn category_names_compare_by_canonical_caseless_matching() {
    let Trip { mut group, .. } = trip();
    let street = group
        .add_category(Category::new("Straße").unwrap())
        .unwrap();
    let cafe = group.add_category(Category::new("Café").unwrap()).unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: street },
        |group| group.add_category(Category::new("STRASSE").unwrap()),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: cafe },
        |group| group.add_category(Category::new("Cafe\u{301}").unwrap()),
    );
}

/// The built-in category would be removed, renamed, or added a second time,
/// leaving expenses with a category the group does not have.
#[test]
fn the_built_in_category_stays() {
    let Trip { mut group, .. } = trip();
    let built_in = group.category(CategoryId::UNCATEGORISED).unwrap().clone();

    assert_eq!(built_in.name(), "Uncategorised");
    assert_eq!(group.categories().len(), 1);

    assert_unchanged(&mut group, &ExpenseGroupError::BuiltInCategory, |group| {
        group.remove_category(CategoryId::UNCATEGORISED)
    });
    let renamed = built_in.renamed("Other").unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::BuiltInCategory, |group| {
        group.replace_category(renamed)
    });
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(CategoryId::UNCATEGORISED),
        |group| group.add_category(built_in),
    );

    // So is another category under its identifier.
    let other = Category::with_id(CategoryId::UNCATEGORISED, "Other").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(CategoryId::UNCATEGORISED),
        |group| group.add_category(other),
    );

    // Its name is taken, in any case.
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName {
            existing: CategoryId::UNCATEGORISED,
        },
        |group| group.add_category(Category::new("uncategorised").unwrap()),
    );
}

/// Removing a category would lose its expenses' totals, change balances, or
/// drop cached settlements that do not depend on categories.
#[test]
fn removing_a_category_moves_its_expenses_to_uncategorised() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let food = group.add_category(Category::new("Food").unwrap()).unwrap();
    let lunch = Expense::builder("Lunch", eur("20.00"), ana, Split::equal([ana, bob]), day())
        .category(food)
        .build()
        .unwrap();
    let lunch = group.add_expense(lunch).unwrap();

    group
        .add_expense(shared("10.00", bob, &[ana, bob]))
        .unwrap();

    let balances: Vec<_> = group.summary().members().collect();
    group.settlement(SettlementStrategy::Greedy).unwrap();

    assert_eq!(group.summary().category_total(food), eur("20.00"));

    group.remove_category(food).unwrap();

    // The expense and its totals move, per member too.
    assert_eq!(
        group.expense(lunch).map(Expense::category),
        Some(CategoryId::UNCATEGORISED)
    );

    let summary = group.summary();
    assert_eq!(
        summary.category_total(CategoryId::UNCATEGORISED),
        eur("30.00")
    );
    assert_eq!(summary.category_total(food), eur("0"));
    assert_eq!(
        summary.member_category_total(bob, CategoryId::UNCATEGORISED),
        eur("15.00")
    );
    assert_eq!(summary.member_category_totals(bob).count(), 1);

    // Balances, and with them the cached settlement, stay.
    assert_eq!(summary.members().collect::<Vec<_>>(), balances);
    assert!(keeps_a_plan(&group));
    assert_eq!(group.ledger, rebuilt(&group));
}
