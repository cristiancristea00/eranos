//! The text of a record, which costs no allocation while it is short.

use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::io::Write as _;
use std::ops::Deref;

/// The most bytes of text a [`Text`] holds in place: a generated identifier
/// has 36, and with 38 a `Text` fills its 40 bytes, a multiple of the
/// alignment that a longer text's allocation gives it.
const IN_PLACE: usize = 38;

/// The text of a record: held in place up to 38 bytes of UTF-8, as a
/// generated identifier and most names are, and in an allocation of its own
/// beyond.
///
/// A list of expenses holds an identifier for every member of every entry,
/// so with a `String` for each, a read would spend most of its time on
/// allocations that it frees as soon as the record has crossed.
#[derive(Clone)]
pub struct Text(Stored);

/// Where a [`Text`] holds its bytes.
#[derive(Clone)]
enum Stored {
    /// In an allocation, for text longer than [`IN_PLACE`] bytes.
    Allocated(Box<str>),
    /// Beside each other: the first `length` of `bytes` are the text's.
    InPlace {
        /// How many of `bytes` are the text's.
        length: u8,
        /// The text's bytes, then zeros.
        bytes: [u8; IN_PLACE],
    },
}

impl Text {
    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match &self.0 {
            Stored::Allocated(text) => text,
            // The bytes are those of a `str`, so the fallback never applies.
            Stored::InPlace { .. } => str::from_utf8(self.as_bytes()).unwrap_or_default(),
        }
    }

    /// The text's bytes of UTF-8, which are read without the check that
    /// [`as_str`](Self::as_str) makes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        match &self.0 {
            Stored::Allocated(text) => text.as_bytes(),
            // `length` is at most the array's, so the fallback never applies.
            Stored::InPlace { length, bytes } => {
                bytes.get(..usize::from(*length)).unwrap_or_default()
            }
        }
    }

    /// The text that `value` displays, written straight into its place if it
    /// is short enough.
    pub(crate) fn displayed(value: impl fmt::Display) -> Self {
        let mut bytes = [0; IN_PLACE];
        let mut unwritten = bytes.as_mut_slice();

        if write!(unwritten, "{value}").is_err() {
            return Self(Stored::Allocated(value.to_string().into()));
        }

        let length = IN_PLACE.saturating_sub(unwritten.len());
        // The text fits in the array, so its length fits in a `u8`.
        let length = u8::try_from(length).unwrap_or_default();

        Self(Stored::InPlace { length, bytes })
    }

    /// `text`, held in place, if it is short enough.
    fn in_place(text: &str) -> Option<Self> {
        let mut bytes = [0; IN_PLACE];
        bytes
            .get_mut(..text.len())?
            .copy_from_slice(text.as_bytes());
        // The text fits in the array, so its length fits in a `u8`.
        let length = u8::try_from(text.len()).unwrap_or_default();

        Some(Self(Stored::InPlace { length, bytes }))
    }
}

impl From<&str> for Text {
    fn from(text: &str) -> Self {
        Self::in_place(text).unwrap_or_else(|| Self(Stored::Allocated(text.into())))
    }
}

impl From<String> for Text {
    fn from(text: String) -> Self {
        Self::in_place(&text).unwrap_or_else(|| Self(Stored::Allocated(text.into())))
    }
}

impl From<Text> for String {
    fn from(text: Text) -> Self {
        match text.0 {
            Stored::Allocated(text) => text.into(),
            Stored::InPlace { .. } => text.as_str().to_owned(),
        }
    }
}

impl Deref for Text {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for Text {
    fn borrow(&self) -> &str {
        self
    }
}

impl PartialEq for Text {
    fn eq(&self, other: &Self) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl Eq for Text {}

impl Ord for Text {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}

impl PartialOrd for Text {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq<str> for Text {
    fn eq(&self, other: &str) -> bool {
        self.as_bytes() == other.as_bytes()
    }
}

impl PartialEq<&str> for Text {
    fn eq(&self, other: &&str) -> bool {
        self == *other
    }
}

// As `str` hashes, which `Borrow<str>` requires.
impl Hash for Text {
    fn hash<State: Hasher>(&self, state: &mut State) {
        self.as_str().hash(state);
    }
}

impl fmt::Debug for Text {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self.as_str(), formatter)
    }
}

impl fmt::Display for Text {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self)
    }
}

#[cfg(test)]
mod tests;
