//! The enums of the bridge, with data and without. A constructor missing for
//! a variant, a getter that answered in a variant without its field, or one
//! name for two types would let C read a value the core does not hold.

use quote::quote;

use super::*;

/// An enum with data has a constructor per variant, texts checked and a
/// unit variant without braces, then `kind`, then a getter per field name,
/// by name, and its extra methods last.
#[test]
fn an_enum_with_data_has_constructors_a_kind_and_getters() {
    let named = named();
    let balance = methods(&named["EranosBalance"]);

    assert_eq!(
        names(&balance),
        [
            "create_gets_back",
            "create_owes",
            "create_settled",
            "create_waiting",
            "copy",
            "kind",
            "amount",
            "count",
            "distribution",
            "note",
            "since",
            "format",
        ]
    );

    assert_written(
        &balance,
        &[
            quote! {
                pub fn create_gets_back(
                    amount: &EranosMoney,
                    note: &DiplomatStr,
                    since: EranosCalendarDate
                ) -> Result<Box<Self>, Box<EranosError>> {
                    Ok(Box::new(Self(eranos_bindings::Balance::GetsBack {
                        amount: amount.0,
                        note: crate::text(note)?.into(),
                        since: since.into()
                    })))
                }
            },
            quote! {
                #[must_use]
                pub fn create_owes(count: i32, distribution: EranosTipDistribution, amount: &EranosMoney) -> Box<Self> {
                    Box::new(Self(eranos_bindings::Balance::Owes {
                        count,
                        distribution: distribution.into(),
                        amount: amount.0
                    }))
                }
            },
            quote! {
                #[must_use]
                pub fn create_settled() -> Box<Self> {
                    Box::new(Self(eranos_bindings::Balance::Settled))
                }
            },
            quote! {
                #[must_use]
                pub const fn kind(&self) -> EranosBalanceKind {
                    match &self.0 {
                        eranos_bindings::Balance::GetsBack { .. } => EranosBalanceKind::GetsBack,
                        eranos_bindings::Balance::Owes { .. } => EranosBalanceKind::Owes,
                        eranos_bindings::Balance::Settled => EranosBalanceKind::Settled,
                        eranos_bindings::Balance::Waiting { .. } => EranosBalanceKind::Waiting
                    }
                }
            },
        ],
    );

    assert_eq!(
        docs(&balance, "kind"),
        "Which kind of `EranosBalance` it is."
    );
}

/// A getter of a field that some variants hold is absent in the others and
/// says which hold it, each variant's documentation when they document it
/// apart.
#[test]
fn a_getter_is_absent_in_the_variants_without_its_field() {
    let named = named();
    let balance = methods(&named["EranosBalance"]);

    assert_written(
        &balance,
        &[
            quote! {
                #[must_use]
                pub fn amount<'object>(&'object self) -> Option<&'object EranosMoney> {
                    match &self.0 {
                        eranos_bindings::Balance::GetsBack { amount, .. }
                        | eranos_bindings::Balance::Owes { amount, .. }
                        | eranos_bindings::Balance::Waiting { amount, .. } => Some(EranosMoney::transparent_convert(amount)),
                        eranos_bindings::Balance::Settled => None,
                    }
                }
            },
            quote! {
                #[must_use]
                pub const fn count(&self) -> Option<i32> {
                    match &self.0 {
                        eranos_bindings::Balance::Owes { count, .. } => Some(*count),
                        eranos_bindings::Balance::GetsBack { .. }
                        | eranos_bindings::Balance::Settled
                        | eranos_bindings::Balance::Waiting { .. } => None,
                    }
                }
            },
            quote! {
                #[must_use]
                pub fn distribution(&self) -> Option<EranosTipDistribution> {
                    match &self.0 {
                        eranos_bindings::Balance::Owes { distribution, .. } => Some((*distribution).into()),
                        eranos_bindings::Balance::GetsBack { .. }
                        | eranos_bindings::Balance::Settled
                        | eranos_bindings::Balance::Waiting { .. } => None,
                    }
                }
            },
            quote! {
                pub fn note(&self, write: &mut DiplomatWrite) -> Option<()> {
                    match &self.0 {
                        eranos_bindings::Balance::GetsBack { note, .. }
                        | eranos_bindings::Balance::Waiting { note, .. } => crate::write_optional(write, Some(note)),
                        eranos_bindings::Balance::Owes { .. } | eranos_bindings::Balance::Settled => None,
                    }
                }
            },
        ],
    );

    assert_eq!(
        docs(&balance, "amount"),
        "In `GetsBack`, what the member gets back; in `Owes`, what the member owes; in `Waiting`, what the member waits for. Present in the kinds `GetsBack`, `Owes`, and `Waiting` alone."
    );
    assert_eq!(
        docs(&balance, "note"),
        "A note. Present in the kinds `GetsBack` and `Waiting` alone. Writes it, if present; absent otherwise."
    );
    assert_eq!(
        docs(&balance, "since"),
        "Since when. Present in the kind `GetsBack` alone."
    );
}

