//! Percentages, parts, and quantities, which the bindings hold as integers.
//! One read or written another way than the library's, one too large for its
//! integer that wrapped, or a check that disagreed with the library would
//! divide a cost by other shares than the ones entered.

use std::assert_matches;

use super::*;

/// Percentages and parts would be read or written another way than the
/// library's, or one too large for the bindings' integers would wrap.
#[test]
fn percentages_and_parts_parse_and_format_as_the_library_does() {
    assert_eq!(percentage_parse("12.5 %"), Ok(1_250));
    assert_eq!(percentage_format(1_250), "12.5%");

    // Above 21 474 836.47 %, the basis points do not fit an i32.
    for refused in [percentage_parse("half"), percentage_parse("30000000")] {
        assert_matches!(
            refused,
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidPercentage,
                ..
            })
        );
    }

    assert_eq!(parts_parse("0.5"), Ok(50));
    assert_eq!(parts_format(50), "0.5");

    for refused in [parts_parse("half"), parts_parse("30000000")] {
        assert_matches!(
            refused,
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidParts,
                ..
            })
        );
    }
}

/// A binding would show a percentage or parts otherwise than the library
/// writes them, or, holding a number the library refuses, would fail to show
/// it, or fall back to a text of its own.
#[test]
fn percentages_and_parts_format_any_number_as_the_library_writes_them() {
    // Every number the library holds, as its text form writes it, up to the
    // largest an i32 holds.
    for number in [
        0,
        1,
        5,
        10,
        50,
        100,
        105,
        150,
        1_250,
        3_333,
        10_000,
        i32::MAX,
    ] {
        let unsigned = u32::try_from(number).unwrap();
        assert_eq!(
            percentage_format(number),
            library::Percentage::from_basis_points(unsigned)
                .unwrap()
                .to_string()
        );

        if 0 < number {
            assert_eq!(
                parts_format(number),
                library::Parts::from_hundredths(unsigned)
                    .unwrap()
                    .to_string()
            );
        }
    }

    // Zero parts and negative numbers, which the library refuses, written
    // the same way.
    assert_eq!(parts_format(0), "0");
    assert_eq!(percentage_format(-1), "-0.01%");
    assert_eq!(percentage_format(-1_250), "-12.5%");
    assert_eq!(percentage_format(i32::MIN), "-21474836.48%");

    assert_eq!(parts_format(-50), "-0.5");
    assert_eq!(parts_format(i32::MIN), "-21474836.48");
}

/// A binding that checks a percentage or parts before it builds a split
/// would let through a number the library refuses, or refuse one it holds.
#[test]
fn percentages_and_parts_check_as_the_library_does() {
    for accepted in [0, 1, 1_250, i32::MAX] {
        assert_eq!(percentage_check(accepted), Ok(()));
    }

    for refused in [-1, i32::MIN] {
        assert_matches!(
            percentage_check(refused),
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidPercentage,
                ..
            }),
            "{refused}"
        );
    }

    for accepted in [1, 50, i32::MAX] {
        assert_eq!(parts_check(accepted), Ok(()));
    }

    for refused in [0, -1, i32::MIN] {
        assert_matches!(
            parts_check(refused),
            Err(EranosError::Money {
                failure: MoneyFailure::InvalidParts,
                ..
            }),
            "{refused}"
        );
    }
}

/// A quantity would be read, built, or converted from a double another way
/// than the library's, or one too large for the bindings' 64-bit integers,
/// or a negative number of whole units, would come back as a number an item
/// then carries.
#[test]
fn quantities_parse_and_convert_as_the_library_does() {
    let invalid = money_failure(MoneyFailure::InvalidQuantity, MoneyError::InvalidQuantity);
    assert_eq!(quantity_parse("0.452"), Ok(4_520));
    assert_eq!(quantity_parse("922337203685477.5807"), Ok(i64::MAX));
    assert_eq!(quantity_parse("922337203685477.5808"), Err(invalid.clone()));

    assert_eq!(quantity_from_whole(3), Ok(30_000));

    for units in [-1, 922_337_203_685_478] {
        assert_eq!(quantity_from_whole(units), Err(invalid.clone()), "{units}");
    }

    assert_eq!(quantity_from_f64(0.45205), Ok(4_521));
    assert_eq!(quantity_from_f64(1e21), Err(invalid));
}

/// A binding would show a quantity otherwise than the library writes it,
/// or, holding a number the library refuses, would fail to show it or fall
/// back to a text of its own; and a check before an item is built would let
/// through a number the library refuses, or refuse one it holds.
#[test]
fn quantities_format_any_number_and_check_as_the_library_does() {
    for number in [1, 10, 4_520, 10_000, 15_000, 20_500, i64::MAX] {
        let unsigned = u64::try_from(number).unwrap();
        assert_eq!(
            quantity_format(number),
            library::Quantity::from_ten_thousandths(unsigned)
                .unwrap()
                .to_string()
        );
        assert_eq!(quantity_check(number), Ok(()));
    }

    // Zero and negative numbers, which the library refuses, written the
    // same way.
    assert_eq!(quantity_format(0), "0");
    assert_eq!(quantity_format(-4_520), "-0.452");
    assert_eq!(quantity_format(i64::MIN), "-922337203685477.5808");

    let invalid = money_failure(MoneyFailure::InvalidQuantity, MoneyError::InvalidQuantity);

    for refused in [0, -1, i64::MIN] {
        assert_eq!(quantity_check(refused), Err(invalid.clone()), "{refused}");
    }
}
