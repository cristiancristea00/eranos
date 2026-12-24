//! Amounts, exchange rates, balances, and currencies. One read, rounded, or
//! written another way than the library's, or taken from a double or a sum
//! that is out of range, would show the apps other money than the group
//! holds.

use std::assert_matches;

use eranos::ledger;
use eranos_ledger::FromBalance;

use super::*;

fn euro() -> Currency {
    CurrencyCode::EUR.into()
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

/// Amounts would be read or written another way than the library's, or a
/// sum across currencies or past the range would come back as an amount.
#[test]
fn amounts_parse_format_and_add_as_the_library_does() {
    assert_eq!(money_parse("12.5", euro()), Ok(euros(1_250)));
    assert_matches!(
        money_parse("twelve", euro()),
        Err(EranosError::Money {
            failure: MoneyFailure::InvalidAmount,
            ..
        })
    );
    assert_matches!(
        money_parse("1.234", euro()),
        Err(EranosError::Money {
            failure: MoneyFailure::TooManyDecimals { .. },
            ..
        })
    );

    assert_eq!(money_format(&euros(1_250)), "12.50 EUR");

    assert_eq!(money_add(&euros(1_250), &euros(50)), Ok(euros(1_300)));
    assert_eq!(money_subtract(&euros(1_250), &euros(50)), Ok(euros(1_200)));

    for helper in [money_add, money_subtract] {
        assert_matches!(
            helper(&euros(1), &lei(1)),
            Err(EranosError::Money {
                failure: MoneyFailure::CurrencyMismatch { .. },
                ..
            })
        );
    }

    assert_matches!(
        money_add(&euros(i64::MAX), &euros(1)),
        Err(EranosError::Money {
            failure: MoneyFailure::Overflow,
            ..
        })
    );
    assert_matches!(
        money_subtract(&euros(i64::MIN), &euros(1)),
        Err(EranosError::Money {
            failure: MoneyFailure::Overflow,
            ..
        })
    );
}

/// A rate would be written another way than the library's, or a conversion
/// would round another way, or come back from a bad rate, an unknown
/// currency, or past the range.
#[test]
fn rates_parse_and_convert_as_the_library_does() {
    assert_eq!(exchange_rate_parse("4.970").as_deref(), Ok("4.97"));
    assert_matches!(
        exchange_rate_parse("0"),
        Err(EranosError::Money {
            failure: MoneyFailure::InvalidExchangeRate,
            ..
        })
    );

    // 0.05 lei at 0.2 is one euro cent: 0.01 exactly.
    assert_eq!(exchange_rate_convert("0.2", &lei(5), euro()), Ok(euros(1)));

    // 0.02 lei at 0.25 is half a euro cent, which rounds away from zero.
    assert_eq!(exchange_rate_convert("0.25", &lei(2), euro()), Ok(euros(1)));

    assert_matches!(
        exchange_rate_convert("rate", &lei(1), euro()),
        Err(EranosError::Money {
            failure: MoneyFailure::InvalidExchangeRate,
            ..
        })
    );
    assert_matches!(
        exchange_rate_convert("2", &lei(i64::MAX), euro()),
        Err(EranosError::Money {
            failure: MoneyFailure::Overflow,
            ..
        })
    );
}

/// An app that holds amounts as doubles would get other cents in a binding
/// than the library rounds to, or an amount back that is past the range.
#[test]
fn amounts_convert_from_doubles_as_the_library_converts_them() {
    assert_eq!(money_from_f64(1.005, euro()), Ok(euros(101)));
    assert_eq!(
        money_from_f64(1e21, euro()),
        Err(money_failure(MoneyFailure::Overflow, MoneyError::Overflow))
    );
}

/// A rate, a percentage, or parts held as a double would become other digits
/// in a binding than in the library, or a number too large for the bindings'
/// integers would wrap.
#[test]
fn rates_and_ratios_convert_from_doubles_as_the_library_converts_them() {
    assert_eq!(
        exchange_rate_from_f64(0.1 + 0.2).as_deref(),
        Ok("0.30000000000000004")
    );
    assert_eq!(
        exchange_rate_from_f64(0.0),
        Err(money_failure(
            MoneyFailure::InvalidExchangeRate,
            MoneyError::InvalidExchangeRate
        ))
    );
    assert_eq!(percentage_from_f64(12.345), Ok(1_235));

    // Above 21 474 836.47 %, the basis points do not fit an i32.
    assert_eq!(
        percentage_from_f64(30_000_000.0),
        Err(money_failure(
            MoneyFailure::InvalidPercentage,
            MoneyError::InvalidPercentage
        ))
    );
    assert_eq!(parts_from_f64(1.005), Ok(101));
    assert_eq!(
        parts_from_f64(30_000_000.0),
        Err(money_failure(
            MoneyFailure::InvalidParts,
            MoneyError::InvalidParts
        ))
    );
}

/// A balance would be written another way than the library's, and the
/// currencies would reach the apps other than ISO 4217 lists them.
#[test]
fn balances_and_currencies_read_as_the_library_writes_them() {
    assert_eq!(
        balance_format(&Balance::GetsBack {
            amount: euros(1_200)
        }),
        "gets back 12.00 EUR"
    );
    assert_eq!(
        balance_format(&Balance::Owes { amount: euros(300) }),
        "owes 3.00 EUR"
    );
    assert_eq!(balance_format(&Balance::Settled), "settled");

    assert_eq!(currency_parse("eur"), Ok(Currency::from(CurrencyCode::EUR)));
    assert!(is_unknown_currency(&currency_parse("XYZ")));

    let all = currencies();
    assert_eq!(all.len(), CurrencyCode::all().len());
    assert!(all.is_sorted_by(|left, right| left.code < right.code));
}

/// The text the bindings write for an amount or a balance would drift from
/// the library's text form of it, for a currency, a number of decimal
/// places, a sign, or an amount at either end of the range.
#[test]
fn amounts_and_balances_format_as_the_library_writes_them() {
    let mut decimal_places = BTreeSet::new();

    for &currency in CurrencyCode::all() {
        decimal_places.insert(currency.decimal_places());

        for minor_units in [0, 1, -1, 5, -5, 1_234, -1_234, i64::MIN, i64::MAX] {
            let amount = library::Money::from_minor_units(minor_units, currency);
            let record = Money::from_library(amount);

            assert_eq!(money_format(&record), amount.to_string());

            for balance in [
                ledger::Balance::Owes(amount),
                ledger::Balance::Settled,
                ledger::Balance::GetsBack(amount),
            ] {
                assert_eq!(
                    balance_format(&Balance::from_balance(balance)),
                    balance.to_string()
                );
            }
        }
    }

    // The currencies cover every number of decimal places ISO 4217 gives.
    assert_eq!(decimal_places, BTreeSet::from([0, 2, 3, 4]));
}
