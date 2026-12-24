//! The value helpers are the only way the apps parse and write values, so
//! every text a binding shows is the library's. A helper that formatted a
//! value its own way, let through text the library refuses, or wrapped a
//! number too large for the bindings' integers would show the apps other
//! values than the library holds.

mod dates;
mod derived;
mod money;
mod ratios;
mod text;

use eranos::CurrencyCode;

use super::*;
use crate::MoneyFailure;

fn euros(minor_units: i64) -> Money {
    Money::from_library(library::Money::from_minor_units(
        minor_units,
        CurrencyCode::EUR,
    ))
}

fn lei(minor_units: i64) -> Money {
    Money::from_library(library::Money::from_minor_units(
        minor_units,
        CurrencyCode::RON,
    ))
}

/// The money failure `failure`, with the library's message for `error`.
fn money_failure(failure: MoneyFailure, error: MoneyError) -> EranosError {
    EranosError::Money {
        failure,
        detail: error.to_string(),
    }
}
