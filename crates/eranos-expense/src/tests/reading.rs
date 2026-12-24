//! What is read from an expense: a member missing from its members or its
//! participants could be removed from the group, a saved form that lost a
//! field or skipped validation would load as another expense, and a split
//! converted as another variant would reach the bindings in the wrong form.

use super::*;

/// A member who only paid, or only shared, would be missing from the
/// expense's members and could be removed from the group.
#[test]
fn members_are_the_payers_and_the_participants() {
    // A payer who does not share.
    let expense = dinner()
        .paid_by(dan())
        .split(Split::equal([ana(), bob()]))
        .build()
        .unwrap();
    assert_eq!(expense.members(), BTreeSet::from([ana(), bob(), dan()]));

    // A payer who also shares is counted once.
    let paid_by_a_participant = dinner()
        .paid_by(ana())
        .split(Split::equal([ana(), bob()]))
        .build()
        .unwrap();
    assert_eq!(
        paid_by_a_participant.members(),
        BTreeSet::from([ana(), bob()])
    );

    assert_eq!(
        itemised_expense().members(),
        BTreeSet::from([ana(), bob(), carol()])
    );
}

/// Members who share only one line of a receipt would be missing from the
/// participants.
#[test]
fn participants_are_everyone_who_shares_the_cost() {
    // A whole split.
    let whole = ExpenseSplit::Whole(Split::equal([carol(), ana()]));
    assert_eq!(whole.participants(), BTreeSet::from([ana(), carol()]));

    // Items shared by overlapping members.
    assert_eq!(
        itemised_expense().split().participants(),
        BTreeSet::from([ana(), carol()])
    );
}

/// Saved expenses would fail to load, load with another total, or an
/// invalid expense would load.
#[cfg(feature = "serde")]
#[test]
fn expenses_round_trip_through_serde() {
    // A whole split with every optional field; the total is derived.
    let expense = full_expense();
    let json = serde_json::to_string(&expense).unwrap();

    assert!(!json.contains("total"));
    assert_eq!(serde_json::from_str::<Expense>(&json).unwrap(), expense);

    // An itemised split without a note or a tip.
    let itemised = itemised_expense();
    let itemised_json = serde_json::to_string(&itemised).unwrap();

    assert!(!itemised_json.contains("note"));
    assert!(!itemised_json.contains(r#""tip":"#));

    // A fixed zero tip is not the default, so it is written.
    let zero_tip = itemised
        .to_builder()
        .tip(TipRule::fixed(euros(0)))
        .build()
        .unwrap();
    let zero_tip_json = serde_json::to_string(&zero_tip).unwrap();

    assert!(zero_tip_json.contains(r#""tip":{"value":{"fixed":"#));
    assert_eq!(
        serde_json::from_str::<Expense>(&zero_tip_json).unwrap(),
        zero_tip
    );
    assert_eq!(
        serde_json::from_str::<Expense>(&itemised_json).unwrap(),
        itemised
    );

    // A conversion at 1 keeps its rate; a local cost is written without one.
    let pegged = itemised
        .to_builder()
        .cost(euros(9_000).at(ExchangeRate::ONE))
        .build()
        .unwrap();
    let pegged_json = serde_json::to_string(&pegged).unwrap();

    assert!(pegged_json.contains(r#""exchange_rate":"1""#));
    assert!(!itemised_json.contains("exchange_rate"));
    assert_eq!(
        serde_json::from_str::<Expense>(&pegged_json).unwrap(),
        pegged
    );

    // Loading validates like the builder.
    let tampered = itemised_json.replace(
        r#""amount":{"minor_units":9000,"currency":"EUR""#,
        r#""amount":{"minor_units":9001,"currency":"EUR""#,
    );
    assert_ne!(tampered, itemised_json);
    assert!(serde_json::from_str::<Expense>(&tampered).is_err());

    // A record that is not an expense's shape is refused before its checks.
    assert!(serde_json::from_str::<Expense>(r#"{"name":"Dinner"}"#).is_err());
}

/// An expense's division as a crate outside this one converts it.
#[derive(Debug, PartialEq, Eq)]
enum ConvertedExpenseSplit {
    Whole(Split),
    Itemised(Vec<ExpenseItem>),
}

impl FromExpenseSplit for ConvertedExpenseSplit {
    fn whole(split: &Split) -> Self {
        Self::Whole(split.clone())
    }

    fn itemised(items: &[ExpenseItem]) -> Self {
        Self::Itemised(items.to_vec())
    }
}

/// A conversion that called another variant's method would hand the
/// bindings an itemised bill as one split, or one split as a bill.
#[test]
fn an_expense_split_converts_through_the_method_of_its_variant() {
    let split = Split::equal([ana(), bob()]);
    assert_eq!(
        ConvertedExpenseSplit::from_expense_split(&ExpenseSplit::Whole(split.clone())),
        ConvertedExpenseSplit::Whole(split)
    );

    let wine = ExpenseItem::builder("Wine", euros(2_400), [ana(), bob()])
        .build()
        .unwrap();
    assert_eq!(
        ConvertedExpenseSplit::from_expense_split(&ExpenseSplit::Itemised(vec![wine.clone()])),
        ConvertedExpenseSplit::Itemised(vec![wine])
    );
}
