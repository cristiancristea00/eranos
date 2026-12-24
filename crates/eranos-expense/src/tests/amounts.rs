//! The amounts of an expense: items or shares that miss the amount, payers
//! that leave the tip unpaid, or an amount or a tip in another currency,
//! below zero, or out of range would leave balances that do not add up.

use std::assert_matches;

use super::*;

/// A free or negative expense would be accepted and move balances the wrong
/// way.
#[test]
fn a_non_positive_amount_is_rejected() {
    for amount in [euros(0), euros(-9_000)] {
        assert_eq!(
            dinner()
                .cost(amount)
                .paid_by(ana())
                .split(Split::equal([ana()]))
                .build(),
            Err(ExpenseError::NonPositiveAmount)
        );
    }
}

/// An itemised expense without lines would be accepted and nobody would
/// share its cost.
#[test]
fn an_itemised_expense_without_items_is_rejected() {
    // An empty receipt.
    assert_eq!(
        dinner().paid_by(ana()).items([]).build(),
        Err(ExpenseError::NoItems)
    );
}

/// Receipt lines that miss the amount would leave part of it unshared or
/// charge too much.
#[test]
fn items_must_add_up_to_the_amount() {
    // Lines of 50.00 and 40.00 on a 90.00 receipt.
    let expense = dinner()
        .paid_by(ana())
        .items([item("Pizza", 5_000), item("Wine", 4_000)])
        .build()
        .unwrap();
    assert_matches!(
        expense.split(),
        ExpenseSplit::Itemised(items) if 2 == items.len()
    );

    // Lines of 50.00 and 30.00.
    assert_eq!(
        dinner()
            .paid_by(ana())
            .items([item("Pizza", 5_000), item("Wine", 3_000)])
            .build(),
        Err(ExpenseError::ItemsDoNotAddUp {
            expected: euros(9_000),
            actual: euros(8_000)
        })
    );

    // Item totals whose sum leaves the 64-bit range.
    assert_eq!(
        dinner()
            .paid_by(ana())
            .items([item("Yacht", i64::MAX), item("Yacht", i64::MAX)])
            .build(),
        Err(ExpenseError::Overflow)
    );
}

/// A free line, whose total rounds to zero, would be refused though the
/// receipt lists it, or count towards the amount; and an expense of free
/// lines alone would record a purchase that cost nothing.
#[test]
fn a_free_line_adds_nothing_and_an_expense_of_free_lines_is_refused() {
    let free = ExpenseItem::builder("Mint", euros(1), [bob()])
        .quantity(Quantity::parse("0.4").unwrap())
        .build()
        .unwrap();

    // Beside a line of 90.00, the free line leaves the amount at 90.00.
    let expense = dinner()
        .paid_by(ana())
        .items([item("Dinner", 9_000), free.clone()])
        .build()
        .unwrap();

    assert_matches!(
        expense.split(),
        ExpenseSplit::Itemised(items) if 2 == items.len()
    );

    // On its own, it adds up to an amount of zero, which no expense has.
    assert_eq!(
        Expense::builder("Mint", euros(0), ana(), [free.clone()], september_23()).build(),
        Err(ExpenseError::NonPositiveAmount)
    );

    // Any positive amount is more than its line adds up to.
    assert_eq!(
        Expense::builder("Mint", euros(1), ana(), [free], september_23()).build(),
        Err(ExpenseError::ItemsDoNotAddUp {
            expected: euros(1),
            actual: euros(0)
        })
    );
}

/// A line priced in dollars would be counted as euros on a euro receipt.
#[test]
fn an_item_in_another_currency_is_rejected() {
    // A dollar line on a euro receipt.
    let dollars = ExpenseItem::builder(
        "Pizza",
        Money::from_minor_units(9_000, CurrencyCode::USD),
        [ana()],
    )
    .build()
    .unwrap();
    assert_eq!(
        dinner().paid_by(ana()).items([dollars]).build(),
        Err(ExpenseError::CurrencyMismatch {
            expected: CurrencyCode::EUR,
            found: CurrencyCode::USD
        })
    );
}

