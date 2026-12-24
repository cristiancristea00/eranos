//! What the plan decides of an object: what a call takes can be made and
//! changed, what a getter lends converts and copies, and what the plan does
//! not name is not written. A type written otherwise would let C change an
//! answer, or hold a reference it cannot copy.

use quote::quote;

use super::*;
use crate::capi::tests::{CALLS, RECORDS};

/// A record that only comes back is read-only: a getter of every field, then
/// the methods its template adds, and no constructor or setter.
#[test]
fn an_answered_record_has_no_constructor_or_setter() {
    let named = named();
    let summary = &named["EranosSummary"];

    assert!(summary.to_string().contains("# [diplomat :: opaque]"));
    assert_eq!(
        names(&methods(summary)),
        [
            "balances",
            "currency",
            "total",
            "member",
            "category_total",
            "member_category_total"
        ]
    );
}

/// A list a call takes is mutable, with `create` and `push`; one that only
/// comes back is not.
#[test]
fn a_taken_list_is_mutable_and_an_answered_one_is_not() {
    let named = named();
    let items = &named["EranosExpenseItemList"];

    assert!(items.to_string().contains("# [diplomat :: opaque_mut]"));
    assert_eq!(
        names(&methods(items)),
        ["create", "push", "copy", "len", "is_empty", "get"]
    );

    let expenses = &named["EranosExpenseList"];
    assert!(expenses.to_string().contains("# [diplomat :: opaque]"));
    assert_eq!(names(&methods(expenses)), ["len", "is_empty", "get"]);
}

/// A type that a getter lends converts from a reference to the core's value
/// and has `copy`, which the C layer calls to give its callers an object of
/// their own: absent for an absent one where a getter may lend none, and
/// always an object where none does. A type that only a call answers has
/// neither, and a list lends its records.
#[test]
fn a_lent_type_converts_and_copies_and_an_answered_one_does_not() {
    let named = named();
    let converts = |name: &str| {
        named[name]
            .to_string()
            .contains("# [diplomat :: transparent_convert]")
    };
    let items = methods(&named["EranosExpenseItemList"]);

    assert!(converts("EranosExpenseItemList"));
    assert!(converts("EranosCost"));
    assert!(!converts("EranosExpenseList"));
    assert!(!converts("EranosSummary"));

    assert_written(
        &items,
        &[
            quote! {
                #[must_use]
                pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
                    Some(Box::new(Self(object?.0.clone())))
                }
            },
            quote! {
                #[must_use]
                pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosExpenseItem> {
                    self.0.get(index).map(EranosExpenseItem::transparent_convert)
                }
            },
        ],
    );
    assert_written(
        &methods(&named["EranosCost"]),
        &[quote! {
            #[must_use]
            pub fn copy(object: &Self) -> Box<Self> {
                Box::new(Self(object.0.clone()))
            }
        }],
    );
}

/// The object of a value that is `Copy` is `Copy` too, and copies the value
/// without a `clone`; Clippy refuses either of the other two in the bridge.
#[test]
fn a_copied_value_has_an_object_that_is_copied() {
    let named = named();
    let derives = |name: &str| {
        named[name]
            .to_string()
            .contains("# [derive (Debug , Clone , Copy)]")
    };

    assert!(derives("EranosTipRule"));
    assert!(!derives("EranosExpense"));

    assert_written(
        &methods(&named["EranosTipRule"]),
        &[quote! {
            #[must_use]
            pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
                Some(Box::new(Self(object?.0)))
            }
        }],
    );
}

/// `items` writes what a plan names alone, and refuses a record or an enum
/// of a type the bridge cannot carry, an enum's optional field, or a variant
/// named after a record the library parses that does not hold its fields,
/// even when a plan names it without having read it.
#[test]
fn items_write_what_the_plan_names_and_refuse_what_they_cannot_carry() {
    let core = Core::parse(&sources()).unwrap();
    assert!(items(&core, &Plan::default()).unwrap().is_empty());

    let broken = Core::parse(&[
        "
        /// A record.
        #[mirrored]
        pub struct Record {
            /// A float.
            pub value: f64,
        }

        /// An enum.
        #[mirrored]
        pub enum Choice {
            /// One.
            One {
                /// A float.
                value: f64,
            },
        }

        /// An optional one.
        #[mirrored]
        pub enum Optional {
            /// One.
            One {
                /// Some text.
                value: Option<String>,
            },
        }

        /// An IBAN.
        #[mirrored]
        pub struct Iban {
            /// The IBAN.
            pub iban: String,
            /// The country code.
            pub country_code: String,
        }

        /// An account named after the IBAN without its country code.
        #[mirrored]
        pub enum Account {
            /// A bank account.
            Iban {
                /// The IBAN.
                iban: String,
            },
        }
        "
        .to_owned(),
        CALLS.to_owned(),
    ])
    .unwrap();

    for name in ["Record", "Choice", "Optional", "Account"] {
        let plan = Plan {
            objects: [(name.to_owned(), true)].into(),
            ..Plan::default()
        };
        assert!(items(&broken, &plan).is_err(), "{name}");
    }

    assert!(RECORDS.contains("pub struct Handle"));
}
