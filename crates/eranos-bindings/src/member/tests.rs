//! Members, their contact details and accounts, and categories cross the
//! bindings as records. A record converted back and forth would change a
//! detail, a detail the library refuses would reach it, the text the library
//! derives from a detail would come back other than the library writes it
//! or go in other than the library would write it, and an entry to add would
//! lose the identifier its app gives it.

use eranos::MemberId;

use super::*;
use crate::{
    CategoryFailure, ContactFailure, IbanReason, IdFailure, MemberFailure, MismatchedField,
    PaymentAccountFailure, identifier_generate,
};

/// A record the library refuses, beside a check of how it refuses it.
struct Refusal {
    record: Member,
    is_expected: fn(&EranosError) -> bool,
}

fn iban_account() -> PaymentAccount {
    PaymentAccount {
        name: "Main account".into(),
        details: PaymentAccountDetails::Iban {
            iban: "RO49AAAA1B31007593840000".into(),
            country_code: "RO".into(),
        },
    }
}

/// Ana's phone number, as the library writes it.
fn ana_phone() -> PhoneNumber {
    PhoneNumber {
        e164: "+40712345678".into(),
        international: "+40 712 345 678".into(),
    }
}

/// Ana with every detail, as the group holds them.
fn ana() -> Member {
    Member {
        id: identifier_generate().into(),
        first_name: "Ana".into(),
        last_name: Some("Popescu".into()),
        email: Some("ana@example.com".into()),
        phone: Some(ana_phone()),
        accounts: vec![
            iban_account(),
            PaymentAccount {
                name: "Payment app".into(),
                details: PaymentAccountDetails::Username {
                    username: "ana.pays".into(),
                },
            },
        ],
    }
}

/// Bob with a first name only.
fn bob() -> Member {
    Member {
        id: identifier_generate().into(),
        first_name: "Bob".into(),
        last_name: None,
        email: None,
        phone: None,
        accounts: Vec::new(),
    }
}

fn with_account(details: PaymentAccountDetails, name: &str) -> Member {
    Member {
        accounts: vec![PaymentAccount {
            name: name.into(),
            details,
        }],
        ..ana()
    }
}

/// Members with one account detail the library refuses.
fn refused_accounts() -> [Refusal; 4] {
    [
        Refusal {
            record: with_account(
                PaymentAccountDetails::Iban {
                    iban: "RO49AAAA1B31007593840001".into(),
                    country_code: "RO".into(),
                },
                "Main account",
            ),
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::PaymentAccount {
                        failure: PaymentAccountFailure::InvalidIban {
                            reason: IbanReason::InvalidChecksum,
                        },
                        ..
                    }
                )
            },
        },
        Refusal {
            record: with_account(
                PaymentAccountDetails::Iban {
                    iban: "RO49AAAA1B31007593840000".into(),
                    country_code: "DE".into(),
                },
                "Main account",
            ),
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::MismatchedRecord {
                        field: MismatchedField::IbanCountryCode,
                        ..
                    }
                )
            },
        },
        Refusal {
            record: with_account(
                PaymentAccountDetails::Username {
                    username: " ".into(),
                },
                "Payment app",
            ),
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::PaymentAccount {
                        failure: PaymentAccountFailure::EmptyUsername,
                        ..
                    }
                )
            },
        },
        Refusal {
            record: with_account(iban_account().details, " "),
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::PaymentAccount {
                        failure: PaymentAccountFailure::EmptyName,
                        ..
                    }
                )
            },
        },
    ]
}

/// Members with one contact detail or name the library refuses.
fn refused_contacts() -> [Refusal; 4] {
    [
        Refusal {
            record: Member {
                email: Some("ana at example.com".into()),
                ..ana()
            },
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::Contact {
                        failure: ContactFailure::InvalidEmail,
                        ..
                    }
                )
            },
        },
        Refusal {
            record: Member {
                phone: Some(PhoneNumber {
                    e164: "0712345678".into(),
                    international: "0712345678".into(),
                }),
                ..ana()
            },
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::Contact {
                        failure: ContactFailure::InvalidPhoneNumber,
                        ..
                    }
                )
            },
        },
        Refusal {
            record: Member {
                phone: Some(PhoneNumber {
                    international: "+40712345678".into(),
                    ..ana_phone()
                }),
                ..ana()
            },
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::MismatchedRecord {
                        field: MismatchedField::PhoneInternational,
                        ..
                    }
                )
            },
        },
        Refusal {
            record: Member {
                first_name: " ".into(),
                ..ana()
            },
            is_expected: |error| {
                matches!(
                    error,
                    EranosError::Member {
                        failure: MemberFailure::EmptyFirstName,
                        ..
                    }
                )
            },
        },
    ]
}

