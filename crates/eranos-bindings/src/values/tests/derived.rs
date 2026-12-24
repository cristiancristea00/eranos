//! What an expense, an item, and a split derive: the tip, the totals, the
//! discount, and the members. One computed another way than the library's
//! would show a receipt that differs from what the group records.

use std::assert_matches;

use eranos::MemberId;

use super::*;
use crate::expense::{
    Discount, DiscountScope, DiscountValue, ExpenseItem, MemberAmount, TipDistribution, TipRule,
    TipValue,
};
use crate::money::Cost;
use crate::{ExpenseFailure, IdFailure};

/// The identifier of the member `number`; members sort by number.
fn member(number: u8) -> Text {
    MemberId::new(&format!("member-{number:03}"))
        .unwrap()
        .as_str()
        .into()
}

fn equal(members: &[Text]) -> Split {
    Split::Equal {
        members: members.to_vec(),
    }
}

/// A dinner of 30.00 EUR with a 10 % tip, which the first member paid and
/// the third and second share, listed in that order.
fn dinner() -> Expense {
    Expense {
        id: identifier_generate().into(),
        name: "Dinner".into(),
        cost: Cost::Local {
            amount: euros(3_000),
        },
        payers: Split::Amounts {
            shares: vec![MemberAmount {
                member: member(1),
                amount: euros(3_300),
            }],
        },
        split: ExpenseSplit::Whole {
            split: equal(&[member(3), member(2)]),
        },
        date: CalendarDate {
            year: 2026,
            month: 9,
            day: 23,
        },
        tip: TipRule {
            value: TipValue::Percentage {
                basis_points: 1_000,
            },
            distribution: TipDistribution::Proportional,
        },
        time: None,
        category: category_id_uncategorised(),
        note: None,
    }
}

/// An app that left an expense without a tip would give it a tip, or one
/// shared another way than the library's own expense without a tip.
#[test]
fn the_no_tip_rule_is_zero_per_cent_shared_proportionally() {
    let none = tip_rule_none();
    assert_eq!(
        none,
        TipRule {
            value: TipValue::Percentage { basis_points: 0 },
            distribution: TipDistribution::Proportional,
        }
    );
    assert_eq!(none.to_library(), Ok(expenses::TipRule::NONE));
}

/// The tip and the total the apps show for an expense would differ from
/// what the group records when it adds the expense.
#[test]
fn an_expense_derives_its_tip_and_total_as_the_group_does() {
    assert_eq!(expense_tip_amount(&dinner()), Ok(euros(300)));
    assert_eq!(expense_total(&dinner()), Ok(euros(3_300)));

    let untipped = Expense {
        tip: tip_rule_none(),
        ..dinner()
    };
    assert_eq!(expense_tip_amount(&untipped), Ok(euros(0)));
    assert_eq!(expense_total(&untipped), Ok(euros(3_000)));

    let unreadable = Expense {
        cost: Cost::Converted {
            amount: lei(3_000),
            rate: "0".into(),
        },
        ..dinner()
    };

    for refused in [expense_tip_amount(&unreadable), expense_total(&unreadable)] {
        assert_matches!(
            refused,
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidExchangeRate,
                ..
            })
        );
    }

    let negative = Expense {
        tip: TipRule {
            value: TipValue::Percentage { basis_points: -1 },
            distribution: TipDistribution::Equal,
        },
        ..dinner()
    };

    for refused in [expense_tip_amount(&negative), expense_total(&negative)] {
        assert_matches!(
            refused,
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidPercentage,
                ..
            })
        );
    }

    let fixed_in_lei = Expense {
        tip: TipRule {
            value: TipValue::Fixed { amount: lei(100) },
            distribution: TipDistribution::Equal,
        },
        ..dinner()
    };
    assert_matches!(
        expense_tip_amount(&fixed_in_lei),
        Err(EranosError::Expense {
            failure: ExpenseFailure::CurrencyMismatch { .. },
            ..
        })
    );

    let past_the_range = Expense {
        cost: Cost::Local {
            amount: euros(i64::MAX),
        },
        tip: TipRule {
            value: TipValue::Fixed { amount: euros(1) },
            distribution: TipDistribution::Equal,
        },
        ..dinner()
    };
    assert_matches!(
        expense_total(&past_the_range),
        Err(EranosError::Money {
            failure: MoneyFailure::Overflow,
            ..
        })
    );
}

/// The line total the apps show for an item would differ from the one the
/// library adds up against the expense's amount: rounded another way,
/// multiplied as a double, or refused for a free line; and an item the
/// library refuses would show a line total.
#[test]
fn an_item_derives_its_line_total_as_the_library_does() {
    // 0.335 at 1.00 is 33.5 cents.
    let olives = ExpenseItem {
        name: "Olives".into(),
        unit_price: euros(100),
        split: equal(&[member(1), member(2)]),
        quantity: 3_350,
        discount: None,
    };
    assert_eq!(expense_item_line_total(&olives), Ok(euros(34)));

    let cheese = ExpenseItem {
        unit_price: euros(4_200),
        quantity: 3_500,
        ..olives.clone()
    };
    assert_eq!(expense_item_line_total(&cheese), Ok(euros(1_470)));

    let two = ExpenseItem {
        quantity: 20_000,
        ..olives.clone()
    };
    assert_eq!(expense_item_line_total(&two), Ok(euros(200)));

    // A ten-thousandth of a cent rounds to zero: a free line.
    let free = ExpenseItem {
        quantity: 1,
        ..olives.clone()
    };
    assert_eq!(expense_item_line_total(&free), Ok(euros(0)));

    // No quantity, amounts that cannot add up to a free line's zero, and a
    // line past the range.
    assert_eq!(
        expense_item_line_total(&ExpenseItem {
            quantity: 0,
            ..olives
        }),
        Err(money_failure(
            MoneyFailure::InvalidQuantity,
            MoneyError::InvalidQuantity
        ))
    );
    assert_eq!(
        expense_item_line_total(&ExpenseItem {
            split: Split::Amounts {
                shares: vec![MemberAmount {
                    member: member(1),
                    amount: euros(1),
                }],
            },
            ..free
        }),
        Err(EranosError::from(
            eranos::error::ExpenseError::AmountsDoNotAddUp {
                expected: eranos::Money::from_minor_units(0, CurrencyCode::EUR),
                actual: eranos::Money::from_minor_units(1, CurrencyCode::EUR),
            }
        ))
    );
    assert_eq!(
        expense_item_line_total(&ExpenseItem {
            unit_price: euros(i64::MAX),
            ..two
        }),
        Err(EranosError::from(eranos::error::ExpenseError::Overflow))
    );
}

