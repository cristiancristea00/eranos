//! The stored shapes. A field renamed, moved, or written when it is derived
//! or at its default, or a value written in another form, would make every
//! saved group unreadable, or change what an older reader makes of it.

use eranos::{CalendarDate, CurrencyCode, Discount, ExchangeRate, Parts, Percentage, TimeOfDay};
use serde_json::json;

use crate::{Trip, eur, json_of, trip};

/// The field names and value shapes are the stored format; renaming one
/// would make every saved group unreadable.
#[test]
fn the_json_shape_is_pinned() {
    let Trip { group, ana, carol } = trip();
    let value = json_of(&group);

    assert_eq!(value["format"], json!(4));
    assert_eq!(value["id"], json!(group.id().to_string()));
    assert_eq!(value["name"], json!("Lisbon"));
    assert_eq!(value["currency"], json!("EUR"));
    assert_eq!(value["language"], json!("pt-PT"));

    // The version leads, then the identifier, then what describes the group
    // and what it holds; every entry starts with its own identifier.
    let text = serde_json::to_string(&group).unwrap();
    let start = format!(
        r#"{{"format":4,"id":"{}","name":"Lisbon","currency":"EUR","note":"Autumn trip","language":"pt-PT","members":[{{"id":"#,
        group.id()
    );

    assert!(text.starts_with(&start), "{text}");

    let first_member = format!(r#""members":[{{"id":"{ana}","first_name":"Ana","#);
    assert!(text.contains(&first_member), "{text}");

    // Members carry their details; the archived ones are listed apart.
    let members = value["members"].as_array().unwrap();
    assert_eq!(members[0]["id"], json!(ana.to_string()));
    assert_eq!(members[2]["id"], json!(carol.to_string()));
    assert_eq!(value["archived"], json!([carol.to_string()]));
    assert_eq!(members[0].get("archived"), None);
    assert_eq!(
        members[0]["accounts"],
        json!([
            {"details": {"iban": "RO49AAAA1B31007593840000"}, "name": "ING"},
            {"details": {"username": "@ana"}, "name": "Revolut"},
        ])
    );
    assert_eq!(members[0]["phone"], json!("+40712345678"));

    // Entries carry their identifier; amounts are minor units plus a code.
    let bill_id = group.expenses().next().unwrap().id();
    let bill = &value["expenses"][0];

    assert_eq!(bill["id"], json!(bill_id.to_string()));
    assert_eq!(
        bill["amount"],
        json!({"currency": "EUR", "minor_units": 1950})
    );
    assert_eq!(bill["date"], json!("2026-09-23"));
    assert_eq!(bill["time"], json!("20:30"));
    assert_eq!(
        bill["tip"],
        json!({"value": {"percentage": 1250}, "distribution": "equal"})
    );
    assert_eq!(
        bill["payers"],
        json!({"equal": [value["members"][1]["id"]]})
    );
    assert_eq!(
        bill["split"]["itemised"][1]["split"]["parts"][1][1],
        json!(150)
    );

    // A quantity is its decimal text, left out at one; a discount is its
    // value and its scope, left out without one; a line total, before the
    // discount or after it, is derived, so never written.
    let items = &bill["split"]["itemised"];
    assert_eq!(items[1]["quantity"], json!("1.5"));
    assert_eq!(items[0].get("quantity"), None);
    assert_eq!(
        items[1]["discount"],
        json!({"value": {"fixed": {"minor_units": 100, "currency": "EUR"}}, "scope": "unit"})
    );
    assert_eq!(items[0].get("discount"), None);

    let wine = r#""quantity":"1.5","discount":{"value":{"fixed":{"minor_units":100,"currency":"EUR"}},"scope":"unit"}}"#;
    assert!(text.contains(wine), "{text}");
    assert_eq!(items[1].get("line_total_before_discount"), None);
    assert_eq!(items[1].get("line_total"), None);
    assert_eq!(bill.get("total"), None);

    let tram = &value["expenses"][1];
    assert_eq!(tram["exchange_rate"], json!("0.2011"));
    assert_eq!(tram["split"]["whole"]["percentages"][0][1], json!(5000));
    assert_eq!(value["transfers"][0]["note"], json!("Wine"));

    // The built-in category is not written, and neither is an expense's
    // category when it is the built-in one.
    let food = group
        .categories()
        .find(|category| "Food" == category.name())
        .unwrap()
        .id();
    assert_eq!(
        value["categories"],
        json!([{"id": food.to_string(), "name": "Food"}])
    );
    assert_eq!(bill["category"], json!(food.to_string()));
    assert_eq!(tram.get("category"), None);

    // Neither is a tip when it is the default, no tip at all.
    assert_eq!(tram.get("tip"), None);
}

/// Account details are stored in clear text, for the app's secure storage,
/// and a log that printed a member would hold them: the saved form holds
/// them in full, and `Debug` holds none of them.
#[test]
fn account_details_serialise_in_clear_text_and_stay_out_of_debug_output() {
    let Trip { group, ana, .. } = trip();
    let text = serde_json::to_string(&group).unwrap();

    assert!(text.contains("RO49AAAA1B31007593840000"));
    assert!(text.contains("@ana"));

    let debug = format!("{:?}", group.member(ana).unwrap());
    assert_eq!(debug, format!("Member {{ id: {ana:?}, .. }}"));
}

/// Value types serialise on their own in the same shapes as inside a
/// group.
#[test]
fn value_types_serialise_on_their_own() {
    assert_eq!(
        serde_json::to_value(eur("12.34")).unwrap(),
        json!({"minor_units": 1234, "currency": "EUR"})
    );
    assert_eq!(
        serde_json::to_value(Percentage::parse("33.33").unwrap()).unwrap(),
        json!(3333)
    );
    assert_eq!(
        serde_json::from_value::<Parts>(json!(50)).unwrap(),
        Parts::parse("0.5").unwrap()
    );
    assert!(serde_json::from_value::<Parts>(json!(0)).is_err());
    assert!(serde_json::from_value::<CurrencyCode>(json!("XYZ")).is_err());
    assert!(serde_json::from_value::<CalendarDate>(json!("2026-02-30")).is_err());
    assert_eq!(
        serde_json::from_value::<TimeOfDay>(json!("07:05")).unwrap(),
        TimeOfDay::new(7, 5).unwrap()
    );
    assert!(serde_json::from_value::<ExchangeRate>(json!("0")).is_err());
    assert_eq!(
        serde_json::to_value(Discount::percentage(Percentage::parse("10").unwrap())).unwrap(),
        json!({"value": {"percentage": 1000}, "scope": "line"})
    );
    assert_eq!(
        serde_json::from_value::<Discount>(json!({"value": {"percentage": 1000}})).unwrap(),
        Discount::percentage(Percentage::parse("10").unwrap())
    );
}
