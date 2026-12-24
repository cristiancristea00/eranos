//! Random sequences of changes to a group. The other tests pin one rule each;
//! this property finds a sequence after which the totals differ from the
//! entries, a refused change left something behind, or a settlement leaves a
//! balance open.

use eranos_expense::MemberParts;
use eranos_money::Parts;
use proptest::prelude::*;

use super::*;

/// A participant drawn for a random expense: the position of the member,
/// and their parts in hundredths.
#[derive(Debug, Clone, Copy)]
struct DrawnParts {
    member: usize,
    hundredths: u32,
}

/// The identifiers an app might give a random entry, outside the shape of a
/// generated one: before the nil UUID text, after every generated text, and
/// beyond ASCII. Drawn more than once, one is refused as a duplicate.
const GIVEN: [&str; 4] = ["-food", "!a", "zz", "Ωmega · 2"];

/// Draws one change to apply to a five-member group.
#[derive(Debug, Clone)]
enum Operation {
    Archive {
        member: usize,
    },
    Unarchive {
        member: usize,
    },
    RemoveCategory {
        category: usize,
    },
    AddExpense {
        id: Option<usize>,
        amount: i64,
        payer: usize,
        participants: Vec<DrawnParts>,
        category: usize,
    },
    NoteExpense {
        position: usize,
    },
    RecategoriseExpense {
        position: usize,
        category: usize,
    },
    ReplaceExpense {
        position: usize,
        amount: i64,
        payer: usize,
    },
    RemoveExpense {
        position: usize,
    },
    AddTransfer {
        id: Option<usize>,
        sender: usize,
        receiver: usize,
        amount: i64,
    },
    RemoveTransfer {
        position: usize,
    },
}

/// Draws a participant of a random expense.
fn drawn_parts() -> impl Strategy<Value = DrawnParts> {
    (0_usize..5, 1_u32..400).prop_map(|(member, hundredths)| DrawnParts { member, hundredths })
}

fn operation() -> impl Strategy<Value = Operation> {
    prop_oneof![
        4 => (proptest::option::of(0..GIVEN.len()), 1_i64..100_000, 0_usize..3, 0_usize..5, proptest::collection::vec(drawn_parts(), 1..5))
            .prop_map(|(id, amount, category, payer, participants)| Operation::AddExpense { id, amount, payer, participants, category }),
        2 => (0_usize..8, 1_i64..100_000, 0_usize..5)
            .prop_map(|(position, amount, payer)| Operation::ReplaceExpense { position, amount, payer }),
        1 => (0_usize..8).prop_map(|position| Operation::NoteExpense { position }),
        1 => (0_usize..8, 0_usize..3)
            .prop_map(|(position, category)| Operation::RecategoriseExpense { position, category }),
        1 => (0_usize..8).prop_map(|position| Operation::RemoveExpense { position }),
        2 => (proptest::option::of(0..GIVEN.len()), 0_usize..5, 0_usize..5, 1_i64..50_000).prop_map(|(id, sender, receiver, amount)| Operation::AddTransfer { id, sender, receiver, amount }),
        1 => (0_usize..8).prop_map(|position| Operation::RemoveTransfer { position }),
        1 => (0_usize..5).prop_map(|member| Operation::Archive { member }),
        1 => (0_usize..5).prop_map(|member| Operation::Unarchive { member }),
        1 => (0_usize..3).prop_map(|category| Operation::RemoveCategory { category }),
    ]
}

/// Replaces the expense at `position` with a version changed by `edit`,
/// returning whether there is one and the group accepted the version.
fn replaces_expense(
    group: &mut ExpenseGroup,
    position: usize,
    edit: impl FnOnce(ExpenseBuilder) -> ExpenseBuilder,
) -> bool {
    let Some(expense) = group.expenses().nth(position) else {
        return false;
    };
    let edited = edit(expense.to_builder()).build();

    edited.is_ok_and(|edited| group.replace_expense(edited).is_ok())
}

