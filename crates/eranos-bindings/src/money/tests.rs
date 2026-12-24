//! Amounts, costs, and rates cross the bindings as numeric codes, codes,
//! integers, and decimals. One converted back and forth would change its
//! currency, its minor units, or its rate, and an unknown currency or a bad
//! rate would reach the library.

use std::assert_matches;

use super::*;
use crate::MoneyFailure;

fn euros(minor_units: i64) -> Money {
    Money {
        minor_units,
        currency: Currency::from(library::CurrencyCode::EUR),
    }
}

fn is_unknown_currency<Value>(result: &Result<Value, EranosError>) -> bool {
    matches!(
        result,
        Err(EranosError::Money {
            failure: MoneyFailure::UnknownCurrency,
            ..
        })
    )
}

/// An amount would come back in another currency or with other minor
/// units.
#[test]
fn amounts_convert_both_ways() {
    for &currency in library::CurrencyCode::all() {
        let amount = library::Money::from_minor_units(-1_234, currency);
        assert_eq!(Money::from_library(amount).to_library(), amount);
    }
}

/// An amount would come back in another currency than the one it crossed
/// in, or a layer would show another code, name, or number of decimal
/// places for it than the library holds.
#[test]
fn every_currency_is_the_one_of_its_numeric_code() {
    let listed = Currency::all().map(CurrencyDetails::from);

    for (details, &currency) in listed.zip(library::CurrencyCode::all()) {
        assert_eq!(
            Currency::from_numeric_code(details.numeric_code),
            Ok(Currency::from(currency))
        );
        assert_eq!(details.code, currency.code());
        assert_eq!(details.name, currency.name());
        assert_eq!(details.numeric_code, i32::from(currency.numeric_code()));
        assert_eq!(details.decimal_places, currency.decimal_places());
    }
}

/// The table is built when the crate is compiled, so no run of the library
/// builds it; one built otherwise would file a currency under another number.
#[test]
fn the_table_of_numeric_codes_holds_each_currency_once() {
    let table = by_numeric_code();

    assert_eq!(table, BY_NUMERIC_CODE);
    assert_eq!(
        table.iter().flatten().count(),
        library::CurrencyCode::all().len()
    );
}

/// A number that names no currency would index past the table, or cross as
/// some currency of the list.
#[test]
fn a_number_that_names_no_currency_is_refused() {
    for number in [i32::MIN, -1, 0, 999, 1_000, i32::MAX] {
        assert!(
            is_unknown_currency(&Currency::from_numeric_code(number)),
            "{number}"
        );
    }
}

/// A cost would come back without its rate, a foreign cost would reach the
/// library as a local one, or a bad rate or currency would get through.
#[test]
fn costs_convert_both_ways_and_refuse_bad_parts() {
    let converted = Cost::Converted {
        amount: Money {
            minor_units: 5_000,
            currency: Currency::from(library::CurrencyCode::RON),
        },
        rate: "0.2".into(),
    };
    assert_eq!(converted.to_library().map(Cost::from_cost), Ok(converted));

    let local = Cost::Local { amount: euros(900) };
    assert_eq!(local.to_library().map(Cost::from_cost), Ok(local));

    let bad_rate = Cost::Converted {
        amount: euros(100),
        rate: "-1".into(),
    };
    assert_matches!(
        bad_rate.to_library(),
        Err(EranosError::Money {
            failure: MoneyFailure::InvalidExchangeRate,
            ..
        })
    );
}

/// A currency change's rate would reach the library for another currency
/// or at another rate.
#[test]
fn rates_convert() {
    let rate = CurrencyRate {
        currency: "EUR".into(),
        rate: "4.97".into(),
    }
    .to_library()
    .unwrap();
    assert_eq!(rate.currency().code(), "EUR");
    assert_eq!(rate.rate().to_string(), "4.97");

    let unknown_currency = CurrencyRate {
        currency: "XYZ".into(),
        rate: "1".into(),
    };
    assert!(is_unknown_currency(&unknown_currency.to_library()));

    let bad_rate = CurrencyRate {
        currency: "EUR".into(),
        rate: "zero".into(),
    };
    assert_matches!(
        bad_rate.to_library(),
        Err(EranosError::Money {
            failure: MoneyFailure::InvalidExchangeRate,
            ..
        })
    );
}
