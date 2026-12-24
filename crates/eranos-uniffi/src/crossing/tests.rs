//! The core's types cross in the form of the built-in type whose metadata
//! they name, for each `uniffi` release the glue crates build on. One
//! written another way would shift every field after it in the generated
//! code's reading of a record, or fill it with another value.

use std::assert_matches;

use eranos_bindings::{Currency, EranosError, MoneyFailure, Text, currency_parse};
use uniffi::{Lift, Lower};

use crate::UniFfiTag;

/// The bytes `value` writes into a buffer.
fn written<Value: Lower<UniFfiTag>>(value: Value) -> Vec<u8> {
    let mut buffer = Vec::new();
    Value::write(value, &mut buffer);

    buffer
}

/// The value read from the whole of `buffer`.
fn read<Value: Lift<UniFfiTag>>(mut buffer: &[u8]) -> uniffi::Result<Value> {
    let value = Value::try_read(&mut buffer)?;
    assert!(buffer.is_empty(), "{buffer:?} is left");

    Ok(value)
}

/// A text held in place, or in an allocation, would cross in another form
/// than a string of the generated code, or come back changed.
#[test]
fn a_text_crosses_as_a_string_does() {
    for length in [0, 1, 36, 38, 39, 1_000] {
        for string in ["a".repeat(length), "é".repeat(length)] {
            let text = Text::from(string.as_str());
            let buffer = written(text.clone());

            assert_eq!(buffer, written(string));
            assert_eq!(read::<Text>(&buffer).unwrap(), text);

            let alone = <Text as Lower<UniFfiTag>>::lower(text.clone());
            assert_eq!(<Text as Lift<UniFfiTag>>::try_lift(alone).unwrap(), text);
        }
    }
}

/// A buffer that ends early, or that holds no text, would be read past its
/// end, or make a text that is not UTF-8.
#[test]
fn a_buffer_without_a_text_is_refused() {
    let mut cut = written(Text::from("Ana"));
    cut.pop();
    let mut broken = written(Text::from("Ana"));

    if let Some(last) = broken.last_mut() {
        *last = 0xFF;
    }

    let negative = written(-1_i32);

    for buffer in [Vec::new(), cut, broken, negative] {
        assert!(read::<Text>(&buffer).is_err(), "{buffer:?}");
    }
}

/// A currency would cross as another number than the one a layer finds it
/// by, and a number that names none would be read as some currency, or
/// refused as a defect of the bindings where a call can report it.
#[test]
fn a_currency_crosses_as_its_numeric_code() {
    let euro = currency_parse("EUR").unwrap();
    assert_eq!(written(euro), written(978_i32));
    assert_eq!(read::<Currency>(&written(978_i32)).unwrap(), euro);
    assert_eq!(<Currency as Lower<UniFfiTag>>::lower(euro), 978);
    assert_eq!(<Currency as Lift<UniFfiTag>>::try_lift(978).unwrap(), euro);

    // A number no currency has, alone and in a record.
    for refused in [
        <Currency as Lift<UniFfiTag>>::try_lift(999),
        read::<Currency>(&written(999_i32)),
    ] {
        assert_matches!(
            refused.unwrap_err().downcast_ref(),
            Some(EranosError::Money {
                failure: MoneyFailure::UnknownCurrency,
                ..
            })
        );
    }

    // A record cut before its currency ends.
    assert!(read::<Currency>(&[0, 0, 3]).is_err());
}
