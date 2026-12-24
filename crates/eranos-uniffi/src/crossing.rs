//! The core's types that cross as one of `uniffi`'s own: the metadata names
//! the built-in type, so the generated code reads and writes that type and
//! knows nothing of the core's.

use eranos_bindings::{Currency, Text};
use uniffi::{FfiConverter, MetadataBuffer};

use crate::UniFfiTag;

/// How a [`Currency`] crosses in the generated code: its ISO 4217 numeric
/// code.
type NumericCode = i32;

// A currency crosses as its numeric code, so an amount carries no text: a
// layer finds the currency of a code in the table that `currencies` answers
// with. A number that names no currency is refused as the library refuses an
// unknown code by a call that can fail; no layer holds one.
#[expect(
    unsafe_code,
    reason = "`uniffi` marks its conversion traits unsafe to implement, and offers no built-in type for another's metadata without them"
)]
// SAFETY: the converter names `i32`'s own type and metadata, and every value
// crosses as the `i32` of its number, so what crosses is what the generated
// code expects of an `i32`.
unsafe impl FfiConverter<UniFfiTag> for Currency {
    type FfiType = <NumericCode as FfiConverter<UniFfiTag>>::FfiType;

    const TYPE_ID_META: MetadataBuffer = <NumericCode as FfiConverter<UniFfiTag>>::TYPE_ID_META;

    fn lower(currency: Self) -> Self::FfiType {
        <NumericCode as FfiConverter<UniFfiTag>>::lower(currency.numeric_code())
    }

    fn try_lift(number: Self::FfiType) -> uniffi::Result<Self> {
        // An `i32` crosses as itself, so its own converter has nothing to do.
        Ok(Self::from_numeric_code(number)?)
    }

    fn write(currency: Self, buffer: &mut Vec<u8>) {
        <NumericCode as FfiConverter<UniFfiTag>>::write(currency.numeric_code(), buffer);
    }

    fn try_read(buffer: &mut &[u8]) -> uniffi::Result<Self> {
        let number = <NumericCode as FfiConverter<UniFfiTag>>::try_read(buffer)?;

        Ok(Self::from_numeric_code(number)?)
    }
}

uniffi::derive_ffi_traits!(local Currency);

// A record's text crosses as a `String` does, but from where the record holds
// it: `String`'s own converter takes one by value, which a text held in place
// would have to allocate first.
#[expect(
    unsafe_code,
    reason = "`uniffi` marks its conversion traits unsafe to implement, and offers no built-in type for another's metadata without them"
)]
// SAFETY: a text alone crosses through `String`'s own converter, and one
// inside a record in the form that converter writes, the length in bytes as
// an `i32` and then the UTF-8, which a test holds the two to.
unsafe impl FfiConverter<UniFfiTag> for Text {
    type FfiType = <String as FfiConverter<UniFfiTag>>::FfiType;

    const TYPE_ID_META: MetadataBuffer = <String as FfiConverter<UniFfiTag>>::TYPE_ID_META;

    fn lower(text: Self) -> Self::FfiType {
        <String as FfiConverter<UniFfiTag>>::lower(text.into())
    }

    fn try_lift(text: Self::FfiType) -> uniffi::Result<Self> {
        <String as FfiConverter<UniFfiTag>>::try_lift(text).map(Self::from)
    }

    fn write(text: Self, buffer: &mut Vec<u8>) {
        let bytes = text.as_bytes();
        // No text of the library is longer than an `i32` counts; one that was
        // would be refused by the reader, whose buffer would end early.
        let length = i32::try_from(bytes.len()).unwrap_or(i32::MAX);

        <i32 as FfiConverter<UniFfiTag>>::write(length, buffer);
        buffer.extend_from_slice(bytes);
    }

    fn try_read(buffer: &mut &[u8]) -> uniffi::Result<Self> {
        let length = <i32 as FfiConverter<UniFfiTag>>::try_read(buffer)?;
        let length = usize::try_from(length)?;

        uniffi::check_remaining(buffer, length)?;
        let (bytes, rest) = buffer.split_at(length);
        *buffer = rest;

        Ok(Self::from(str::from_utf8(bytes)?))
    }
}

uniffi::derive_ffi_traits!(local Text);

// Named by its path, since eranos-kmp and eranos-web include this file by its
// own, from which a module's file would otherwise be looked for beside it.
#[cfg(test)]
#[path = "crossing/tests.rs"]
mod tests;
