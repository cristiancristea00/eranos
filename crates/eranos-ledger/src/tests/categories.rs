//! The totals of each category, for the group and for each member. A row
//! lost, listed out of order, left behind at zero, or shown under another
//! member would tell someone that they spent what they did not.

use super::*;

/// The spending of `total` minor units in `category`.
const fn category_total(category: CategoryId, total: i64) -> CategoryTotal {
    CategoryTotal {
        category,
        total: eur(total),
    }
}

/// Removing a category would leave a row behind, or give Uncategorised
/// other totals than if the expenses had always been filed there.
#[test]
fn moving_a_category_equals_filing_its_expenses_there_from_the_start() {
    let (ana, bob) = (member(1), member(2));
    let (food, fuel, rent) = (category(1), category(2), category(3));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let taxi = expense(600, bob, &[share(ana, 600)]);
    let mut moved = ledger_of(&[filed(&lunch, food), filed(&taxi, fuel)]);

    moved.move_category(food, fuel);

    assert_eq!(moved, ledger_of(&[filed(&lunch, fuel), filed(&taxi, fuel)]));

    // A category without totals moves nothing.
    moved.move_category(food, rent);

    assert_eq!(moved, ledger_of(&[filed(&lunch, fuel), filed(&taxi, fuel)]));

    // One that had no totals of its own takes them.
    moved.move_category(fuel, rent);

    assert_eq!(moved, ledger_of(&[filed(&lunch, rent), filed(&taxi, rent)]));
}

/// A regression witness: with one map keyed by member and category, a
/// member's rows were read from the member's Uncategorised row onwards, so
/// the rows of a category whose identifier sorts before the nil UUID text,
/// such as `-food`, vanished from the member's totals. Uncategorised is
/// listed first, in the group's totals and in each member's.
#[test]
fn a_category_that_sorts_before_uncategorised_keeps_its_rows_and_its_place() {
    let (ana, bob) = (member(1), member(2));
    let food = CategoryId::new("-food").unwrap();
    let fuel = category(1);

    assert!(CategoryId::UNCATEGORISED > food);

    let lunch = expense(1000, ana, &[share(ana, 400), share(bob, 600)]);
    let taxi = expense(300, bob, &[share(ana, 300)]);
    let snack = expense(200, ana, &[share(ana, 200)]);
    let mut ledger = ledger_of(&[
        filed(&lunch, food),
        filed(&taxi, fuel),
        filed(&snack, CategoryId::UNCATEGORISED),
    ]);

    let summary = ledger.summary();

    assert_eq!(
        summary.member_category_totals(ana).collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 200),
            category_total(food, 400),
            category_total(fuel, 300),
        ]
    );
    assert_eq!(
        summary.member_category_totals(bob).collect::<Vec<_>>(),
        [category_total(food, 600)]
    );
    assert_eq!(summary.member_category_total(bob, food), eur(600));
    assert_eq!(
        summary.category_totals().collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 200),
            category_total(food, 1000),
            category_total(fuel, 300),
        ]
    );

    // Removing the category moves its rows to Uncategorised.
    ledger.move_category(food, CategoryId::UNCATEGORISED);

    assert_eq!(
        ledger
            .summary()
            .member_category_totals(bob)
            .collect::<Vec<_>>(),
        [category_total(CategoryId::UNCATEGORISED, 600)]
    );
}

/// A member whose last category total returns to zero would keep a row of
/// that category, and the summary would differ from one that never saw the
/// member's entries there.
#[test]
fn a_category_without_a_members_spending_leaves_them_no_row() {
    let (ana, bob) = (member(1), member(2));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let taxi = expense(600, ana, &[share(ana, 300), share(bob, 300)]);
    let mut ledger = ledger_of(&[filed(&lunch, category(1)), filed(&taxi, category(2))]);

    ledger
        .apply(&Change::Remove(filed(&lunch, category(1))))
        .unwrap();

    assert_eq!(ledger, ledger_of(&[filed(&taxi, category(2))]));
    assert_eq!(ledger.summary().member_category_totals(ana).count(), 1);
    assert_eq!(
        ledger.summary().member_category_total(ana, category(1)),
        eur(0)
    );
}

/// Per-member category totals list only that member's categories,
/// uncategorised first, and never leak another member's rows.
#[test]
fn member_category_totals_list_only_that_member() {
    let (ana, bob) = (member(1), member(2));
    let (food, fuel) = (category(1), category(2));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let taxi = expense(600, bob, &[share(ana, 600)]);
    let snack = expense(300, ana, &[share(ana, 300)]);

    // The later categories come first, so the order of the rows is not the
    // order the entries came in.
    let ledger = ledger_of(&[
        filed(&taxi, fuel),
        filed(&lunch, food),
        filed(&snack, CategoryId::UNCATEGORISED),
    ]);

    let summary = ledger.summary();

    assert_eq!(
        summary.member_category_totals(ana).collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 300),
            category_total(food, 500),
            category_total(fuel, 600),
        ]
    );
    assert_eq!(
        summary.member_category_totals(bob).collect::<Vec<_>>(),
        [category_total(food, 500)]
    );
    assert_eq!(
        summary.category_totals().collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 300),
            category_total(food, 1000),
            category_total(fuel, 600),
        ]
    );
}

/// A member whose rows lie between other members' would have their list cut
/// short, or padded with a neighbour's rows.
#[test]
fn member_category_totals_list_a_member_between_others_whole() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let (food, fuel) = (category(1), category(2));
    let everyone = [share(ana, 200), share(bob, 200), share(carol, 200)];
    let (rent, lunch) = (expense(600, ana, &everyone), expense(600, carol, &everyone));
    let snack = expense(400, bob, &[share(bob, 400)]);
    let ledger = ledger_of(&[
        filed(&rent, CategoryId::UNCATEGORISED),
        filed(&snack, food),
        filed(&lunch, fuel),
    ]);

    let summary = ledger.summary();

    assert_eq!(
        summary.member_category_totals(bob).collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 200),
            category_total(food, 400),
            category_total(fuel, 200),
        ]
    );

    // The members before and after keep their own rows.
    for neighbour in [ana, carol] {
        assert_eq!(
            summary
                .member_category_totals(neighbour)
                .collect::<Vec<_>>(),
            [
                category_total(CategoryId::UNCATEGORISED, 200),
                category_total(fuel, 200),
            ]
        );
    }
}
