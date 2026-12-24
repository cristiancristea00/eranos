//! Tests for the table behind the ledger's totals. A slot that moved with its
//! row, or that two rows shared, would credit one member with another's
//! debts, and rows out of order would list the members differently from one
//! device to another.

use std::collections::BTreeMap;

use proptest::collection::vec;
use proptest::prelude::*;

use super::*;

/// One step of the randomised test, on a key out of a few.
#[derive(Debug, Clone, Copy)]
enum Step {
    /// Adds an amount to the row of a key, inserting it if needed.
    Add {
        key: u8,
        expected: usize,
        amount: i32,
    },
    Remove {
        key: u8,
        expected: usize,
    },
    RetainEven,
}

impl Step {
    fn any() -> impl Strategy<Value = Self> {
        prop_oneof![
            6 => (0..12_u8, 0..14_usize, -3..4_i32)
                .prop_map(|(key, expected, amount)| Self::Add { key, expected, amount }),
            3 => (0..12_u8, 0..14_usize).prop_map(|(key, expected)| Self::Remove { key, expected }),
            1 => Just(Self::RetainEven),
        ]
    }
}

/// A row of the simple model: its slot and its value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ModelRow {
    slot: Slot,
    value: i32,
}

proptest! {
    /// A row would be found under another key, listed out of order, or lose
    /// its slot when a row before it comes or goes, wherever the caller
    /// expects its key.
    #[test]
    fn a_table_is_a_sorted_map_whose_slots_stay_put(steps in vec(Step::any(), 1..80)) {
        let mut table: Table<u8, i32> = Table::new();
        let mut model: BTreeMap<u8, ModelRow> = BTreeMap::new();

        for step in steps {
            match step {
                Step::Add { key, expected, amount } => {
                    let placed = table.insert(key, expected);
                    *placed.row += amount;
                    let row = ModelRow { slot: placed.slot, value: *placed.row };
                    let position = placed.position;
                    let before = model.insert(key, row);

                    prop_assert_eq!(position, model.keys().position(|&other| key == other).unwrap());

                    // A row keeps its slot, and a new one starts at zero.
                    prop_assert_eq!(
                        before.unwrap_or(ModelRow { slot: row.slot, value: 0 }),
                        ModelRow { slot: row.slot, value: row.value - amount }
                    );
                }
                Step::Remove { key, expected } => {
                    prop_assert_eq!(table.find(&key, expected).is_some(), model.contains_key(&key));
                    prop_assert_eq!(
                        table.remove(&key, expected),
                        model.remove(&key).map(|row| row.value)
                    );
                }
                Step::RetainEven => {
                    table.retain(|value| 0 == value % 2);
                    model.retain(|_, row| 0 == row.value % 2);
                }
            }

            let rows: Vec<_> = table
                .iter()
                .map(|keyed| (keyed.key, ModelRow { slot: keyed.slot, value: keyed.row }))
                .collect();
            prop_assert_eq!(rows, model.iter().map(|(&key, &row)| (key, row)).collect::<Vec<_>>());

            // No two rows share a slot, and each is below the number of slots.
            let mut slots: Vec<_> = model.values().map(|row| row.slot).collect();
            slots.sort_unstable();
            slots.dedup();

            prop_assert_eq!(slots.len(), model.len());
            prop_assert!(slots.iter().all(|slot| slot.number() < table.slots()));

            for key in 0..12 {
                prop_assert_eq!(table.get(&key).copied(), model.get(&key).map(|row| row.value));
            }
        }

        // Slots are reused: twelve keys never take more than twelve.
        prop_assert!(table.slots() <= 12);
    }
}
