//! Saving a group and loading it again. A group that came back with another
//! identifier, order, total, or plan, or with a detail it never had, would
//! silently change what people owe.

use eranos::{
    Category, CategoryId, CategoryTotal, CurrencyCode, Expense, ExpenseGroup, ExpenseGroupId,
    ExpenseId, Member, MemberId, SettlementStrategy, Split, Transfer, TransferId,
};

use crate::{Trip, day, eur, trip};

/// Loading a saved group must give back the same group, the same totals,
/// and the same plans; anything else silently changes what people owe.
#[test]
fn a_group_round_trips_through_json() {
    let Trip { group, carol, .. } = trip();
    let text = serde_json::to_string(&group).unwrap();
    let loaded: ExpenseGroup = serde_json::from_str(&text).unwrap();

    assert_eq!(loaded, group);
    assert_eq!(loaded.summary(), group.summary());

    for &strategy in SettlementStrategy::all() {
        assert_eq!(
            loaded.settlement(strategy).unwrap(),
            group.settlement(strategy).unwrap()
        );
    }

    // The archived member stays archived, and keeps her history.
    assert_eq!(loaded.is_archived(carol), Some(true));
    assert_eq!(serde_json::to_string(&loaded).unwrap(), text);
}

/// A file whose identifiers are other text than UUIDs would not load, would
/// come back with its identifiers changed, or would list a category whose
/// identifier sorts before the nil UUID text ahead of Uncategorised.
#[test]
fn identifiers_load_as_written_and_uncategorised_stays_first() {
    let mut group = ExpenseGroup::builder("Lisbon", CurrencyCode::EUR)
        .build()
        .unwrap();
    let ana = group
        .add_member(Member::builder("Ana").build().unwrap())
        .unwrap();
    let bob = group
        .add_member(Member::builder("Bob").build().unwrap())
        .unwrap();
    let food = group.add_category(Category::new("Food").unwrap()).unwrap();
    let everyone = Split::equal([ana, bob]);
    let dinner = Expense::builder("Dinner", eur("30.00"), ana, everyone.clone(), day())
        .category(food)
        .build()
        .unwrap();

    group.add_expense(dinner).unwrap();

    let taxi = Expense::builder("Taxi", eur("10.00"), bob, everyone, day())
        .build()
        .unwrap();
    group.add_expense(taxi).unwrap();

    let text = serde_json::to_string(&group)
        .unwrap()
        .replace(&group.id().to_string(), "Lisbon 2026")
        .replace(&ana.to_string(), "ana")
        .replace(&bob.to_string(), "Bob")
        .replace(&food.to_string(), "-food");

    let loaded: ExpenseGroup = serde_json::from_str(&text).unwrap();

    assert_eq!(loaded.id().as_str(), "Lisbon 2026");

    // Members in the byte order of their identifiers: uppercase first.
    assert_eq!(
        loaded
            .members()
            .map(|member| member.id().to_string())
            .collect::<Vec<_>>(),
        ["Bob", "ana"]
    );

    // `-food` sorts before the nil UUID text, and is listed after it.
    let listed = [CategoryId::UNCATEGORISED, CategoryId::new("-food").unwrap()];
    assert!(CategoryId::UNCATEGORISED > listed[1]);
    assert_eq!(
        loaded.categories().map(Category::id).collect::<Vec<_>>(),
        listed
    );

    let summary = loaded.summary();
    assert_eq!(
        summary
            .category_totals()
            .map(CategoryTotal::category)
            .collect::<Vec<_>>(),
        listed
    );
    assert_eq!(
        summary
            .member_category_totals(MemberId::new("Bob").unwrap())
            .map(CategoryTotal::category)
            .collect::<Vec<_>>(),
        listed
    );

    // Saved again, the identifiers read back as they were written.
    let saved = serde_json::to_string(&loaded).unwrap();
    assert_eq!(
        serde_json::from_str::<ExpenseGroup>(&saved).unwrap(),
        loaded
    );

    // An identifier the rules refuse fails the read, naming the rule.
    let padded = text.replace("\"ana\"", "\" ana\"");
    let refused = serde_json::from_str::<ExpenseGroup>(&padded).unwrap_err();

    assert!(
        refused
            .to_string()
            .contains("an identifier cannot start or end with whitespace"),
        "{refused}"
    );
}

