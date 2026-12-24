//! `SavedExpenseGroup`, through which an app learns why a file does not load.
//! A newer format reported as damage, a refusal without its typed error, or a
//! key read twice or as another type would leave the app with the wrong
//! message, or with a value of no meaning.

use eranos::error::ExpenseGroupError;
use eranos::{MemberId, SavedExpenseGroup};
use serde_json::{Value, json};

use crate::{Trip, json_of, trip};

/// An app that loads through `SavedExpenseGroup` must learn why the group
/// refused a file, or it could not tell a file from a newer release from a
/// damaged one.
#[test]
fn a_saved_group_names_why_the_group_refuses_it() {
    let Trip { group, ana, .. } = trip();
    let load = |change: &dyn Fn(&mut Value)| {
        let mut value = json_of(&group);
        change(&mut value);

        serde_json::from_value::<SavedExpenseGroup>(value)
            .unwrap()
            .into_expense_group()
            .map(|loaded| json_of(&loaded))
    };

    // A file this version wrote loads unchanged.
    assert_eq!(load(&|_| ()), Ok(json_of(&group)));

    // A newer format and an older one, each named in the error.
    assert_eq!(
        load(&|value| value["format"] = json!(5)),
        Err(ExpenseGroupError::UnsupportedFormat { format: 5 })
    );
    assert_eq!(
        load(&|value| value["format"] = json!(2)),
        Err(ExpenseGroupError::UnsupportedFormat { format: 2 })
    );

    // A newer file of a shape this version does not know still names its
    // format: the reader stops at the key, wherever it stands, and reads
    // nothing else.
    let unknown_shape = serde_json::from_value::<SavedExpenseGroup>(json!({
        "entries": {"shape": "of a later release"},
        "format": 5,
        "members": "none of this is read",
    }))
    .unwrap()
    .into_expense_group();
    assert_eq!(
        unknown_shape.map(|loaded| json_of(&loaded)),
        Err(ExpenseGroupError::UnsupportedFormat { format: 5 })
    );

    // A key this version does not know is skipped, so a file of this format
    // written by a later release loads.
    assert_eq!(
        load(&|value| value["future"] = json!({"any": "shape"})),
        Ok(json_of(&group))
    );

    // A key the file repeats, or a key it lacks, is a damaged file.
    let read = |text: &str| {
        serde_json::from_str::<SavedExpenseGroup>(text)
            .map(|_| ())
            .unwrap_err()
            .to_string()
    };
    let text = serde_json::to_string(&group).unwrap();
    let repeated = read(&text.replacen(r#""format":4,"#, r#""format":4,"format":4,"#, 1));

    assert!(repeated.contains("duplicate field `format`"), "{repeated}");

    let without_format = read(&text.replacen(r#""format":4,"#, "", 1));
    assert!(
        without_format.contains("missing field `format`"),
        "{without_format}"
    );

    let without_id = read(&text.replacen(&format!(r#""id":"{}","#, group.id()), "", 1));
    assert!(without_id.contains("missing field `id`"), "{without_id}");

    let without_name = read(&text.replacen(r#""name":"Lisbon","#, "", 1));
    assert!(
        without_name.contains("missing field `name`"),
        "{without_name}"
    );

    let without_currency = read(&text.replacen(r#""currency":"EUR","#, "", 1));
    assert!(
        without_currency.contains("missing field `currency`"),
        "{without_currency}"
    );

    // A blank group name, and two members with one ID.
    assert_eq!(
        load(&|value| value["name"] = json!("  ")),
        Err(ExpenseGroupError::EmptyName)
    );
    assert_eq!(
        load(&|value| value["members"][1]["id"] = value["members"][0]["id"].clone()),
        Err(ExpenseGroupError::DuplicateMember(ana))
    );

    // An expense, and a transfer, that convert out of the range of an amount.
    let huge = json!({"minor_units": i64::MAX, "currency": "USD"});
    let bill = json!({
        "id": "zz", "name": "Yacht", "amount": huge, "payers": {"equal": [ana]},
        "split": {"whole": {"equal": [ana]}}, "date": "2026-09-23", "exchange_rate": "2",
    });

    assert_eq!(
        load(&|value| value["expenses"].as_array_mut().unwrap().push(bill.clone())),
        Err(ExpenseGroupError::Overflow)
    );
    assert_eq!(
        load(&|value| {
            value["transfers"][0]["amount"] = huge.clone();
            value["transfers"][0]["exchange_rate"] = json!("2");
        }),
        Err(ExpenseGroupError::Overflow)
    );

    // Someone archived who is not a member.
    let stranger = MemberId::new("stranger").unwrap();
    assert_eq!(
        load(&|value| value["archived"] = json!([stranger.to_string()])),
        Err(ExpenseGroupError::UnknownMember(stranger))
    );

    // An entry that could never have been built fails the read itself.
    let mut typo = json_of(&group);
    typo["members"][0]["accounts"][0]["details"]["iban"] = json!("RO49AAAA1B31007593840001");

    assert!(serde_json::from_value::<SavedExpenseGroup>(typo).is_err());
}

/// A key of a saved group and a value of its type.
struct SavedKey {
    name: &'static str,
    value: &'static str,
}

/// A file that repeats a key, holds a value of another type under one, or
/// breaks off inside a value the reader skips is damaged: read on, it would
/// keep one of two values, or a value of no meaning, without a word.
#[test]
fn every_key_of_a_saved_group_is_read_once_and_checked() {
    let read = |text: &str| {
        serde_json::from_str::<SavedExpenseGroup>(text)
            .map(|_| ())
            .unwrap_err()
            .to_string()
    };
    let keys = [
        SavedKey {
            name: "id",
            value: r#""lisbon""#,
        },
        SavedKey {
            name: "name",
            value: r#""Lisbon""#,
        },
        SavedKey {
            name: "currency",
            value: r#""EUR""#,
        },
        SavedKey {
            name: "note",
            value: r#""Trip""#,
        },
        SavedKey {
            name: "language",
            value: r#""pt-PT""#,
        },
        SavedKey {
            name: "members",
            value: "[]",
        },
        SavedKey {
            name: "archived",
            value: "[]",
        },
        SavedKey {
            name: "categories",
            value: "[]",
        },
        SavedKey {
            name: "expenses",
            value: "[]",
        },
        SavedKey {
            name: "transfers",
            value: "[]",
        },
    ];

    for SavedKey { name, value } in keys {
        // A key given twice.
        let repeated = read(&format!(
            r#"{{"format":4,"{name}":{value},"{name}":{value}}}"#
        ));
        assert!(
            repeated.contains(&format!("duplicate field `{name}`")),
            "{repeated}"
        );

        // A value of another type.
        let mistyped = read(&format!(r#"{{"format":4,"{name}":true}}"#));
        assert!(mistyped.contains("invalid type"), "{mistyped}");
    }

    // A key the reader skips, whose value breaks off, and a key that is not
    // text.
    let broken = read(r#"{"format":4,"future":}"#);
    assert!(broken.contains("expected value"), "{broken}");

    let numbered = read(r#"{"format":4,1:2}"#);
    assert!(numbered.contains("key must be a string"), "{numbered}");

    // A format that is not a number.
    let worded = read(r#"{"format":"4"}"#);
    assert!(worded.contains("invalid type"), "{worded}");

    // A newer format, whose other keys are skipped unread, unless the file
    // breaks off among them.
    let newer = serde_json::from_str::<SavedExpenseGroup>(r#"{"format":5,"members":"later"}"#)
        .unwrap()
        .into_expense_group()
        .map(|loaded| loaded.id());
    assert_eq!(
        newer,
        Err(ExpenseGroupError::UnsupportedFormat { format: 5 })
    );

    let cut = read(r#"{"format":5,"members":}"#);
    assert!(cut.contains("expected value"), "{cut}");

    // A file that is not an object at all.
    let listed = read("[]");
    assert!(listed.contains("expected a saved group"), "{listed}");
}
