//! What a group and its entries are created with. A name or a note kept with
//! stray whitespace, an identifier other than the one an app gave, a second
//! entry under a key the group holds, or a new name that moved a total would
//! store another group than the one the app made.

use super::*;

/// A new group starts empty, with its normalised details and an
/// identifier of its own.
#[test]
fn a_new_group_starts_empty() {
    let group = ExpenseGroup::builder("  Lisbon ", CurrencyCode::EUR)
        .note(" ")
        .language(Language::parse("pt-PT").unwrap())
        .build()
        .unwrap();
    let other = ExpenseGroup::builder("Lisbon", CurrencyCode::EUR)
        .build()
        .unwrap();

    assert_ne!(group.id(), other.id());
    assert_eq!(group.name(), "Lisbon");
    assert_eq!(group.note(), None);
    assert_eq!(group.currency(), CurrencyCode::EUR);
    assert_eq!(group.language().map(Language::as_str), Some("pt-PT"));
    assert_eq!(group.members().len(), 0);
    assert_eq!(group.summary().total_spent(), eur("0"));

    // A blank name is refused.
    assert!(
        ExpenseGroup::builder(" ", CurrencyCode::EUR)
            .build()
            .is_err()
    );
}

/// A new group's note would keep stray whitespace, or a note set before a
/// clear, or after it, would end up otherwise than the last call says.
#[test]
fn a_new_group_description_is_trimmed_and_the_last_call_wins() {
    let builder = || ExpenseGroup::builder("Lisbon", CurrencyCode::EUR);
    let described = builder().note("  Weekend \n").build().unwrap();

    assert_eq!(described.note(), Some("Weekend"));

    let set_after = builder().clear_note().note("Weekend").build().unwrap();
    assert_eq!(set_after.note(), Some("Weekend"));

    let cleared_after = builder().note("Weekend").clear_note().build().unwrap();
    assert_eq!(cleared_after.note(), None);
}

/// A group from an app's own store would get another identifier than its
/// key, two groups would share a generated one, or a builder would keep its
/// identifier when it is given another.
#[test]
fn a_new_group_takes_the_identifier_it_is_given() {
    let id = ExpenseGroupId::new("Lisboa · 2026").unwrap();
    let group = ExpenseGroup::builder_with_id(id, "Lisbon", CurrencyCode::EUR)
        .build()
        .unwrap();

    assert_eq!(group.id(), id);

    // Without one, each group generates its own.
    let generated = || {
        ExpenseGroup::builder("Lisbon", CurrencyCode::EUR)
            .build()
            .unwrap()
            .id()
    };
    assert_ne!(generated(), generated());

    // The last call wins.
    let other = ExpenseGroupId::new("zz").unwrap();
    let moved = ExpenseGroup::builder_with_id(id, "Lisbon", CurrencyCode::EUR)
        .id(other)
        .build()
        .unwrap();

    assert_eq!(moved.id(), other);
}

/// Entries from an app's own store would be stored under other identifiers
/// than their keys, or a second entry under a key the group holds would
/// replace the first.
#[test]
fn entries_take_the_identifiers_they_are_given_once() {
    let mut group = ExpenseGroup::builder("Trip", CurrencyCode::EUR)
        .build()
        .unwrap();
    let (ana_id, bob_id) = (MemberId::new("!a").unwrap(), MemberId::new("zz").unwrap());
    let ana = Member::builder_with_id(ana_id, "Ana").build().unwrap();

    assert_eq!(group.add_member(ana), Ok(ana_id));
    assert_eq!(
        group.add_member(Member::builder_with_id(bob_id, "Bob").build().unwrap()),
        Ok(bob_id)
    );

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateMember(ana_id),
        |group| group.add_member(Member::builder_with_id(ana_id, "Anna").build().unwrap()),
    );
    let food_id = CategoryId::new("-food").unwrap();

    assert_eq!(
        group.add_category(Category::with_id(food_id, "Food").unwrap()),
        Ok(food_id)
    );

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(food_id),
        |group| group.add_category(Category::with_id(food_id, "Fuel").unwrap()),
    );
    let dinner_id = ExpenseId::new("Ωmega").unwrap();
    let dinner = || {
        shared("30.00", ana_id, &[ana_id, bob_id])
            .to_builder()
            .id(dinner_id)
            .category(food_id)
    };

    assert_eq!(group.add_expense(dinner().build().unwrap()), Ok(dinner_id));

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateExpense(dinner_id),
        |group| group.add_expense(dinner().name("Lunch").build().unwrap()),
    );
    let repayment_id = TransferId::new("repayment 1").unwrap();
    let repayment = || {
        transfer(bob_id, ana_id, "15.00")
            .to_builder()
            .id(repayment_id)
    };

    assert_eq!(
        group.add_transfer(repayment().build().unwrap()),
        Ok(repayment_id)
    );

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateTransfer(repayment_id),
        |group| group.add_transfer(repayment().note("Again").build().unwrap()),
    );

    // Each is stored under its key, and the books balance.
    assert_eq!(
        group.members().map(Member::id).collect::<Vec<_>>(),
        [ana_id, bob_id]
    );
    assert_eq!(group.expense(dinner_id).map(Expense::name), Some("Shared"));
    assert_eq!(
        group.transfer(repayment_id).map(Transfer::amount),
        Some(eur("15.00"))
    );
    assert!(
        group
            .summary()
            .members()
            .all(|member| member.net().is_zero())
    );
    assert_eq!(&group.ledger, &rebuilt(&group));
}

/// Group details change without touching entries or totals.
#[test]
fn details_change_in_place() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();

    let summary = group.summary().clone();
    group.set_name("Porto").unwrap();
    group.set_note("  Weekend  ");
    group.set_language(Language::parse("en").unwrap());

    assert_eq!(group.name(), "Porto");
    assert_eq!(group.note(), Some("Weekend"));
    assert_eq!(group.language().map(Language::as_str), Some("en"));

    // Clearing works, with blank text or by name, and a blank name is
    // refused.
    group.set_note("");
    group.set_language(None);

    assert_eq!(group.note(), None);
    assert_eq!(group.language(), None);

    group.set_note("Weekend");
    group.clear_note();

    assert_eq!(group.note(), None);
    assert!(group.set_name(" ").is_err());
    assert_eq!(group.name(), "Porto");
    assert_eq!(*group.summary(), summary);
}
