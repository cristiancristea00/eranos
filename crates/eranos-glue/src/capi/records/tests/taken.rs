//! The records a call takes. An accessor missing or out of order, a
//! constructor that asked for an optional field, text that went in unchecked,
//! or a method that is not `const` where clippy asks for it would build a C
//! API other than the one the packages call, or a bridge the gates refuse.

use quote::quote;

use super::*;

/// A record a call takes is mutable: its constructor comes first, then a
/// getter and a setter of every field in order, and a `clear_` method of
/// every optional one; an expense has its extra methods last.
#[test]
fn a_taken_record_has_every_accessor_in_field_order() {
    let named = named();
    let expense = &named["EranosExpense"];

    assert!(expense.to_string().contains("# [diplomat :: opaque_mut]"));

    let methods = methods(expense);
    assert_eq!(
        names(&methods),
        [
            "create",
            "copy",
            "id",
            "set_id",
            "clear_id",
            "cost",
            "set_cost",
            "count",
            "set_count",
            "date",
            "set_date",
            "distribution",
            "set_distribution",
            "name",
            "set_name",
            "tip",
            "set_tip",
            "fallback",
            "set_fallback",
            "clear_fallback",
            "extra",
            "set_extra",
            "clear_extra",
            "items",
            "set_items",
            "limit",
            "set_limit",
            "clear_limit",
            "members",
            "set_members",
            "split",
            "set_split",
            "clear_split",
            "time",
            "set_time",
            "clear_time",
            "tip_amount",
            "total",
            "participants",
        ]
    );

    assert_eq!(
        docs(&methods, "create"),
        "A new `EranosExpense` from its required fields; every other field starts absent, empty, or at its default.\n\n# Errors\n\n[`EranosError`] of the kind `InvalidText` for text that is not UTF-8."
    );
    assert_eq!(
        docs(&methods, "id"),
        "The identifier. Writes it, if present; absent otherwise."
    );
    assert_eq!(docs(&methods, "set_distribution"), "Sets how it is shared.");
    assert_eq!(docs(&methods, "clear_time"), "Clears the time.");
    assert_eq!(
        docs(&methods, "set_name"),
        "Sets the name.\n\n# Errors\n\n[`EranosError`] of the kind `InvalidText` for text that is not UTF-8."
    );
}

/// A taken record's constructor takes every required field in order, text
/// checked, and starts every other at its default: an expense's tip at what
/// the core's no-tip helper returns.
#[test]
fn a_taken_records_constructor_takes_its_required_fields() {
    let named = named();
    assert_written(
        &methods(&named["EranosExpense"]),
        &[quote! {
            pub fn create(
                cost: &EranosCost,
                count: i32,
                date: EranosCalendarDate,
                distribution: EranosTipDistribution,
                name: &DiplomatStr
            ) -> Result<Box<Self>, Box<EranosError>> {
                Ok(Box::new(Self(eranos_bindings::Expense {
                    id: None,
                    cost: cost.0.clone(),
                    count,
                    date: date.into(),
                    distribution: distribution.into(),
                    name: crate::text(name)?.into(),
                    tip: eranos_bindings::tip_rule_none(),
                    fallback: None,
                    extra: None,
                    items: Vec::new(),
                    limit: None,
                    members: Vec::new(),
                    split: None,
                    time: None
                })))
            }
        }],
    );
}

/// A taken record writes its text into a `DiplomatWrite` and checks the text
/// it is given, absent text answered and cleared.
#[test]
fn a_taken_record_writes_and_checks_its_text() {
    let named = named();
    assert_written(
        &methods(&named["EranosExpense"]),
        &[
            quote! {
                pub fn id(&self, write: &mut DiplomatWrite) -> Option<()> {
                    crate::write_optional(write, self.0.id.as_deref())
                }
            },
            quote! {
                pub fn set_id(&mut self, id: &DiplomatStr) -> Result<(), Box<EranosError>> {
                    self.0.id = Some(crate::text(id)?.into());
                    Ok(())
                }
            },
            quote! {
                pub fn clear_id(&mut self) {
                    self.0.id = None;
                }
            },
            quote! {
                pub fn name(&self, write: &mut DiplomatWrite) {
                    crate::write_text(write, &self.0.name);
                }
            },
            quote! {
                pub fn set_name(&mut self, name: &DiplomatStr) -> Result<(), Box<EranosError>> {
                    self.0.name = crate::text(name)?.into();
                    Ok(())
                }
            },
        ],
    );
}

