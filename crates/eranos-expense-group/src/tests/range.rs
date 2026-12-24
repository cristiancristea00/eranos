//! Amounts at the end of their range. Each way to push a total or a
//! converted amount past it, by adding, replacing, or removing an entry, or by
//! changing the currency, is refused and leaves the group as it was; let
//! through, it would show a wrong total.

use super::*;

/// Amounts for the range tests, in euro cents: two of `LARGE` fit in an
/// amount, and `HUGE` leaves room for less than `EXTRA`.
const LARGE: i64 = 4_000_000_000_000_000_000;
const HUGE: i64 = 9_000_000_000_000_000_000;
const EXTRA: i64 = 1_000_000_000_000_000_000;

/// `HUGE` in lei: out of range once converted at two euros per leu.
fn huge_in_lei() -> Money {
    Money::from_minor_units(HUGE, CurrencyCode::RON)
}

/// Moves the group to lei at 2 lei per euro.
fn doubled(group: &mut ExpenseGroup) -> Result<(), ExpenseGroupError> {
    group.change_currency(
        CurrencyCode::RON,
        &[CurrencyRate::new(CurrencyCode::EUR, two())],
    )
}

/// A change whose totals would overflow, or whose conversion leaves the
/// range of an amount, is refused and leaves the group unchanged.
#[test]
fn an_overflowing_expense_is_refused() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let huge = || {
        let amount = Money::from_minor_units(i64::MAX, CurrencyCode::EUR);

        Expense::builder("Huge", amount, ana, Split::equal([bob]), day())
            .build()
            .unwrap()
    };

    group.add_expense(huge()).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_expense(huge())
    });
    let foreign = Expense::builder(
        "Foreign",
        huge_in_lei().at(two()),
        ana,
        Split::equal([bob]),
        day(),
    )
    .build()
    .unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_expense(foreign)
    });
}

/// A currency change that would convert an expense out of range changes
/// nothing.
#[test]
fn a_currency_change_converting_an_expense_out_of_range_changes_nothing() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(HUGE), ana, bob)).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, doubled);
}

/// A currency change that would convert a transfer out of range changes
/// nothing.
#[test]
fn a_currency_change_converting_a_transfer_out_of_range_changes_nothing() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_transfer(sent(ana, bob, cents(HUGE))).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, doubled);
}

/// A currency change whose entries convert in range but whose totals do
/// not changes nothing.
#[test]
fn a_currency_change_with_totals_out_of_range_changes_nothing() {
    // Each doubles to 8e18; together they are past i64::MAX.
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();

    for _ in 0..2 {
        group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();
    }

    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, doubled);
}

/// A replacement that would push a total out of range, or whose conversion
/// leaves the range, is refused and leaves the original in place.
#[test]
fn a_replacement_out_of_range_is_refused() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();

    let second = group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();

    // LARGE and HUGE together are past i64::MAX.
    let huge = edited_expense(&group, second, |builder| builder.cost(cents(HUGE)));

    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_expense(huge)
    });
    let foreign = edited_expense(&group, second, |builder| {
        builder.cost(huge_in_lei().at(two()))
    });
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_expense(foreign)
    });
}

/// Removing an expense can overflow too, when it is what keeps two large
/// balances in range; the removal is then refused.
#[test]
fn removing_an_expense_out_of_range_is_refused() {
    // Ana and Bob pay LARGE for each other and Bob sends Ana HUGE: without
    // Ana's payment for Bob, Ana would owe 1.3e19.
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(LARGE), bob, ana)).unwrap();

    let for_bob = group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();
    group.add_transfer(sent(bob, ana, cents(HUGE))).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.remove_expense(for_bob)
    });
}

/// Removing a transfer can overflow too, when it is what keeps a large
/// balance in range; the removal is then refused.
#[test]
fn removing_a_transfer_out_of_range_is_refused() {
    // Ana is owed HUGE and passes on to Carol what Bob paid her back:
    // without Bob's repayment, Ana would be owed 1e19.
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    group.add_expense(paid_for(cents(HUGE), ana, bob)).unwrap();

    let repayment = group.add_transfer(sent(bob, ana, cents(EXTRA))).unwrap();
    group.add_transfer(sent(ana, carol, cents(EXTRA))).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.remove_transfer(repayment)
    });
}

/// A transfer that would push a balance out of range, or whose conversion
/// leaves the range, is refused; so is a replacement with either problem
/// or with a stranger in it.
#[test]
fn a_transfer_out_of_range_is_refused() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(HUGE), ana, bob)).unwrap();

    // Ana is owed HUGE; sending Bob EXTRA would put her past i64::MAX.
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_transfer(sent(ana, bob, cents(EXTRA)))
    });
    let foreign = Transfer::builder(bob, ana, huge_in_lei().at(two()), day())
        .build()
        .unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_transfer(foreign.clone())
    });

    let repayment = group.add_transfer(sent(bob, ana, cents(EXTRA))).unwrap();

    // The other way round, Ana would be owed 1e19.
    let reversed = edited_transfer(&group, repayment, |builder| {
        builder.sender(ana).receiver(bob)
    });

    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_transfer(reversed)
    });
    let converted = edited_transfer(&group, repayment, |builder| builder.cost(foreign.cost()));
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_transfer(converted)
    });
    let stranger = MemberId::new("stranger").unwrap();
    let from_a_stranger = edited_transfer(&group, repayment, |builder| builder.sender(stranger));

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(stranger),
        |group| group.replace_transfer(from_a_stranger),
    );
}
