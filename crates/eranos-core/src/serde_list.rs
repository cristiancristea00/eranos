//! Deserialisation of the lists an entry keeps.

use std::fmt;
use std::marker::PhantomData;

use serde::de::{SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// The room a list of more than one element starts with.
const FEW: usize = 8;

/// Deserialises a list that takes no more room than its elements.
///
/// A text format does not say how long a list is, and one that grows as it is
/// read keeps up to half of its room empty. A group keeps thousands of lists
/// of members, most of one payer and a few participants: a list of one is
/// allocated once at its size, and one of a few once and then cut to it.
///
/// # Errors
///
/// The deserialiser's error when the input is not a list, or an element is
/// refused.
pub fn deserialise<'de, Deserialiser, Element>(
    deserialiser: Deserialiser,
) -> Result<Vec<Element>, Deserialiser::Error>
where
    Deserialiser: Deserializer<'de>,
    Element: Deserialize<'de>,
{
    deserialiser.deserialize_seq(ListVisitor(PhantomData))
}

struct ListVisitor<Element>(PhantomData<Element>);

impl<'de, Element: Deserialize<'de>> Visitor<'de> for ListVisitor<Element> {
    type Value = Vec<Element>;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a list")
    }

    fn visit_seq<Elements: SeqAccess<'de>>(
        self,
        mut elements: Elements,
    ) -> Result<Vec<Element>, Elements::Error> {
        let Some(first) = elements.next_element()? else {
            return Ok(Vec::new());
        };
        let Some(second) = elements.next_element()? else {
            return Ok(vec![first]);
        };
        let mut list = Vec::with_capacity(FEW);

        list.extend([first, second]);

        while let Some(element) = elements.next_element()? {
            list.push(element);
        }

        list.shrink_to_fit();

        Ok(list)
    }
}

#[cfg(test)]
mod tests;
