//! The code written for the core: every call's function, its synchronous
//! and asynchronous form on the group handle, every read's form on the read
//! handle, every call's form on the write handle, and the table. A function
//! that ran another body, a form under the wrong lock, an answer left
//! unwrapped, a future that borrows what it outlives, or a table that lost
//! part of the trait would break every binding at once.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::ItemTrait;

use super::*;
use crate::docs::Docs;

/// The trait of four calls the tests write code of: an infallible read
/// without parameters, a fallible change of optional text, an infallible
/// change answering nothing, and a read whose asynchronous form is written
/// by hand.
fn trait_item() -> ItemTrait {
    syn::parse2(quote! {
        trait ExpenseGroupCalls {
            /// The group's name.
            fn name(group: &ExpenseGroup) -> String {
                group.name().to_owned()
            }
            /// Sets the language.
            fn set_language(group: &mut ExpenseGroup, language: Option<&str>) -> Result<(), EranosError> {
                group.set_language(language)
            }
            /// Sets the note.
            fn set_note(group: &mut ExpenseGroup, note: &str) {
                group.set_note(note);
            }
            /// The payments that settle every balance.
            #[async_body = bodies::settlement]
            fn settlement(group: &ExpenseGroup, strategy: SettlementStrategy) -> Result<SettlementPlan, EranosError> {
                group.settlement(strategy)
            }
        }
    })
    .unwrap()
}

/// The documentation of the call of `trait_item` with the summary
/// `summary`.
fn docs(summary: &str) -> Docs {
    let item: ItemTrait = syn::parse2(quote! {
        trait ExpenseGroupCalls {
            #[doc = #summary]
            fn call(group: &ExpenseGroup) {}
        }
    })
    .unwrap();
    let Some(syn::TraitItem::Fn(function)) = item.items.first() else {
        panic!("one call");
    };

    Docs::parse(&function.attrs, &function.sig.ident).unwrap()
}

/// The items `expand` writes for [`trait_item`]: the four calls' functions,
/// the group handle's forms, the read handle's, the write handle's, and the
/// table.
fn written() -> Vec<syn::Item> {
    let item = trait_item();
    let file: syn::File = syn::parse2(expand(&Calls::parse(&item).unwrap(), &item)).unwrap();

    file.items
}

/// `tokens` as text, for comparing the code `expand` writes.
fn text(tokens: impl ToTokens) -> String {
    tokens.to_token_stream().to_string()
}

/// Every call's function is the trait's, documented and private; every
/// call's forms on the group handle run it under the lock its group asks
/// for, wrap an infallible call's answer, move what the future outlives into
/// it, and call the hand-written body where the trait names one; a function
/// that ran another body, a form under another lock, an unwrapped answer,
/// or a future that borrows would break every binding at once.
#[test]
fn every_call_writes_its_function_and_both_forms_on_the_group_handle() {
    let items = written();
    assert_eq!(8, items.len());

    let functions: TokenStream = quote! {
        #[doc = r" The group's name."]
        fn name(group: &ExpenseGroup) -> String {
            group.name().to_owned()
        }
        #[doc = r" Sets the language."]
        fn set_language(group: &mut ExpenseGroup, language: Option<&str>) -> Result<(), EranosError> {
            group.set_language(language)
        }
        #[doc = r" Sets the note."]
        fn set_note(group: &mut ExpenseGroup, note: &str) {
            group.set_note(note);
        }
        #[doc = r" The payments that settle every balance."]
        fn settlement(group: &ExpenseGroup, strategy: SettlementStrategy) -> Result<SettlementPlan, EranosError> {
            group.settlement(strategy)
        }
    };
    assert_eq!(
        items[..4].iter().map(text).collect::<Vec<_>>(),
        syn::parse2::<syn::File>(functions)
            .unwrap()
            .items
            .iter()
            .map(text)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        text(&items[4]),
        text(syn::parse2::<syn::Item>(expected_group_handle()).unwrap())
    );
}

