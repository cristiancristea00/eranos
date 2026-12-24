//! Deserialisation of the types whose serialised form is their text form.

use std::fmt;
use std::marker::PhantomData;
use std::str::FromStr;

use serde::Deserializer;
use serde::de::{Error, Visitor};

/// Deserialises a string and parses it with `Value`'s [`FromStr`], so the
/// value passes the same validation as when it is parsed directly.
///
/// # Errors
///
/// The deserialiser's error, naming `expected`, when the input is not a
/// string, and its custom error with `Value`'s message when `Value` refuses
/// the text.
pub fn deserialise<'de, Deserialiser, Value>(
    deserialiser: Deserialiser,
    expected: &'static str,
) -> Result<Value, Deserialiser::Error>
where
    Deserialiser: Deserializer<'de>,
    Value: FromStr,
    Value::Err: fmt::Display,
{
    deserialiser.deserialize_str(TextVisitor {
        expected,
        target: PhantomData,
    })
}

struct TextVisitor<Value> {
    expected: &'static str,
    target: PhantomData<Value>,
}

impl<Value> Visitor<'_> for TextVisitor<Value>
where
    Value: FromStr,
    Value::Err: fmt::Display,
{
    type Value = Value;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.expected)
    }

    fn visit_str<Failure: Error>(self, text: &str) -> Result<Value, Failure> {
        text.parse().map_err(Failure::custom)
    }
}
