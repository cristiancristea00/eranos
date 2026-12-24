//! Every name and note goes through these helpers: the tests keep stray
//! whitespace out of stored text, keep blank optional fields absent rather
//! than empty, and keep blank required fields rejected with the error of the
//! field that was blank.

use super::*;

/// The error each test's required text fails with, standing in for the
/// `Empty*` variants of the error types.
#[derive(Debug, PartialEq, Eq)]
struct Blank;

/// Names typed with a stray space would be stored and shown with it.
#[test]
fn required_text_is_trimmed() {
    assert_eq!(required("  Ana  ", Blank), Ok(String::from("Ana")));

    // Tabs, newlines, and non-breaking spaces.
    assert_eq!(
        required("\t\u{a0}Ana Maria\n", Blank),
        Ok(String::from("Ana Maria"))
    );

    // Text without surrounding whitespace.
    assert_eq!(required("Ana", Blank), Ok(String::from("Ana")));
}

/// A blank name would be saved, or fail with another error than its own.
#[test]
fn blank_required_text_is_rejected_with_its_error() {
    // Empty text, and whitespace only.
    assert_eq!(required("", Blank), Err(Blank));
    assert_eq!(required(" \t\n\u{a0}", Blank), Err(Blank));
}

/// A name nobody can see would show as an empty row, as a blank one would.
#[test]
fn text_of_invisible_characters_is_blank() {
    // Zero-width spaces, a byte order mark, a direction mark, the Hangul
    // filler, which is a letter, a variation selector alone, a code point
    // reserved for an invisible character, and a noncharacter.
    for invisible in [
        "\u{200b}",
        "\u{feff}\u{200b}",
        " \u{200e} ",
        "\u{3164}",
        "\u{fe0f}",
        "\u{e0080}",
        "\u{ffff}",
    ] {
        assert_eq!(required(invisible, Blank), Err(Blank), "{invisible:?}");
        assert_eq!(optional(invisible), None, "{invisible:?}");
    }

    // Among visible characters they stay: a zero-width joiner shapes text.
    let family = "👨\u{200d}👩\u{200d}👧";
    assert_eq!(required(family, Blank), Ok(String::from(family)));
}

/// A category named with one emoji newer than the library's tables, or with
/// a glyph of the device's own, would be refused as a blank name.
#[test]
fn a_character_the_tables_do_not_know_is_visible() {
    let unassigned = '\u{50000}';
    let private = '\u{f8ff}';
    assert_eq!(general_category(unassigned), GeneralCategory::Unassigned);
    assert_eq!(general_category(private), GeneralCategory::PrivateUse);

    for visible in [unassigned, private] {
        assert_eq!(required(visible, Blank), Ok(String::from(visible)));
    }
}

/// A note typed with a stray space would be stored and shown with it.
#[test]
fn optional_text_is_trimmed() {
    assert_eq!(optional("  Dinner  "), Some(String::from("Dinner")));

    // Inner whitespace stays.
    assert_eq!(
        optional("\nDinner at Ana's\t"),
        Some(String::from("Dinner at Ana's"))
    );
}

/// A blank note would be stored as an empty string and shown as an empty
/// line.
#[test]
fn blank_optional_text_is_absent() {
    assert_eq!(optional(""), None);

    assert_eq!(optional(" \t\n\u{a0}"), None);
}

/// Text that needs no trimming would be copied, doubling the allocations of
/// every entry built from owned strings.
#[test]
fn trimmed_text_keeps_its_allocation() {
    let text = String::from("Dinner");
    let pointer = text.as_ptr();
    let kept = optional(text).unwrap();

    assert_eq!(kept.as_ptr(), pointer);

    let first_name = String::from("Ana");
    let first_name_pointer = first_name.as_ptr();
    let kept_first_name = required(first_name, Blank).unwrap();

    assert_eq!(kept_first_name.as_ptr(), first_name_pointer);
}
