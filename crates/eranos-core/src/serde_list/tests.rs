//! Tests for the lists an entry keeps. A list read short would drop a member
//! from a split, and one that kept the room it grew into would take up to
//! twice the memory of its members in every loaded entry.

use super::*;

/// A list as an entry holds it.
#[derive(Debug, Deserialize, PartialEq, Eq)]
struct Holder(#[serde(deserialize_with = "deserialise")] Vec<u16>);

/// The list written in `json`, or the reader's message.
fn read(json: &str) -> Result<Vec<u16>, String> {
    serde_json::from_str(json)
        .map(|Holder(list)| list)
        .map_err(|error| error.to_string())
}

/// Elements would be lost, or a loaded group would hold empty room: lists
/// shorter and longer than the room a list starts with, and as long.
#[test]
fn a_list_of_any_length_is_read_whole_at_its_size() {
    for length in (0..20).chain([1_000]) {
        let written: Vec<u16> = (0..length).collect();
        let list = read(&serde_json::to_string(&written).unwrap()).unwrap();

        assert_eq!(list, written);
        assert_eq!(list.capacity(), list.len());
    }
}

/// A damaged list would load without the element that is damaged, or its
/// failure would not say what was expected.
#[test]
fn a_damaged_list_is_refused() {
    for json in ["[-1]", "[1, -1]", "[1, 2, -1]", "[1, 2, 3"] {
        assert!(read(json).is_err(), "{json}");
    }

    assert!(read("7").unwrap_err().contains("expected a list"));
}