/// The receipt the apps show for a discounted item would differ from the
/// one the library adds up: a percentage rounded another way, a discount
/// off each unit multiplied as one off the line, or columns that do not add
/// up; and an item whose discount the library refuses would show totals.
#[test]
fn an_item_derives_its_discount_as_the_library_does() {
    // Three lemonades at 3.33, half off.
    let lemonades = |scope| ExpenseItem {
        name: "Lemonade".into(),
        unit_price: euros(333),
        split: equal(&[member(1), member(2)]),
        quantity: 30_000,
        discount: Some(Discount {
            value: DiscountValue::Percentage {
                basis_points: 5_000,
            },
            scope,
        }),
    };

    // Off the line: 5.00 off 9.99.
    let off_the_line = lemonades(DiscountScope::Line);

    assert_eq!(
        expense_item_line_total_before_discount(&off_the_line),
        Ok(euros(999))
    );
    assert_eq!(expense_item_discount_amount(&off_the_line), Ok(euros(500)));
    assert_eq!(expense_item_line_total(&off_the_line), Ok(euros(499)));

    // Off each unit: 1.67 off each of three.
    let off_each_unit = lemonades(DiscountScope::Unit);
    assert_eq!(
        expense_item_line_total_before_discount(&off_each_unit),
        Ok(euros(999))
    );
    assert_eq!(expense_item_discount_amount(&off_each_unit), Ok(euros(501)));
    assert_eq!(expense_item_line_total(&off_each_unit), Ok(euros(498)));

    // Without a discount nothing is taken off.
    let full_price = ExpenseItem {
        discount: None,
        ..off_the_line.clone()
    };
    assert_eq!(expense_item_discount_amount(&full_price), Ok(euros(0)));
    assert_eq!(
        expense_item_line_total_before_discount(&full_price),
        expense_item_line_total(&full_price)
    );

    // A discount above the line refuses every total.
    let above = ExpenseItem {
        discount: Some(Discount {
            value: DiscountValue::Fixed {
                amount: euros(1_000),
            },
            scope: DiscountScope::Line,
        }),
        ..off_the_line
    };
    let refused = Err(EranosError::from(
        eranos::error::ExpenseError::DiscountAbovePrice,
    ));

    assert_eq!(expense_item_line_total_before_discount(&above), refused);
    assert_eq!(expense_item_discount_amount(&above), refused);
    assert_eq!(expense_item_line_total(&above), refused);
}

/// The members the apps list for an expense or a split would differ from
/// the ones it involves, or come in another order than the library's.
#[test]
fn an_expense_and_a_split_list_their_members() {
    let everyone = [member(1), member(2), member(3)];
    assert_eq!(expense_members(&dinner()), Ok(everyone.to_vec()));

    let itemised = Expense {
        split: ExpenseSplit::Itemised {
            items: vec![
                ExpenseItem {
                    name: "Soup".into(),
                    unit_price: euros(2_500),
                    split: equal(&[member(3), member(2)]),
                    quantity: 10_000,
                    discount: None,
                },
                ExpenseItem {
                    name: "Bread".into(),
                    unit_price: euros(500),
                    split: equal(&[member(2)]),
                    quantity: 10_000,
                    discount: None,
                },
            ],
        },
        ..dinner()
    };
    assert_eq!(expense_members(&itemised), Ok(everyone.to_vec()));

    let listed = equal(&[member(3), member(2)]);
    assert_eq!(split_members(&listed), Ok(vec![member(3), member(2)]));

    let sharing = Ok(vec![member(2), member(3)]);
    assert_eq!(expense_split_participants(&dinner().split), sharing);
    assert_eq!(expense_split_participants(&itemised.split), sharing);

    let unreadable = equal(&[" nobody".into()]);
    let refused = [
        expense_members(&Expense {
            payers: unreadable.clone(),
            ..dinner()
        }),
        expense_members(&Expense {
            split: ExpenseSplit::Whole {
                split: unreadable.clone(),
            },
            ..dinner()
        }),
        split_members(&unreadable),
        expense_split_participants(&ExpenseSplit::Whole { split: unreadable }),
    ];

    for result in refused {
        assert_matches!(
            result,
            Err(EranosError::Id {
                failure: IdFailure::SurroundingWhitespace,
                ..
            })
        );
    }

    let bad_item = Expense {
        split: ExpenseSplit::Itemised {
            items: vec![ExpenseItem {
                name: "Soup".into(),
                unit_price: euros(3_000),
                split: equal(&[member(2)]),
                quantity: 0,
                discount: None,
            }],
        },
        ..dinner()
    };

    for result in [
        expense_members(&bad_item),
        expense_split_participants(&bad_item.split),
    ] {
        assert_matches!(
            result,
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidQuantity,
                ..
            })
        );
    }
}
