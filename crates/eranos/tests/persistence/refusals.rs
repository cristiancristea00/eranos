//! Files the library must refuse. An entry it would never accept, or entries
//! that are valid one by one and contradict each other, would load into a
//! group whose balances do not add up.

use eranos::{CategoryId, ExpenseGroup};
use serde_json::{Value, json};

use crate::{Trip, json_of, trip};

/// Loading a file with an entry the library would never accept must fail,
/// or a corrupted file would produce balances that do not add up.
#[test]
fn a_tampered_file_is_refused() {
    let Trip { group, .. } = trip();
    let tamper = |change: &dyn Fn(&mut Value)| {
        let mut value = json_of(&group);
        change(&mut value);

        serde_json::from_value::<ExpenseGroup>(value)
            .map(|_| ())
            .unwrap_err()
            .to_string()
    };

    // Percentages that no longer add up to 100 %.
    let unbalanced = tamper(&|value| {
        value["expenses"][1]["split"]["whole"]["percentages"][0][1] = json!(4999);
    });

    assert!(
        unbalanced.contains("percentages add up to 9999"),
        "{unbalanced}"
    );

    // A discount larger than the price it reduces, and one above 100 %
    // saved without its scope.
    let above_price = tamper(&|value| {
        value["expenses"][0]["split"]["itemised"][1]["discount"]["value"]["fixed"]["minor_units"] =
            json!(601);
    });
    assert!(
        above_price.contains("the discount is larger than the price it reduces"),
        "{above_price}"
    );

    let above_hundred = tamper(&|value| {
        value["expenses"][0]["split"]["itemised"][0]["discount"] =
            json!({"value": {"percentage": 10_001}});
    });
    assert!(
        above_hundred.contains("a discount cannot be more than 100%"),
        "{above_hundred}"
    );

    // A discount the items no longer add up to the amount with.
    let rediscounted = tamper(&|value| {
        value["expenses"][0]["split"]["itemised"][1]["discount"]["scope"] = json!("line");
    });
    assert!(
        rediscounted.contains("the items add up to 20.00 EUR instead of 19.50 EUR"),
        "{rediscounted}"
    );

    // An expense paid by someone who is not a member.
    let stranger = "stranger";
    let unknown_payer = tamper(&|value| {
        value["expenses"][0]["payers"] = json!({"equal": [stranger]});
    });

    assert!(
        unknown_payer.contains("no member has this identifier"),
        "{unknown_payer}"
    );

    // An IBAN with a typo.
    let typo = tamper(&|value| {
        value["members"][0]["accounts"][0]["details"]["iban"] = json!("RO49AAAA1B31007593840001");
    });
    assert!(typo.contains("check digits"), "{typo}");

    // An IBAN with a digit where the bank code has letters.
    let malformed = tamper(&|value| {
        value["members"][0]["accounts"][0]["details"]["iban"] = json!("RO491AAA1B31007593840000");
    });
    assert!(malformed.contains("this country's format"), "{malformed}");

    // A language tag the apps' locale APIs throw on.
    let language = tamper(&|value| {
        value["language"] = json!("en-US-US");
    });
    assert!(language.contains("invalid language tag"), "{language}");

    // An email address with a doubled dot.
    let email = tamper(&|value| {
        value["members"][0]["email"] = json!("ana..popescu@example.com");
    });
    assert!(email.contains("invalid email address"), "{email}");

    // A phone number in a range its country does not have.
    let phone = tamper(&|value| {
        value["members"][0]["phone"] = json!("+40612345678");
    });
    assert!(phone.contains("invalid phone number"), "{phone}");

    // A blank first name, and a foreign expense that lost its rate.
    let blank_name = tamper(&|value| {
        value["members"][1]["first_name"] = json!("  ");
    });
    assert!(blank_name.contains("first name"), "{blank_name}");

    let unrated = tamper(&|value| {
        value["expenses"][1]
            .as_object_mut()
            .unwrap()
            .remove("exchange_rate");
    });
    assert!(unrated.contains("exchange rate from RON"), "{unrated}");

    // A newer format is refused instead of read with fields dropped, and an
    // older one because no earlier shape is read.
    let newer = tamper(&|value| {
        value["format"] = json!(5);
    });
    assert!(newer.contains("unsupported group format 5"), "{newer}");

    let older = tamper(&|value| {
        value["format"] = json!(2);
    });
    assert!(
        older.contains("unsupported group format 2: this version reads format 4"),
        "{older}"
    );
}

/// A file must also be refused when each entry is valid on its own but the
/// group as a whole is not, or loading would merge or drop entries.
#[test]
fn an_inconsistent_file_is_refused() {
    let Trip { group, .. } = trip();
    let tamper = |change: &dyn Fn(&mut Value)| {
        let mut value = json_of(&group);
        change(&mut value);

        serde_json::from_value::<ExpenseGroup>(value)
            .map(|_| ())
            .unwrap_err()
            .to_string()
    };

    // A group without a name.
    let nameless = tamper(&|value| value["name"] = json!("  "));

    assert!(nameless.contains("group name"), "{nameless}");

    // Two members with one ID.
    let twins = tamper(&|value| value["members"][1]["id"] = value["members"][0]["id"].clone());
    assert!(twins.contains("already exists"), "{twins}");

    // Two categories with one name, in different cases.
    let other = "other";
    let homonyms = tamper(&|value| {
        let copy = json!({"id": other, "name": "FOOD"});
        value["categories"].as_array_mut().unwrap().push(copy);
    });

    assert!(homonyms.contains("already has this name"), "{homonyms}");

    // A transfer from someone who is not a member.
    let stranger = "stranger";
    let unknown_sender = tamper(&|value| value["transfers"][0]["sender"] = json!(stranger));

    assert!(
        unknown_sender.contains("no member has this identifier"),
        "{unknown_sender}"
    );

    // The built-in category listed as if it were the group's own.
    let built_in = tamper(&|value| {
        let copy = json!({"id": CategoryId::UNCATEGORISED.to_string(), "name": "Uncategorised"});
        value["categories"].as_array_mut().unwrap().push(copy);
    });
    assert!(built_in.contains("already exists"), "{built_in}");

    // An expense listed twice.
    let repeated = tamper(&|value| {
        let copy = value["expenses"][0].clone();
        value["expenses"].as_array_mut().unwrap().push(copy);
    });
    assert!(repeated.contains("already exists"), "{repeated}");

    // Someone archived who is not a member.
    let archived_stranger = tamper(&|value| value["archived"] = json!([stranger]));
    assert!(
        archived_stranger.contains("no member has this identifier"),
        "{archived_stranger}"
    );
}