/// Participants would be charged the tip twice: once in their shares and
/// once in the tip itself.
#[test]
fn the_participants_divide_the_amount_before_the_tip() {
    let tipped = || {
        dinner()
            .paid_by(ana())
            .tip(TipRule::percentage(per_cent("10")))
    };

    // Shares of the 90.00 amount.
    let split = Split::amounts([
        MemberAmount::new(ana(), euros(4_500)),
        MemberAmount::new(bob(), euros(4_500)),
    ]);

    assert!(tipped().split(split).build().is_ok());

    // Shares of the 99.00 total.
    let shares_of_the_total = Split::amounts([
        MemberAmount::new(ana(), euros(4_950)),
        MemberAmount::new(bob(), euros(4_950)),
    ]);
    assert_eq!(
        tipped().split(shares_of_the_total).build(),
        Err(ExpenseError::AmountsDoNotAddUp {
            expected: euros(9_000),
            actual: euros(9_900)
        })
    );

    // Any other invalid split.
    assert_eq!(
        tipped().split(Split::equal([])).build(),
        Err(ExpenseError::EmptySplit)
    );
}

/// The payers' shares would leave the tip unpaid, and the balances would
/// not add up to zero.
#[test]
fn the_payers_cover_the_amount_plus_the_tip() {
    let tipped = || {
        dinner()
            .split(Split::equal([ana(), bob()]))
            .tip(TipRule::percentage(per_cent("10")))
    };

    // Payments adding up to the 99.00 total.
    let payers = Split::amounts([
        MemberAmount::new(ana(), euros(5_000)),
        MemberAmount::new(bob(), euros(4_900)),
    ]);

    assert!(tipped().payers(payers).build().is_ok());

    // Payments adding up to the 90.00 amount only.
    assert_eq!(
        tipped()
            .payers(Split::amounts([MemberAmount::new(ana(), euros(9_000))]))
            .build(),
        Err(ExpenseError::AmountsDoNotAddUp {
            expected: euros(9_900),
            actual: euros(9_000)
        })
    );

    // Any other invalid payers.
    assert_eq!(
        tipped().payers(Split::equal([])).build(),
        Err(ExpenseError::EmptySplit)
    );
}

/// The apps would show a total without the tip, or a tip that differs from
/// the one entered.
#[test]
fn total_and_tip_amount_include_the_tip() {
    let tipped = |tip: TipRule| {
        dinner()
            .paid_by(ana())
            .split(Split::equal([ana(), bob()]))
            .tip(tip)
            .build()
            .unwrap()
    };

    // A percentage tip.
    let expense = tipped(TipRule::percentage(per_cent("10")));

    assert_eq!(expense.tip(), TipRule::percentage(per_cent("10")));
    assert_eq!(expense.tip_amount(), euros(900));
    assert_eq!(expense.total(), euros(9_900));

    // A fixed tip.
    let fixed_tip_expense = tipped(TipRule::fixed(euros(500)));
    assert_eq!(fixed_tip_expense.tip_amount(), euros(500));
    assert_eq!(fixed_tip_expense.total(), euros(9_500));

    // A zero tip.
    let zero_tip_expense = tipped(TipRule::fixed(euros(0)));
    assert_eq!(zero_tip_expense.tip_amount(), euros(0));
    assert_eq!(zero_tip_expense.total(), euros(9_000));

    // A cleared tip.
    let cleared_tip_expense = expense.to_builder().tip(TipRule::NONE).build().unwrap();
    assert_eq!(cleared_tip_expense.tip(), TipRule::NONE);
    assert_eq!(cleared_tip_expense.total(), euros(9_000));
}

/// A negative or foreign tip would be added to the total.
#[test]
fn an_invalid_fixed_tip_is_rejected() {
    let builder = || dinner().paid_by(ana()).split(Split::equal([ana()]));

    assert_eq!(
        builder().tip(TipRule::fixed(euros(-100))).build(),
        Err(ExpenseError::NegativeTip)
    );

    // Another currency.
    let dollars = Money::from_minor_units(100, CurrencyCode::USD);
    assert_eq!(
        builder().tip(TipRule::fixed(dollars)).build(),
        Err(ExpenseError::CurrencyMismatch {
            expected: CurrencyCode::EUR,
            found: CurrencyCode::USD
        })
    );
}

/// A total too large for 64-bit minor units would wrap around to a wrong
/// amount.
#[test]
fn a_total_out_of_range_is_rejected() {
    let largest = || {
        Expense::builder(
            "Yacht",
            euros(i64::MAX),
            ana(),
            Split::equal([ana()]),
            september_23(),
        )
    };

    // The largest amount without a tip.
    assert!(largest().build().is_ok());

    // A fixed tip on top of it.
    assert_eq!(
        largest().tip(TipRule::fixed(euros(1))).build(),
        Err(ExpenseError::Overflow)
    );

    // A percentage tip that does not fit on its own.
    assert_eq!(
        largest().tip(TipRule::percentage(per_cent("200"))).build(),
        Err(ExpenseError::Overflow)
    );
}