/// The group handle's forms of [`trait_item`]'s calls, as the test above
/// expects them.
fn expected_group_handle() -> TokenStream {
    let (name, language, note, settlement) = (
        docs("The group's name."),
        docs("Sets the language."),
        docs("Sets the note."),
        docs("The payments that settle every balance."),
    );

    let (name_doc, name_future) = (
        name.synchronous(Access::Read, true),
        name.asynchronous(true),
    );
    let (language_doc, language_future) = (
        language.synchronous(Access::Write, false),
        language.asynchronous(false),
    );
    let (note_doc, note_future) = (
        note.synchronous(Access::Write, true),
        note.asynchronous(true),
    );
    let (settlement_doc, settlement_future) = (
        settlement.synchronous(Access::Read, false),
        settlement.asynchronous(false),
    );

    let (name_unfailing_doc, note_unfailing_doc) = (name.unfailing(), note.unfailing());

    quote! {
        impl ExpenseGroupHandle {
            #[doc = #name_unfailing_doc]
            #[must_use]
            #[cfg(not(target_family = "wasm"))]
            pub fn name(&self) -> String {
                self.reading_unfailing(name)
            }
            #[doc = #name_doc]
            #[cfg(target_family = "wasm")]
            pub fn name(&self) -> ::std::result::Result<String, EranosError> {
                self.reading(|group| ::std::result::Result::Ok(name(group)))
            }
            #[doc = #name_future]
            pub fn name_async(
                &self,
                cancellation: ::std::option::Option<::std::sync::Arc<Cancellation>>,
            ) -> impl ::std::future::Future<Output = ::std::result::Result<String, EranosError>>
                   + ::std::marker::Send
                   + 'static {
                self.reading_async(cancellation, |group| ::std::result::Result::Ok(name(group)))
            }
            #[doc = #language_doc]
            pub fn set_language(&self, language: Option<&str>) -> ::std::result::Result<(), EranosError> {
                self.writing(|group| set_language(group, language))
            }
            #[doc = #language_future]
            pub fn set_language_async(
                &self,
                language: ::std::option::Option<::std::string::String>,
                cancellation: ::std::option::Option<::std::sync::Arc<Cancellation>>,
            ) -> impl ::std::future::Future<Output = ::std::result::Result<(), EranosError>>
                   + ::std::marker::Send
                   + 'static {
                self.writing_async(cancellation, move |group| set_language(group, language.as_deref()))
            }
            #[doc = #note_unfailing_doc]
            #[cfg(not(target_family = "wasm"))]
            pub fn set_note(&self, note: &str) {
                self.writing_unfailing(|group| set_note(group, note))
            }
            #[doc = #note_doc]
            #[cfg(target_family = "wasm")]
            pub fn set_note(&self, note: &str) -> ::std::result::Result<(), EranosError> {
                self.writing(|group| { set_note(group, note); ::std::result::Result::Ok(()) })
            }
            #[doc = #note_future]
            pub fn set_note_async(
                &self,
                note: ::std::string::String,
                cancellation: ::std::option::Option<::std::sync::Arc<Cancellation>>,
            ) -> impl ::std::future::Future<Output = ::std::result::Result<(), EranosError>>
                   + ::std::marker::Send
                   + 'static {
                self.writing_async(cancellation, move |group| {
                    set_note(group, &note);
                    ::std::result::Result::Ok(())
                })
            }
            #[doc = #settlement_doc]
            pub fn settlement(&self, strategy: SettlementStrategy) -> ::std::result::Result<SettlementPlan, EranosError> {
                self.reading(|group| settlement(group, strategy))
            }
            #[doc = #settlement_future]
            pub fn settlement_async(
                &self,
                strategy: SettlementStrategy,
                cancellation: ::std::option::Option<::std::sync::Arc<Cancellation>>,
            ) -> impl ::std::future::Future<Output = ::std::result::Result<SettlementPlan, EranosError>>
                   + ::std::marker::Send
                   + 'static {
                bodies::settlement(self.shared.clone(), strategy, cancellation)
            }
        }
    }
}

/// Every read's form on the read handle runs under the lock the handle
/// holds, every call's form on the write handle likewise, and the table
/// hands the whole trait to the macro it is given; a handle's form that took
/// a lock of its own, a write handle without a read's form, or a table that
/// lost part of the trait, would break every binding at once.
#[test]
fn every_read_writes_its_form_on_the_read_handle_and_the_table_hands_the_trait() {
    let (name, settlement) = (
        docs("The group's name.").reader(true),
        docs("The payments that settle every balance.").reader(false),
    );
    let (name_written, language_written, note_written, settlement_written) = (
        docs("The group's name.").writer(true),
        docs("Sets the language.").writer(false),
        docs("Sets the note.").writer(true),
        docs("The payments that settle every balance.").writer(false),
    );

    let writer: TokenStream = quote! {
        impl ExpenseGroupWriter {
            #[doc = #name_written]
            pub fn name(&self) -> ::std::result::Result<String, EranosError> {
                self.writing(|group| ::std::result::Result::Ok(name(group)))
            }
            #[doc = #language_written]
            pub fn set_language(&self, language: Option<&str>) -> ::std::result::Result<(), EranosError> {
                self.writing(|group| set_language(group, language))
            }
            #[doc = #note_written]
            pub fn set_note(&self, note: &str) -> ::std::result::Result<(), EranosError> {
                self.writing(|group| { set_note(group, note); ::std::result::Result::Ok(()) })
            }
            #[doc = #settlement_written]
            pub fn settlement(&self, strategy: SettlementStrategy) -> ::std::result::Result<SettlementPlan, EranosError> {
                self.writing(|group| settlement(group, strategy))
            }
        }
    };

    let reader: TokenStream = quote! {
        impl ExpenseGroupReader {
            #[doc = #name]
            pub fn name(&self) -> ::std::result::Result<String, EranosError> {
                self.reading(|group| ::std::result::Result::Ok(name(group)))
            }
            #[doc = #settlement]
            pub fn settlement(&self, strategy: SettlementStrategy) -> ::std::result::Result<SettlementPlan, EranosError> {
                self.reading(|group| settlement(group, strategy))
            }
        }
    };

    let item = trait_item();
    let table_doc = "Hands every group call to the macro whose path it is given, as the trait `ExpenseGroupCalls` lists \
                     them, attributes and documentation included: `expense_group_calls!(path::to::callback);` expands to \
                     `path::to::callback! { trait ExpenseGroupCalls { … } }`, from which a glue crate writes its \
                     objects' methods.";
    let table: TokenStream = quote! {
        #[doc = #table_doc]
        #[macro_export]
        macro_rules! expense_group_calls {
            ($($callback:tt)+) => {
                $($callback)+ ! { #item }
            };
        }
    };

    let items = written();

    assert_eq!(
        text(&items[5]),
        text(syn::parse2::<syn::Item>(reader).unwrap())
    );
    assert_eq!(
        text(&items[6]),
        text(syn::parse2::<syn::Item>(writer).unwrap())
    );
    assert_eq!(
        text(&items[7]),
        text(syn::parse2::<syn::Item>(table).unwrap())
    );
}
