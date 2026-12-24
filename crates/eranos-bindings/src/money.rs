//! Amounts, costs, exchange rates, and currencies, as the bindings carry
//! them.

use eranos::error::MoneyError;
use eranos::money as library;
use eranos_money::FromCost;

use crate::{EranosError, Text};

/// An amount: a whole number of minor units of a currency.
#[eranos_glue_macros::mirrored]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Money {
    /// The amount in minor units: cents for the euro, none for the yen.
    pub minor_units: i64,
    /// The currency.
    pub currency: Currency,
}

impl Money {
    /// The record of `money`.
    pub(crate) const fn from_library(money: library::Money) -> Self {
        Self {
            minor_units: money.minor_units(),
            currency: Currency(money.currency()),
        }
    }

    /// The library's amount.
    pub(crate) const fn to_library(self) -> library::Money {
        library::Money::from_minor_units(self.minor_units, self.currency.0)
    }
}

/// What an entry cost: an amount in the group currency, or one in another
/// currency with its exchange rate into the group currency.
#[eranos_glue_macros::mirrored]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Cost {
    /// An amount in the group currency.
    Local {
        /// The amount.
        amount: Money,
    },
    /// An amount in another currency than the group's, converted at `rate`.
    Converted {
        /// The amount, in its own currency.
        amount: Money,
        /// The rate into the group currency, as a decimal: "4.97".
        rate: Text,
    },
}

impl Cost {
    /// The library's cost.
    ///
    /// # Errors
    ///
    /// [`MoneyFailure::InvalidExchangeRate`](crate::MoneyFailure::InvalidExchangeRate)
    /// for a rate that is not a positive decimal.
    pub(crate) fn to_library(&self) -> Result<library::Cost, EranosError> {
        match self {
            Self::Local { amount } => Ok(library::Cost::from(amount.to_library())),
            Self::Converted { amount, rate } => Ok(amount.to_library().at(exchange_rate(rate)?)),
        }
    }
}

impl FromCost for Cost {
    fn local(amount: library::Money) -> Self {
        Self::Local {
            amount: Money::from_library(amount),
        }
    }

    fn converted(amount: library::Money, rate: library::ExchangeRate) -> Self {
        Self::Converted {
            amount: Money::from_library(amount),
            rate: Text::displayed(rate),
        }
    }
}

/// The rate of a currency into another: one of the rates a currency change
/// takes.
#[eranos_glue_macros::mirrored]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CurrencyRate {
    /// The ISO 4217 code of the currency the rate converts from.
    pub currency: Text,
    /// The rate, as a decimal: "4.97".
    pub rate: Text,
}

impl CurrencyRate {
    /// The library's rate.
    ///
    /// # Errors
    ///
    /// [`MoneyFailure::UnknownCurrency`](crate::MoneyFailure::UnknownCurrency)
    /// and
    /// [`MoneyFailure::InvalidExchangeRate`](crate::MoneyFailure::InvalidExchangeRate).
    fn to_library(&self) -> Result<library::CurrencyRate, EranosError> {
        Ok(library::CurrencyRate::new(
            currency(&self.currency)?,
            exchange_rate(&self.rate)?,
        ))
    }
}

/// A currency the library lists: a value that holds no text and is always
/// one of the list's, so an amount in it needs neither a check nor a lookup
/// to be formatted or handed to the library.
///
/// A binding carries it as its ISO 4217 numeric code, and reads what the
/// standard says of the code from [`currencies`](crate::currencies) once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Currency(library::CurrencyCode);

impl Currency {
    /// The currency with the ISO 4217 numeric code `number`: 978 for the
    /// euro.
    ///
    /// # Errors
    ///
    /// [`MoneyFailure::UnknownCurrency`](crate::MoneyFailure::UnknownCurrency)
    /// for a number that names no currency with minor units.
    pub fn from_numeric_code(number: i32) -> Result<Self, EranosError> {
        usize::try_from(number)
            .ok()
            .and_then(|number| *BY_NUMERIC_CODE.get(number)?)
            .map(Self)
            .ok_or_else(|| MoneyError::UnknownCurrency.into())
    }

    /// The library's currency.
    pub(crate) const fn to_library(self) -> library::CurrencyCode {
        self.0
    }

    /// Every currency the library lists, by code.
    pub fn all() -> impl Iterator<Item = Self> {
        library::CurrencyCode::all().iter().copied().map(Self)
    }

    /// The three-letter code: "EUR".
    #[must_use]
    pub const fn code(self) -> &'static str {
        self.0.code()
    }

    /// The English name: "Euro".
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.0.name()
    }

    /// The three-digit numeric code: 978 for the euro.
    #[must_use]
    pub fn numeric_code(self) -> i32 {
        i32::from(self.0.numeric_code())
    }

    /// How many decimal places its minor unit has: 2 for the euro.
    #[must_use]
    pub const fn decimal_places(self) -> u8 {
        self.0.decimal_places()
    }
}

impl From<library::CurrencyCode> for Currency {
    fn from(currency: library::CurrencyCode) -> Self {
        Self(currency)
    }
}

/// How many numbers a numeric code of three digits can be.
const NUMERIC_CODES: usize = 1_000;

/// The currency of every numeric code that has one, at the code's index, so
/// that an amount that crosses finds its currency with one read.
static BY_NUMERIC_CODE: [Option<library::CurrencyCode>; NUMERIC_CODES] = by_numeric_code();