/// Applies `operation`, returning whether the group accepted it;
/// `categories` starts with the built-in one.
fn apply(
    group: &mut ExpenseGroup,
    members: &[MemberId],
    categories: &[CategoryId],
    operation: &Operation,
) -> bool {
    let money = |amount| Money::from_minor_units(amount, CurrencyCode::EUR);
    let expense_at =
        |current: &ExpenseGroup, position: usize| current.expenses().map(Expense::id).nth(position);
    let transfer_at = |current: &ExpenseGroup, position: usize| {
        current.transfers().map(Transfer::id).nth(position)
    };

    match operation.clone() {
        Operation::Archive { member } => group.archive_member(members[member]).is_ok(),
        Operation::Unarchive { member } => group.unarchive_member(members[member]).is_ok(),
        Operation::RemoveCategory { category } => {
            group.remove_category(categories[category]).is_ok()
        }
        Operation::AddExpense {
            id,
            amount,
            payer,
            participants,
            category,
        } => {
            let mut chosen: Vec<MemberParts> = Vec::new();

            for participant in participants {
                let member = members[participant.member];

                if chosen.iter().all(|share| share.member() != member) {
                    chosen.push(MemberParts::new(
                        member,
                        Parts::from_hundredths(participant.hundredths).unwrap(),
                    ));
                }
            }

            let id = id.map_or_else(ExpenseId::generate, |index| {
                ExpenseId::new(GIVEN[index]).unwrap()
            });
            let expense = Expense::builder_with_id(
                id,
                "Random",
                money(amount),
                members[payer],
                Split::parts(chosen),
                day(),
            )
            .category(categories[category])
            .build()
            .unwrap();

            group.add_expense(expense).is_ok()
        }
        Operation::NoteExpense { position } => {
            replaces_expense(group, position, |builder| builder.note("Noted"))
        }
        Operation::RecategoriseExpense { position, category } => {
            replaces_expense(group, position, |builder| {
                builder.category(categories[category])
            })
        }
        Operation::ReplaceExpense {
            position,
            amount,
            payer,
        } => replaces_expense(group, position, |builder| {
            builder.cost(money(amount)).paid_by(members[payer])
        }),
        Operation::RemoveExpense { position } => {
            expense_at(group, position).is_some_and(|id| group.remove_expense(id).is_ok())
        }
        Operation::AddTransfer {
            id,
            sender,
            receiver,
            amount,
        } => {
            let id = id.map_or_else(TransferId::generate, |index| {
                TransferId::new(GIVEN[index]).unwrap()
            });
            let Ok(transfer) = Transfer::builder_with_id(
                id,
                members[sender],
                members[receiver],
                money(amount),
                day(),
            )
            .build() else {
                return false;
            };

            group.add_transfer(transfer).is_ok()
        }
        Operation::RemoveTransfer { position } => {
            transfer_at(group, position).is_some_and(|id| group.remove_transfer(id).is_ok())
        }
    }
}

proptest! {
    /// Whatever sequence of changes the apps make, the incremental totals
    /// equal a full rebuild, balances sum to zero, a refused change leaves
    /// the group untouched, and every settlement clears every balance.
    #[test]
    fn random_changes_keep_the_group_consistent(operations in proptest::collection::vec(operation(), 1..40)) {
        let mut group = ExpenseGroup::builder_with_id(ExpenseGroupId::new(GIVEN[3]).unwrap(), "Random", CurrencyCode::EUR).build().unwrap();

        // Members and categories under given and generated identifiers.
        let mut members: Vec<MemberId> = ["Ana", "Bob", "Carol"].iter().map(|name| group.add_member(person(name)).unwrap()).collect();
        let given = |index: usize| MemberId::new(GIVEN[index]).unwrap();

        members.push(group.add_member(Member::builder_with_id(given(1), "Dan").build().unwrap()).unwrap());
        members.push(group.add_member(Member::builder_with_id(given(2), "Eve").build().unwrap()).unwrap());
        let food = Category::with_id(CategoryId::new(GIVEN[0]).unwrap(), "Food").unwrap();
        let categories = [
            CategoryId::UNCATEGORISED,
            group.add_category(food).unwrap(),
            group.add_category(Category::new("Fuel").unwrap()).unwrap(),
        ];

        for operation in &operations {
            let before = group.clone();

            if !apply(&mut group, &members, &categories, operation) {
                prop_assert_eq!(&group, &before);
                prop_assert_eq!(&group.ledger, &before.ledger);
            }

            prop_assert_eq!(&group.ledger, &rebuilt(&group));

            // The plans asked for before the change, or computed after it, are
            // the ones a group without any gives.
            let mut fresh = group.clone();
            fresh.settlements.clear();

            for &strategy in SettlementStrategy::all() {
                prop_assert_eq!(group.settlement(strategy), fresh.settlement(strategy));
            }

            let nets: i64 = group.summary().members().map(|summary| summary.net().minor_units()).sum();
            prop_assert_eq!(nets, 0);
        }

        for &strategy in SettlementStrategy::all() {
            let mut settled = group.clone();
            let payments = settled.settlement(strategy).unwrap().payments().to_vec();

            for payment in payments {
                settled.add_transfer(Transfer::builder_from_payment(&payment, day()).build().unwrap()).unwrap();
            }

            prop_assert!(settled.summary().members().all(|summary| summary.net().is_zero()));
        }
    }
}
