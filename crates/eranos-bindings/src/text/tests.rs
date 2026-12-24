//! The text of a record reads back as it was given, wherever it is held.
//! One cut short, or that compared or hashed by where it is held, would
//! change a name, or part two texts that are the same.

use std::collections::HashSet;
use std::hash::{BuildHasher, RandomState};

use super::*;

/// Texts of every length around the one held in place, with characters of
/// one byte and of several.
fn texts() -> impl Iterator<Item = String> {
    (0..=IN_PLACE + 3).flat_map(|length| {
        [
            "a".repeat(length),
            format!("{}é", "a".repeat(length)),
            "é".repeat(length / 2),
        ]
    })
}

/// A text at the edge of what is held in place would lose its end, or
/// read back empty.
#[test]
fn a_text_reads_back_as_it_was_given() {
    for text in texts() {
        // A value that writes itself in two parts, as a decimal does.
        let (start, end) = text.split_at(text.floor_char_boundary(text.len() / 2));

        for held in [
            Text::from(text.as_str()),
            Text::from(text.clone()),
            Text::displayed(format_args!("{start}{end}")),
        ] {
            assert_eq!(held.as_str(), text);
            assert_eq!(held.as_bytes(), text.as_bytes());
            assert_eq!(held.to_string(), text);
            assert_eq!(format!("{held:?}"), format!("{text:?}"));
            assert_eq!(String::from(held), text);
        }
    }
}

/// A record would allocate for the identifiers it holds, which is what the
/// type is for, or grow beyond the size its fields are laid out for.
#[test]
fn an_identifier_is_held_in_place() {
    let identifier = Text::from(crate::identifier_generate());
    assert!(matches!(identifier.0, Stored::InPlace { .. }));
    assert!(matches!(
        Text::displayed(&identifier).0,
        Stored::InPlace { .. }
    ));
    assert!(matches!(
        Text::from("a".repeat(IN_PLACE + 1)).0,
        Stored::Allocated(_)
    ));
    assert_eq!(size_of::<Text>(), 40);
}

/// Two texts that are the same would compare, order, or hash apart, so a
/// lookup by an identifier would miss it.
#[test]
fn texts_compare_order_and_hash_as_strings_do() {
    let state = RandomState::new();
    let held: HashSet<Text> = texts().map(Text::from).collect();

    for left in texts() {
        assert!(held.contains(left.as_str()), "{left}");

        for right in texts() {
            let (first, second) = (Text::from(left.as_str()), Text::from(right.as_str()));
            assert_eq!(first == second, left == right);
            assert_eq!(first == right.as_str(), left == right);
            assert_eq!(first.cmp(&second), left.cmp(&right));
        }

        assert_eq!(
            state.hash_one(Text::from(left.as_str())),
            state.hash_one(left.as_str())
        );
    }
}
