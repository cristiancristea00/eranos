//! The values that are text: identifiers, and contact and account details.
//! One kept in another form than the library's, or let through though the
//! library refuses it, would reach a group that then refuses the entry.

use std::assert_matches;

use super::*;
use crate::{ContactFailure, IdFailure, PaymentAccountFailure};

/// A text the identifier rules refuse, and the failure that names why.
struct IdentifierRefusal {
    text: String,
    failure: IdFailure,
}

/// An app would give an entry an identifier the library refuses, change
/// its text, or not learn which rule the text broke.
#[test]
fn identifiers_parse_as_the_library_reads_them() {
    // Kept as it is, case and inner spaces included.
    for text in ["-food", "!a", "zz", "Lisboa · 2026", &"é".repeat(32)] {
        assert_eq!(identifier_parse(text), Ok(text.to_owned()), "{text}");
    }

    // Each refusal names the first rule the text breaks.
    for IdentifierRefusal { text, failure } in [
        IdentifierRefusal {
            text: String::new(),
            failure: IdFailure::Empty,
        },
        IdentifierRefusal {
            text: "x".repeat(65),
            failure: IdFailure::TooLong,
        },
        IdentifierRefusal {
            text: "a\tb".to_owned(),
            failure: IdFailure::ControlCharacter,
        },
        IdentifierRefusal {
            text: " x".to_owned(),
            failure: IdFailure::SurroundingWhitespace,
        },
    ] {
        assert_matches!(
            identifier_parse(&text),
            Err(EranosError::Id { failure: refused, .. }) if refused == failure,
            "{text:?}"
        );
    }
}

/// An app that asked for a new identifier would get one that the rules
/// refuse, that is not a UUID v7's text, or that another request also got.
#[test]
fn generated_identifiers_are_distinct_and_valid() {
    let (first, second) = (identifier_generate(), identifier_generate());

    // Distinct, and in the order they were generated.
    assert!(first < second, "{first} and {second}");

    for generated in [first, second] {
        assert_eq!(identifier_parse(&generated), Ok(generated.clone()));

        // A UUID v7, as lowercase hyphenated text.
        assert_eq!(generated.len(), 36);
        assert_eq!(generated.chars().nth(14), Some('7'));
        assert_eq!(generated.to_lowercase(), generated);
    }
}

/// An app that left an expense in the built-in category would name another
/// category than the one every group has, or one the identifier rules
/// refuse.
#[test]
fn the_built_in_category_is_named_by_the_nil_uuid() {
    let uncategorised = category_id_uncategorised();
    assert_eq!(uncategorised, "00000000-0000-0000-0000-000000000000");
    assert_eq!(
        identifier_parse(&uncategorised),
        Ok(uncategorised.to_string())
    );
}

/// Contact and account details would be kept in another form than the
/// library's, or one the library refuses would come back as a value.
#[test]
fn contact_and_account_details_parse_as_the_library_does() {
    assert_eq!(
        email_parse(" ana@example.com ").as_deref(),
        Ok("ana@example.com")
    );
    assert_matches!(
        email_parse("ana"),
        Err(EranosError::Contact {
            failure: ContactFailure::InvalidEmail,
            ..
        })
    );

    assert_eq!(
        phone_number_parse("+40 712 345 678"),
        Ok(PhoneNumber {
            e164: "+40712345678".into(),
            international: "+40 712 345 678".into(),
        })
    );
    assert_matches!(
        phone_number_parse("0712345678"),
        Err(EranosError::Contact {
            failure: ContactFailure::InvalidPhoneNumber,
            ..
        })
    );

    assert_eq!(
        iban_parse("ro49 aaaa 1b31 0075 9384 0000"),
        Ok(Iban {
            iban: "RO49AAAA1B31007593840000".into(),
            country_code: "RO".into(),
        })
    );

    for refused in [iban_parse("RO49AAAA1B31007593840001"), iban_parse("RO49")] {
        assert_matches!(
            refused,
            Err(EranosError::PaymentAccount {
                failure: PaymentAccountFailure::InvalidIban { .. },
                ..
            })
        );
    }

    assert_eq!(username_parse(" ana.pays ").as_deref(), Ok("ana.pays"));
    assert_matches!(
        username_parse(" "),
        Err(EranosError::PaymentAccount {
            failure: PaymentAccountFailure::EmptyUsername,
            ..
        })
    );
}
