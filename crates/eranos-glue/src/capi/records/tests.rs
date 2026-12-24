//! The bridge's records, lists, and enums, method by method. A getter that
//! handed out a borrowed value, a setter a record a call cannot take, a
//! constructor that asked for an optional field, or a `const` that clippy
//! does not ask for would build a C API other than the one the C and C++
//! packages call, or a bridge the gates refuse.

mod enums;
mod parsed_values;
mod plan;
mod taken;

use std::collections::BTreeMap;

use proc_macro2::TokenStream;
use syn::{ImplItem, Item};

use super::*;
use crate::capi::tests::sources;

/// The fixture's items, by name.
fn named() -> BTreeMap<String, TokenStream> {
    let core = Core::parse(&sources()).unwrap();

    items(&core, &Plan::of(&core).unwrap())
        .unwrap()
        .into_iter()
        .map(|named| (named.name, named.tokens))
        .collect()
}

/// The items of `tokens`, parsed.
fn parsed(tokens: &TokenStream) -> Vec<Item> {
    syn::parse2::<syn::File>(tokens.clone()).unwrap().items
}

/// A method of an `impl`, as it prints.
struct Method {
    /// Its code without its documentation.
    code: String,
    /// Its documentation, its paragraphs a blank line apart.
    docs: String,
    name: String,
}

/// The methods of the `impl` among `tokens`, in order.
fn methods(tokens: &TokenStream) -> Vec<Method> {
    parsed(tokens)
        .iter()
        .filter_map(|item| {
            if let Item::Impl(implementation) = item {
                Some(implementation.items.clone())
            } else {
                None
            }
        })
        .flatten()
        .map(|member| {
            let ImplItem::Fn(mut function) = member else {
                panic!("methods alone");
            };
            let docs = crate::docs::Docs::lines(&function.attrs)
                .unwrap()
                .join("\n\n");

            function
                .attrs
                .retain(|attribute| !attribute.path().is_ident("doc"));

            Method {
                code: function.to_token_stream().to_string(),
                docs,
                name: function.sig.ident.to_string(),
            }
        })
        .collect()
}

/// The code of `method` among `methods`.
fn code<'methods>(methods: &'methods [Method], method: &str) -> &'methods str {
    &methods
        .iter()
        .find(|found| found.name == method)
        .unwrap_or_else(|| panic!("no method {method}"))
        .code
}

/// The documentation of `method` among `methods`.
fn docs<'methods>(methods: &'methods [Method], method: &str) -> &'methods str {
    &methods
        .iter()
        .find(|found| found.name == method)
        .unwrap_or_else(|| panic!("no method {method}"))
        .docs
}

/// Asserts that every method of `expected` is among `methods`, written as it
/// is there.
fn assert_written(methods: &[Method], expected: &[TokenStream]) {
    for method in expected {
        let function: syn::ImplItemFn = syn::parse2(method.clone()).unwrap();
        assert_eq!(
            code(methods, &function.sig.ident.to_string()),
            function.to_token_stream().to_string()
        );
    }
}

/// The names of `methods`, in order.
fn names(methods: &[Method]) -> Vec<&str> {
    methods.iter().map(|method| method.name.as_str()).collect()
}