/// The table of [`BY_NUMERIC_CODE`], built when the crate is compiled.
#[expect(
    clippy::as_conversions,
    clippy::indexing_slicing,
    reason = "a constant function can neither call `From` nor `get_mut`, and an index out of bounds fails the build"
)]
const fn by_numeric_code() -> [Option<library::CurrencyCode>; NUMERIC_CODES] {
    let currencies = library::CurrencyCode::all();
    let mut table = [None; NUMERIC_CODES];
    let mut index = 0;

    while index < currencies.len() {
        let currency = currencies[index];
        table[currency.numeric_code() as usize] = Some(currency);
        index += 1;
    }

    table
}

/// What ISO 4217 says of a currency.
#[eranos_glue_macros::mirrored]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CurrencyDetails {
    /// The three-letter code: "EUR".
    pub code: Text,
    /// The English name: "Euro".
    pub name: Text,
    /// The three-digit numeric code, as which the currency crosses in an
    /// amount: 978 for the euro.
    pub numeric_code: i32,
    /// How many decimal places its minor unit has: 2 for the euro.
    pub decimal_places: u8,
}

impl From<Currency> for CurrencyDetails {
    fn from(currency: Currency) -> Self {
        Self {
            code: currency.code().into(),
            name: currency.name().into(),
            numeric_code: currency.numeric_code(),
            decimal_places: currency.decimal_places(),
        }
    }
}

/// The currency with the ISO 4217 code `code`.
///
/// # Errors
///
/// [`MoneyFailure::UnknownCurrency`](crate::MoneyFailure::UnknownCurrency) for
/// a code that names no currency with minor units.
pub(crate) fn currency(code: &str) -> Result<library::CurrencyCode, EranosError> {
    Ok(library::CurrencyCode::from_code(code)?)
}

/// A currency change, in the library's values.
pub(crate) struct CurrencyChange {
    /// The new group currency.
    pub(crate) currency: library::CurrencyCode,
    /// The rate into it of every other currency in use.
    pub(crate) rates: Vec<library::CurrencyRate>,
}

impl CurrencyChange {
    /// The change to the currency `code` at `rates`.
    ///
    /// # Errors
    ///
    /// [`MoneyFailure::UnknownCurrency`](crate::MoneyFailure::UnknownCurrency)
    /// and
    /// [`MoneyFailure::InvalidExchangeRate`](crate::MoneyFailure::InvalidExchangeRate).
    pub(crate) fn new(code: &str, rates: &[CurrencyRate]) -> Result<Self, EranosError> {
        let rates = rates
            .iter()
            .map(CurrencyRate::to_library)
            .collect::<Result<Vec<_>, EranosError>>()?;

        Ok(Self {
            currency: currency(code)?,
            rates,
        })
    }
}

/// The exchange rate written `text`.
///
/// # Errors
///
/// [`MoneyFailure::InvalidExchangeRate`](crate::MoneyFailure::InvalidExchangeRate)
/// for text that is not a positive decimal with at most 18 decimal places.
pub(crate) fn exchange_rate(text: &str) -> Result<library::ExchangeRate, EranosError> {
    Ok(library::ExchangeRate::parse(text)?)
}

/// The percentage of `basis_points`.
///
/// # Errors
///
/// [`MoneyFailure::InvalidPercentage`](crate::MoneyFailure::InvalidPercentage)
/// for a negative number.
pub(crate) fn percentage(basis_points: i32) -> Result<library::Percentage, EranosError> {
    // A negative number becomes `u32::MAX`, which the library refuses as it
    // refuses every number above `Percentage::MAX`.
    Ok(library::Percentage::from_basis_points(
        u32::try_from(basis_points).unwrap_or(u32::MAX),
    )?)
}

/// The parts of `hundredths`.
///
/// # Errors
///
/// [`MoneyFailure::InvalidParts`](crate::MoneyFailure::InvalidParts) for a
/// number that is not positive.
pub(crate) fn parts(hundredths: i32) -> Result<library::Parts, EranosError> {
    // A negative number becomes `u32::MAX`, which the library refuses as it
    // refuses every number above `Parts::MAX`.
    Ok(library::Parts::from_hundredths(
        u32::try_from(hundredths).unwrap_or(u32::MAX),
    )?)
}

/// The quantity of `ten_thousandths`.
///
/// # Errors
///
/// [`MoneyFailure::InvalidQuantity`](crate::MoneyFailure::InvalidQuantity)
/// for a number that is not positive.
pub(crate) fn quantity(ten_thousandths: i64) -> Result<library::Quantity, EranosError> {
    let ten_thousandths =
        u64::try_from(ten_thousandths).map_err(|_| MoneyError::InvalidQuantity)?;

    Ok(library::Quantity::from_ten_thousandths(ten_thousandths)?)
}

/// The ten-thousandths of `quantity`, as the bindings' 64-bit signed
/// integers hold them.
pub(crate) fn ten_thousandths(quantity: library::Quantity) -> i64 {
    // A quantity holds at most `i64::MAX` ten-thousandths, so the fallback
    // never applies.
    i64::try_from(quantity.ten_thousandths()).unwrap_or(i64::MAX)
}

#[cfg(test)]
mod tests;