/// A group whose app gave it and its entries identifiers of its own would
/// not save, or would load under other identifiers, in another order, or
/// with other totals.
#[test]
fn a_group_with_given_identifiers_round_trips() {
    let mut group = ExpenseGroup::builder_with_id(
        ExpenseGroupId::new("zz").unwrap(),
        "Lisbon",
        CurrencyCode::EUR,
    )
    .build()
    .unwrap();
    let member = |id: MemberId, name: &str| Member::builder_with_id(id, name).build().unwrap();
    let ana = group
        .add_member(member(MemberId::new("!a").unwrap(), "Ana"))
        .unwrap();
    let bob = group
        .add_member(member(MemberId::new("Bøb").unwrap(), "Bob"))
        .unwrap();
    let carol = group
        .add_member(Member::builder("Carol").build().unwrap())
        .unwrap();

    let food = Category::with_id(CategoryId::new("-food").unwrap(), "Food").unwrap();
    let food = group.add_category(food).unwrap();
    let fuel = group.add_category(Category::new("Fuel").unwrap()).unwrap();

    let dinner = Expense::builder_with_id(
        ExpenseId::new("晚餐").unwrap(),
        "Dinner",
        eur("30.00"),
        ana,
        Split::equal([ana, bob, carol]),
        day(),
    )
    .category(food)
    .build()
    .unwrap();
    let dinner = group.add_expense(dinner).unwrap();

    let taxi = Expense::builder(
        "Taxi",
        eur("12.00"),
        carol,
        Split::equal([bob, carol]),
        day(),
    )
    .category(fuel)
    .build()
    .unwrap();
    let taxi = group.add_expense(taxi).unwrap();

    let repayment = Transfer::builder_with_id(
        TransferId::new("zz").unwrap(),
        bob,
        ana,
        eur("10.00"),
        day(),
    )
    .build()
    .unwrap();
    let repayment = group.add_transfer(repayment).unwrap();

    let json = serde_json::to_string(&group).unwrap();

    for text in [r#""zz""#, r#""!a""#, r#""Bøb""#, r#""-food""#, r#""晚餐""#] {
        assert!(json.contains(text), "{text}");
    }

    let loaded: ExpenseGroup = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded, group);
    assert_eq!(loaded.summary(), group.summary());
    assert_eq!(loaded.id().as_str(), "zz");

    // Byte order: `!` before the digits of generated text, before `B`.
    assert_eq!(
        loaded.members().map(Member::id).collect::<Vec<_>>(),
        [ana, carol, bob]
    );

    // Uncategorised first, then `-food` and the generated text.
    assert_eq!(
        loaded.categories().map(Category::id).collect::<Vec<_>>(),
        [CategoryId::UNCATEGORISED, food, fuel]
    );

    // A generated identifier's digits before the bytes of `晚`.
    assert_eq!(
        loaded.expenses().map(Expense::id).collect::<Vec<_>>(),
        [taxi, dinner]
    );
    assert_eq!(
        loaded.transfers().map(Transfer::id).collect::<Vec<_>>(),
        [repayment]
    );
    assert_eq!(serde_json::to_string(&loaded).unwrap(), json);
}

/// A group with none of the optional details round-trips as well, without
/// gaining any.
#[test]
fn a_bare_group_round_trips_through_json() {
    let group = ExpenseGroup::builder("Bare", CurrencyCode::EUR)
        .build()
        .unwrap();
    let text = serde_json::to_string(&group).unwrap();

    assert!(!text.contains("note"), "{text}");

    let loaded: ExpenseGroup = serde_json::from_str(&text).unwrap();
    assert_eq!(loaded, group);
    assert_eq!(loaded.note(), None);
    assert_eq!(loaded.language(), None);
}