/// A taken record hands an integer over as it is, and a date, a time, or a
/// C-like enum converted, each set in a constant function where clippy asks,
/// and cleared in one when what it drops frees nothing.
#[test]
fn a_taken_record_copies_and_converts_its_values() {
    let named = named();
    assert_written(
        &methods(&named["EranosExpense"]),
        &[
            quote! {
                #[must_use]
                pub const fn count(&self) -> i32 {
                    self.0.count
                }
            },
            quote! {
                pub const fn set_count(&mut self, count: i32) {
                    self.0.count = count;
                }
            },
            quote! {
                #[must_use]
                pub fn date(&self) -> EranosCalendarDate {
                    self.0.date.into()
                }
            },
            quote! {
                pub fn set_date(&mut self, date: EranosCalendarDate) {
                    self.0.date = date.into();
                }
            },
            quote! {
                #[must_use]
                pub fn fallback(&self) -> Option<EranosTipDistribution> {
                    self.0.fallback.map(Into::into)
                }
            },
            quote! {
                pub fn set_fallback(&mut self, fallback: EranosTipDistribution) {
                    self.0.fallback = Some(fallback.into());
                }
            },
            quote! {
                pub const fn clear_fallback(&mut self) {
                    self.0.fallback = None;
                }
            },
            quote! {
                #[must_use]
                pub const fn limit(&self) -> Option<i64> {
                    self.0.limit
                }
            },
            quote! {
                pub const fn set_limit(&mut self, limit: i64) {
                    self.0.limit = Some(limit);
                }
            },
            quote! {
                pub const fn clear_limit(&mut self) {
                    self.0.limit = None;
                }
            },
            quote! {
                #[must_use]
                pub fn time(&self) -> Option<EranosTimeOfDay> {
                    self.0.time.map(Into::into)
                }
            },
            quote! {
                pub fn set_time(&mut self, time: EranosTimeOfDay) {
                    self.0.time = Some(time.into());
                }
            },
            quote! {
                pub const fn clear_time(&mut self) {
                    self.0.time = None;
                }
            },
        ],
    );
}

/// A taken record lends a record or a list it holds, and copies one it is
/// given into its own allocation where it has one; one that is `Copy` holds
/// nothing to free, so it is set and cleared in constant functions.
#[test]
fn a_taken_record_lends_its_records_and_lists_and_copies_what_it_is_given() {
    let named = named();
    assert_written(
        &methods(&named["EranosExpense"]),
        &[
            quote! {
                #[must_use]
                pub fn cost<'object>(&'object self) -> &'object EranosCost {
                    EranosCost::transparent_convert(&self.0.cost)
                }
            },
            quote! {
                pub fn set_cost(&mut self, cost: &EranosCost) {
                    self.0.cost.clone_from(&cost.0);
                }
            },
            quote! {
                #[must_use]
                pub fn items<'object>(&'object self) -> &'object EranosExpenseItemList {
                    EranosExpenseItemList::transparent_convert(&self.0.items)
                }
            },
            quote! {
                pub fn set_items(&mut self, items: &EranosExpenseItemList) {
                    self.0.items.clone_from(&items.0);
                }
            },
            quote! {
                #[must_use]
                pub fn members<'object>(&'object self) -> &'object EranosTextList {
                    EranosTextList::transparent_convert(&self.0.members)
                }
            },
            quote! {
                #[must_use]
                pub fn split<'object>(&'object self) -> Option<&'object EranosSplit> {
                    self.0.split.as_ref().map(EranosSplit::transparent_convert)
                }
            },
            quote! {
                pub fn set_split(&mut self, split: &EranosSplit) {
                    self.0.split = Some(split.0.clone());
                }
            },
            quote! {
                pub fn clear_split(&mut self) {
                    self.0.split = None;
                }
            },
            quote! {
                pub const fn set_extra(&mut self, extra: &EranosTipRule) {
                    self.0.extra = Some(extra.0);
                }
            },
            quote! {
                pub const fn clear_extra(&mut self) {
                    self.0.extra = None;
                }
            },
        ],
    );
}

/// A constructor that takes no text cannot fail and is `#[must_use]`, a
/// field with a default of its own starts at it, the no-tip rule has a
/// constructor of its own, and an item reads its line total before its
/// discount, its discount's amount, and its line total from the core.
#[test]
fn a_constructor_without_text_cannot_fail_and_a_default_holds() {
    let named = named();
    let tip = methods(&named["EranosTipRule"]);

    assert_eq!(
        names(&tip),
        [
            "create",
            "copy",
            "distribution",
            "set_distribution",
            "value",
            "set_value",
            "none"
        ]
    );

    assert_written(
        &tip,
        &[quote! {
            #[must_use]
            pub fn none() -> Box<Self> {
                Box::new(Self(eranos_bindings::tip_rule_none()))
            }
        }],
    );

    assert_eq!(
        code(&tip, "create"),
        syn::parse2::<syn::ImplItemFn>(quote! {
            #[must_use]
            pub fn create(distribution: EranosTipDistribution, value: &EranosMoney) -> Box<Self> {
                Box::new(Self(eranos_bindings::TipRule {
                    distribution: distribution.into(),
                    value: value.0
                }))
            }
        })
        .unwrap()
        .to_token_stream()
        .to_string()
    );

    let item = methods(&named["EranosExpenseItem"]);
    assert!(code(&item, "create").contains("quantity : 10000"));
    assert!(!code(&item, "create").contains("quantity : &"));

    // An item's totals come from the core, after the accessors, in the
    // library's order.
    let item_names = names(&item);
    assert_eq!(
        item_names.get(item_names.len().saturating_sub(3)..),
        Some(
            &[
                "line_total_before_discount",
                "discount_amount",
                "line_total"
            ][..]
        )
    );

    assert_written(
        &item,
        &[
            quote! {
                pub fn line_total_before_discount(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
                    eranos_bindings::expense_item_line_total_before_discount(&self.0)
                        .map(|money| Box::new(EranosMoney(money)))
                        .map_err(crate::failed)
                }
            },
            quote! {
                pub fn discount_amount(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
                    eranos_bindings::expense_item_discount_amount(&self.0)
                        .map(|money| Box::new(EranosMoney(money)))
                        .map_err(crate::failed)
                }
            },
            quote! {
                pub fn line_total(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
                    eranos_bindings::expense_item_line_total(&self.0)
                        .map(|money| Box::new(EranosMoney(money)))
                        .map_err(crate::failed)
                }
            },
        ],
    );
}