/// A member added through the bindings would reach the library with a
/// detail changed or dropped, or come back without their identifier; the
/// details come back in the form the group holds them, with the text the
/// library derives from them.
#[test]
fn a_member_to_add_converts_both_ways() {
    for record in [ana(), bob()] {
        assert_eq!(Member::from_library(&record.to_new().unwrap()), record);
    }
    // The values are parsed as the library parses them; the derived text is
    // what it writes for them.
    let entered = Member {
        email: Some(" ana@example.com ".into()),
        phone: Some(PhoneNumber {
            e164: "+40 712 345 678".into(),
            ..ana_phone()
        }),
        accounts: vec![PaymentAccount {
            name: " Main account ".into(),
            details: PaymentAccountDetails::Iban {
                iban: "ro49 aaaa 1b31 0075 9384 0000".into(),
                country_code: "RO".into(),
            },
        }],
        ..ana()
    };
    let held = Member::from_library(&entered.to_new().unwrap());
    assert_eq!(held.accounts, [iban_account()]);
    assert_eq!(held.email, ana().email);
    assert_eq!(held.phone, ana().phone);
}

/// A member with a detail the library refuses would reach the group, as an
/// entry to add or as a replacement.
#[test]
fn a_member_refuses_every_detail_that_does_not_convert() {
    let stored = ana().to_new().unwrap();
    for refusal in refused_accounts().into_iter().chain(refused_contacts()) {
        let errors = [
            refusal.record.to_new().unwrap_err(),
            refusal.record.replacing(&stored).unwrap_err(),
        ];
        for error in errors {
            assert!((refusal.is_expected)(&error), "{error:?}");
        }
    }
}

/// A member to add would lose the identifier their app gives them, its own
/// or a generated one, or take one the rules refuse.
#[test]
fn a_member_to_add_keeps_the_identifier_they_carry() {
    let id = MemberId::new("!a").unwrap();
    let named = Member {
        id: id.to_string().into(),
        ..ana()
    };
    let member = named.to_new().unwrap();
    assert_eq!(member.id(), id);
    assert_eq!(Member::from_library(&member), named);
    let generated = ana();
    assert_eq!(generated.to_new().unwrap().id().as_str(), &*generated.id);
    let padded = Member {
        id: " x".into(),
        ..ana()
    };
    assert!(matches!(
        padded.to_new(),
        Err(EranosError::Id {
            failure: IdFailure::SurroundingWhitespace,
            ..
        })
    ));
}

/// A replacement would lose the stored member's identifier, or keep a
/// detail of the stored member that the record changes or clears.
#[test]
fn a_replacement_keeps_the_identifier_and_takes_every_detail() {
    let stored = ana().to_new().unwrap();
    for record in [bob(), ana()] {
        let replacement = record.replacing(&stored).unwrap();
        assert_eq!(
            Member::from_library(&replacement),
            Member {
                id: stored.id().to_string().into(),
                ..record
            }
        );
    }
}

/// A member to add or a replacement whose last name is absent or blank
/// would read back with an empty last name instead of none, a replacement
/// would keep the stored one, or a last name would keep stray whitespace.
#[test]
fn an_absent_or_blank_last_name_reads_back_absent() {
    let stored = ana().to_new().unwrap();
    for last_name in [None, Some(" ".into())] {
        let record = Member { last_name, ..ana() };
        let added = Member::from_library(&record.to_new().unwrap());
        assert_eq!(added.last_name, None);
        let replaced = Member::from_library(&record.replacing(&stored).unwrap());
        assert_eq!(replaced.last_name, None);
    }
    let padded = Member {
        last_name: Some(" Popescu ".into()),
        ..bob()
    };
    let added = Member::from_library(&padded.to_new().unwrap());
    assert_eq!(added.last_name.as_deref(), Some("Popescu"));
}

/// A category would lose the identifier its app gives it, reach the group
/// with an identifier the rules refuse or a blank name, or, renamed, keep
/// another identifier.
#[test]
fn a_category_converts_and_keeps_its_identifier_when_renamed() {
    let food = Category {
        id: identifier_generate().into(),
        name: "Food".into(),
    };
    let stored = food.to_new().unwrap();
    let id = stored.id().to_string();
    assert_eq!(Category::from_library(&stored), food);
    let renamed = Category {
        id: id.clone().into(),
        name: "Groceries".into(),
    };
    assert_eq!(
        renamed
            .replacing(&stored)
            .map(|category| Category::from_library(&category)),
        Ok(renamed.clone())
    );
    // A category to add under an identifier keeps it.
    assert_eq!(
        renamed
            .to_new()
            .map(|category| Category::from_library(&category)),
        Ok(renamed.clone())
    );
    let padded = Category {
        id: " x".into(),
        ..renamed
    };
    assert!(matches!(
        padded.to_new(),
        Err(EranosError::Id {
            failure: IdFailure::SurroundingWhitespace,
            ..
        })
    ));
    let blank = Category {
        id: identifier_generate().into(),
        name: " ".into(),
    };
    let blank_rename = Category {
        id: id.into(),
        ..blank.clone()
    };
    for error in [
        blank.to_new().unwrap_err(),
        blank_rename.replacing(&stored).unwrap_err(),
    ] {
        assert!(
            matches!(
                error,
                EranosError::Category {
                    failure: CategoryFailure::EmptyName,
                    ..
                }
            ),
            "{error:?}"
        );
    }
}