/// A getter of a field that every variant holds is always there: text
/// written, an integer as it is in a constant function, a date converted,
/// and a record copied.
#[test]
fn a_getter_of_a_field_every_variant_holds_is_always_there() {
    let named = named();
    let cost = methods(&named["EranosCost"]);

    assert_written(
        &cost,
        &[
            quote! {
                #[must_use]
                pub fn amount<'object>(&'object self) -> &'object EranosMoney {
                    match &self.0 {
                        eranos_bindings::Cost::Converted { amount, .. }
                        | eranos_bindings::Cost::Local { amount, .. } => EranosMoney::transparent_convert(amount),
                    }
                }
            },
            quote! {
                #[must_use]
                pub fn date(&self) -> EranosCalendarDate {
                    match &self.0 {
                        eranos_bindings::Cost::Converted { date, .. }
                        | eranos_bindings::Cost::Local { date, .. } => (*date).into(),
                    }
                }
            },
            quote! {
                #[must_use]
                pub const fn places(&self) -> i32 {
                    match &self.0 {
                        eranos_bindings::Cost::Converted { places, .. }
                        | eranos_bindings::Cost::Local { places, .. } => *places,
                    }
                }
            },
            quote! {
                pub fn rate(&self, write: &mut DiplomatWrite) {
                    match &self.0 {
                        eranos_bindings::Cost::Converted { rate, .. }
                        | eranos_bindings::Cost::Local { rate, .. } => crate::write_text(write, rate),
                    }
                }
            },
        ],
    );

    assert_eq!(docs(&cost, "rate"), "The rate.");
}

/// A field name the variants hold with different types gives a getter per
/// variant, named after it, and the kinds are a C-like enum of the
/// variants.
#[test]
fn a_field_name_of_two_types_gives_a_getter_per_variant() {
    let named = named();
    let split = methods(&named["EranosSplit"]);

    assert_eq!(
        names(&split),
        [
            "create_amounts",
            "create_equal",
            "create_itemised",
            "copy",
            "kind",
            "amounts_shares",
            "itemised_shares",
            "members",
            "participants",
        ]
    );
    assert!(
        code(&split, "amounts_shares").contains("EranosMoneyList :: transparent_convert (shares)")
    );

    let kinds = parsed(&named["EranosBalanceKind"]);
    assert_eq!(
        kinds.first().unwrap().to_token_stream().to_string(),
        quote! {
            #[doc = "The kinds of `EranosBalance`."]
            #[derive(Debug)]
            pub enum EranosBalanceKind {
                #[doc = "The others owe the member."]
                GetsBack,
                #[doc = "The member owes the others."]
                Owes,
                #[doc = "The member owes nothing."]
                Settled,
                #[doc = "The member waits."]
                Waiting
            }
        }
        .to_string()
    );
}

/// An enum without data is a C-like enum that Diplomat converts to and from
/// the core's.
#[test]
fn an_enum_without_data_is_a_c_like_enum() {
    let named = named();
    assert_eq!(
        named["EranosTipDistribution"].to_string(),
        quote! {
            #[doc = "How a tip is shared."]
            #[derive(Debug)]
            #[diplomat::enum_convert(eranos_bindings::TipDistribution)]
            pub enum EranosTipDistribution {
                #[doc = "The same for everyone."]
                Equal,
                #[doc = "In proportion to each share."]
                Proportional
            }
        }
        .to_string()
    );
}
