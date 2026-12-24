//! Rows in the order of their keys, each with a number that stays its own.

use std::slice;

/// The number of a row in its [`Table`], which it keeps from the moment its
/// key is inserted until it is removed, whatever keys come and go around it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Slot(u32);

impl Slot {
    /// The slot numbered `number`. No table that fits in memory has 2^32 of
    /// them.
    fn new(number: usize) -> Self {
        Self(u32::try_from(number).unwrap_or(u32::MAX))
    }

    /// The number.
    pub(crate) fn number(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

/// Rows sorted by their keys, one per key.
///
/// The ledger's keys are 64-byte identifiers. A row's slot names it in four
/// bytes, so a table about pairs of rows compares and stores two numbers in
/// place of two identifiers, and no row that comes or goes renumbers it.
#[derive(Debug, Clone)]
pub(crate) struct Table<Key, Row> {
    /// Sorted by key.
    rows: Vec<Keyed<Key, Row>>,
    /// The slots of removed rows, which the next inserted ones take; with
    /// those of `rows`, every number below the sum of the two lengths.
    free: Vec<Slot>,
}

/// A row with its key and its slot.
#[derive(Debug, Clone)]
pub(crate) struct Keyed<Key, Row> {
    pub(crate) key: Key,
    pub(crate) slot: Slot,
    pub(crate) row: Row,
}

/// A row to change, and its position in the order of the keys.
#[derive(Debug)]
pub(crate) struct Placed<'table, Row> {
    pub(crate) position: usize,
    pub(crate) slot: Slot,
    pub(crate) row: &'table mut Row,
}

impl<Key, Row> Table<Key, Row> {
    /// A table without rows.
    pub(crate) const fn new() -> Self {
        Self {
            rows: Vec::new(),
            free: Vec::new(),
        }
    }

    /// The rows in the order of their keys.
    pub(crate) fn iter(&self) -> slice::Iter<'_, Keyed<Key, Row>> {
        self.rows.iter()
    }

    /// The rows in the order of their keys, to change them.
    pub(crate) fn iter_mut(&mut self) -> slice::IterMut<'_, Keyed<Key, Row>> {
        self.rows.iter_mut()
    }

    /// The number of slots that rows have or had.
    pub(crate) const fn slots(&self) -> usize {
        self.rows.len() + self.free.len()
    }

    /// The position of each row in the order of the keys, by the number of its
    /// slot; zero for a free one.
    #[expect(
        clippy::indexing_slicing,
        reason = "every slot was numbered below the number of slots, which never falls"
    )]
    pub(crate) fn positions(&self) -> Vec<usize> {
        let mut positions = vec![0; self.slots()];

        for (position, keyed) in self.rows.iter().enumerate() {
            positions[keyed.slot.number()] = position;
        }

        positions
    }

    /// Keeps the rows for which `is_kept` holds.
    pub(crate) fn retain(&mut self, mut is_kept: impl FnMut(&Row) -> bool) {
        let free = &mut self.free;

        self.rows.retain(|keyed| {
            let kept = is_kept(&keyed.row);

            if !kept {
                free.push(keyed.slot);
            }

            kept
        });
    }
}

impl<Key: Ord, Row> Table<Key, Row> {
    /// The position of `key` in the order of the keys, or the one it would
    /// have.
    ///
    /// `expected` is tried before a search: a caller with keys in order
    /// expects each just after the one before it, where it is unless the
    /// table holds a key between them.
    fn position(&self, key: &Key, expected: usize) -> Result<usize, usize> {
        if self.rows.get(expected).is_some_and(|row| *key == row.key) {
            return Ok(expected);
        }

        self.rows.binary_search_by(|row| row.key.cmp(key))
    }

    /// The row of `key`, if the table has one.
    pub(crate) fn get(&self, key: &Key) -> Option<&Row> {
        let position = self.position(key, 0).ok()?;

        self.rows.get(position).map(|keyed| &keyed.row)
    }

    /// The slot of `key`, if the table has a row of it.
    pub(crate) fn slot(&self, key: &Key) -> Option<Slot> {
        let position = self.position(key, 0).ok()?;

        self.rows.get(position).map(|keyed| keyed.slot)
    }

    /// The row of `key`, if the table has one, looked for first at the
    /// position `expected`.
    pub(crate) fn find(&mut self, key: &Key, expected: usize) -> Option<Placed<'_, Row>> {
        let position = self.position(key, expected).ok()?;

        Some(self.placed(position))
    }

    /// The row of `key`, a default one unless the table had one, looked for
    /// first at the position `expected`.
    pub(crate) fn insert(&mut self, key: Key, expected: usize) -> Placed<'_, Row>
    where
        Row: Default,
    {
        let position = self.position(&key, expected).unwrap_or_else(|position| {
            let slot = self
                .free
                .pop()
                .unwrap_or_else(|| Slot::new(self.rows.len()));
            self.rows.insert(
                position,
                Keyed {
                    key,
                    slot,
                    row: Row::default(),
                },
            );

            position
        });

        self.placed(position)
    }

    /// The row at `position`, which [`position`](Self::position) found or a
    /// row was inserted at.
    #[expect(
        clippy::indexing_slicing,
        reason = "both callers pass the position of a row the table holds"
    )]
    fn placed(&mut self, position: usize) -> Placed<'_, Row> {
        let Keyed { slot, row, .. } = &mut self.rows[position];

        Placed {
            position,
            slot: *slot,
            row,
        }
    }

    /// Removes the row of `key`, if the table has one, looked for first at the
    /// position `expected`.
    pub(crate) fn remove(&mut self, key: &Key, expected: usize) -> Option<Row> {
        let position = self.position(key, expected).ok()?;
        let Keyed { slot, row, .. } = self.rows.remove(position);
        self.free.push(slot);

        Some(row)
    }
}

#[cfg(test)]
mod tests;
