//! Normalisation shared by every text field: surrounding whitespace never
//! counts, an optional field left blank is absent, and text of invisible
//! characters alone is blank.

use icu_properties::props::{
    DefaultIgnorableCodePoint, GeneralCategory, GeneralCategoryGroup, NoncharacterCodePoint,
};
use icu_properties::{CodePointMapData, CodePointSetData};

/// The general categories of invisible characters: controls, format
/// characters such as U+200B, and separators.
const INVISIBLE: GeneralCategoryGroup = GeneralCategoryGroup::Control
    .union(GeneralCategoryGroup::Format)
    .union(GeneralCategoryGroup::Separator);

/// The Unicode general category of `character`, from the tables compiled into
/// `icu_properties`.
#[must_use]
pub fn general_category(character: char) -> GeneralCategory {
    CodePointMapData::<GeneralCategory>::new().get(character)
}

/// Whether nobody sees `character`: one of the [`INVISIBLE`] categories, one
/// that Unicode says to show as nothing, such as the Hangul filler U+3164,
/// which is a letter, or a code point that is never a character.
///
/// A character of private use, such as Apple's logo, and one that these
/// tables do not know, such as an emoji of a later Unicode version, count as
/// visible: the device that typed it shows it.
fn is_invisible(character: char) -> bool {
    // Most text starts with a character that needs no table.
    !character.is_ascii_graphic()
        && (INVISIBLE.contains(general_category(character))
            || CodePointSetData::new::<DefaultIgnorableCodePoint>().contains(character)
            || CodePointSetData::new::<NoncharacterCodePoint>().contains(character))
}

/// Trims `text`, and fails with `error` when nothing is left.
///
/// # Errors
///
/// `error` when `text` is blank.
pub fn required<Failure>(text: impl Into<String>, error: Failure) -> Result<String, Failure> {
    optional(text).ok_or(error)
}

/// Trims `text`; blank text, which holds nothing but invisible characters, is
/// `None`.
#[must_use]
pub fn optional(text: impl Into<String>) -> Option<String> {
    let text = text.into();
    let trimmed = text.trim();

    // The first visible character ends the search, and almost every text
    // starts with one.
    if trimmed.chars().all(is_invisible) {
        None
    } else if trimmed.len() == text.len() {
        Some(text)
    } else {
        Some(trimmed.to_owned())
    }
}

#[cfg(test)]
mod tests;
