// Written by `cargo xtask generate` from the binding core's records and calls: edit those,
// or the generator in eranos-glue, and run the command again, never this file.

/// The types and functions of the C and C++ APIs; C names each type as it is here, and C++ puts it
/// in the namespace `eranos::detail`.
#[expect(
    clippy::unnecessary_box_returns,
    reason = "the functions Diplomat writes hand out an opaque type only in a box"
)]
#[expect(
    clippy::needless_lifetimes,
    reason = "Diplomat reads the lifetime of what a function lends only where it is written"
)]
#[diplomat::bridge]
#[diplomat::attr(cpp, namespace = "eranos::detail")]
pub mod ffi {
    use crate::error::ffi::EranosError;
    use crate::values::ffi::{EranosCalendarDate, EranosMoney, EranosTextList, EranosTimeOfDay};
    use diplomat_runtime::{DiplomatStr, DiplomatWrite};

    /// Where a member stands with the group.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosBalance(pub(crate) eranos_bindings::Balance);

    impl EranosBalance {
        /// The member owes the others `amount`.
        #[must_use]
        pub fn create_owes(amount: &EranosMoney) -> Box<Self> {
            Box::new(Self(eranos_bindings::Balance::Owes {
                amount: amount.0.clone(),
            }))
        }

        /// The member owes nothing and is owed nothing.
        #[must_use]
        pub fn create_settled() -> Box<Self> {
            Box::new(Self(eranos_bindings::Balance::Settled))
        }

        /// The others owe the member `amount`.
        #[must_use]
        pub fn create_gets_back(amount: &EranosMoney) -> Box<Self> {
            Box::new(Self(eranos_bindings::Balance::GetsBack {
                amount: amount.0.clone(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosBalance` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosBalanceKind {
            match &self.0 {
                eranos_bindings::Balance::Owes { .. } => EranosBalanceKind::Owes,
                eranos_bindings::Balance::Settled => EranosBalanceKind::Settled,
                eranos_bindings::Balance::GetsBack { .. } => EranosBalanceKind::GetsBack,
            }
        }

        /// In `Owes`, what the member owes; in `GetsBack`, what the member gets back. Present in
        /// the kinds `Owes` and `GetsBack` alone.
        #[must_use]
        pub fn amount<'object>(&'object self) -> Option<&'object EranosMoney> {
            match &self.0 {
                eranos_bindings::Balance::Owes { amount, .. }
                | eranos_bindings::Balance::GetsBack { amount, .. } => {
                    Some(EranosMoney::transparent_convert(amount))
                }
                eranos_bindings::Balance::Settled => None,
            }
        }

        /// Writes the balance as the library does: "gets back 12.00 EUR", "owes 12.00 EUR", or
        /// "settled".
        pub fn format(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &eranos_bindings::balance_format(&self.0));
        }
    }

    /// The kinds of `EranosBalance`.
    #[derive(Debug)]
    pub enum EranosBalanceKind {
        /// The member owes the others `amount`.
        Owes,
        /// The member owes nothing and is owed nothing.
        Settled,
        /// The others owe the member `amount`.
        GetsBack,
    }

    /// A label the group gives expenses.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosCategory(pub(crate) eranos_bindings::Category);

    impl EranosCategory {
        /// A new `EranosCategory` from its required fields; every other field starts absent, empty,
        /// or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(id: &DiplomatStr, name: &DiplomatStr) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::Category {
                id: crate::text(id)?.to_owned(),
                name: crate::text(name)?.to_owned(),
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The identifier, which the app gives: its own, or one `identifier_generate` returns.
        pub fn id(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.id);
        }

        /// Sets the identifier, which the app gives: its own, or one `identifier_generate` returns.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_id(&mut self, id: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(id)?.clone_into(&mut self.0.id);
            Ok(())
        }

        /// The name, which no other category of the group shares.
        pub fn name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.name);
        }

        /// Sets the name, which no other category of the group shares.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_name(&mut self, name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(name)?.clone_into(&mut self.0.name);
            Ok(())
        }
    }

    /// A list of `EranosCategory` records.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosCategoryList(pub(crate) Vec<eranos_bindings::Category>);

    impl EranosCategoryList {
        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosCategory> {
            self.0.get(index).map(EranosCategory::transparent_convert)
        }
    }

    /// What the expenses of a category add up to, in the group currency.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosCategoryTotal(pub(crate) eranos_bindings::CategoryTotal);

    impl EranosCategoryTotal {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The category, as its identifier.
        pub fn category(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.category);
        }

        /// The total.
        #[must_use]
        pub fn total<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.total)
        }
    }

    /// A list of `EranosCategoryTotal` records.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosCategoryTotalList(pub(crate) Vec<eranos_bindings::CategoryTotal>);

    impl EranosCategoryTotalList {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosCategoryTotal> {
            self.0
                .get(index)
                .map(EranosCategoryTotal::transparent_convert)
        }
    }

    /// What an entry cost: an amount in the group currency, or one in another currency with its
    /// exchange rate into the group currency.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosCost(pub(crate) eranos_bindings::Cost);

    impl EranosCost {
        /// An amount in the group currency.
        #[must_use]
        pub fn create_local(amount: &EranosMoney) -> Box<Self> {
            Box::new(Self(eranos_bindings::Cost::Local {
                amount: amount.0.clone(),
            }))
        }

        /// An amount in another currency than the group's, converted at `rate`.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create_converted(
            amount: &EranosMoney,
            rate: &DiplomatStr,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::Cost::Converted {
                amount: amount.0.clone(),
                rate: crate::text(rate)?.to_owned(),
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosCost` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosCostKind {
            match &self.0 {
                eranos_bindings::Cost::Local { .. } => EranosCostKind::Local,
                eranos_bindings::Cost::Converted { .. } => EranosCostKind::Converted,
            }
        }

        /// In `Local`, the amount; in `Converted`, the amount, in its own currency.
        #[must_use]
        pub fn amount<'object>(&'object self) -> &'object EranosMoney {
            match &self.0 {
                eranos_bindings::Cost::Local { amount, .. }
                | eranos_bindings::Cost::Converted { amount, .. } => {
                    EranosMoney::transparent_convert(amount)
                }
            }
        }

        /// The rate into the group currency, as a decimal: "4.97". Present in the kind `Converted`
        /// alone. Writes it, if present; absent otherwise.
        pub fn rate(&self, write: &mut DiplomatWrite) -> Option<()> {
            match &self.0 {
                eranos_bindings::Cost::Converted { rate, .. } => {
                    crate::write_optional(write, Some(rate))
                }
                eranos_bindings::Cost::Local { .. } => None,
            }
        }
    }

    /// The kinds of `EranosCost`.
    #[derive(Debug)]
    pub enum EranosCostKind {
        /// An amount in the group currency.
        Local,
        /// An amount in another currency than the group's, converted at `rate`.
        Converted,
    }

    /// What ISO 4217 says of a currency.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosCurrencyDetails(pub(crate) eranos_bindings::CurrencyDetails);

    impl EranosCurrencyDetails {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The three-letter code: "EUR".
        pub fn code(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.code);
        }

        /// The English name: "Euro".
        pub fn name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.name);
        }

        /// The three-digit numeric code: 978 for the euro.
        #[must_use]
        pub const fn numeric_code(&self) -> i32 {
            self.0.numeric_code
        }

        /// How many decimal places its minor unit has: 2 for the euro.
        #[must_use]
        pub const fn decimal_places(&self) -> u8 {
            self.0.decimal_places
        }

        /// The currency of the ISO 4217 code `code`.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Money` for a code the library does not list, and of the
        /// kind `InvalidText` for text that is not UTF-8.
        pub fn of(code: &DiplomatStr) -> Result<Box<Self>, Box<EranosError>> {
            eranos_bindings::currency_details(crate::text(code)?)
                .map(|details| Box::new(Self(details)))
                .map_err(crate::failed)
        }
    }

    /// A list of `EranosCurrencyDetails` records.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosCurrencyDetailsList(pub(crate) Vec<eranos_bindings::CurrencyDetails>);

    impl EranosCurrencyDetailsList {
        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosCurrencyDetails> {
            self.0
                .get(index)
                .map(EranosCurrencyDetails::transparent_convert)
        }

        /// Every currency of the ISO 4217 list that the library knows, by code.
        #[must_use]
        pub fn all() -> Box<Self> {
            Box::new(Self(eranos_bindings::currencies()))
        }
    }

    /// The rate of a currency into another: one of the rates a currency change takes.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosCurrencyRate(pub(crate) eranos_bindings::CurrencyRate);

    impl EranosCurrencyRate {
        /// A new `EranosCurrencyRate` from its required fields; every other field starts absent,
        /// empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            currency: &DiplomatStr,
            rate: &DiplomatStr,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::CurrencyRate {
                currency: crate::text(currency)?.to_owned(),
                rate: crate::text(rate)?.to_owned(),
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The ISO 4217 code of the currency the rate converts from.
        pub fn currency(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.currency);
        }

        /// Sets the ISO 4217 code of the currency the rate converts from.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_currency(&mut self, currency: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(currency)?.clone_into(&mut self.0.currency);
            Ok(())
        }

        /// The rate, as a decimal: "4.97".
        pub fn rate(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.rate);
        }

        /// Sets the rate, as a decimal: "4.97".
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_rate(&mut self, rate: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(rate)?.clone_into(&mut self.0.rate);
            Ok(())
        }
    }

    /// A list of `EranosCurrencyRate` records.
    #[diplomat::opaque_mut]
    #[derive(Debug)]
    pub struct EranosCurrencyRateList(pub(crate) Vec<eranos_bindings::CurrencyRate>);

    impl EranosCurrencyRateList {
        /// An empty list.
        #[must_use]
        pub fn create() -> Box<Self> {
            Box::new(Self(Vec::new()))
        }

        /// Adds a copy of `element` at the end.
        pub fn push(&mut self, element: &EranosCurrencyRate) {
            self.0.push(element.0.clone());
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosCurrencyRate> {
            self.0
                .get(index)
                .map(EranosCurrencyRate::transparent_convert)
        }
    }

    /// A discount off a line of an itemised bill.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosDiscount(pub(crate) eranos_bindings::Discount);

    impl EranosDiscount {
        /// A new `EranosDiscount` from its required fields; every other field starts absent, empty,
        /// or at its default.
        #[must_use]
        pub fn create(value: &EranosDiscountValue, scope: EranosDiscountScope) -> Box<Self> {
            Box::new(Self(eranos_bindings::Discount {
                value: value.0.clone(),
                scope: scope.into(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How the discount is expressed.
        #[must_use]
        pub fn value<'object>(&'object self) -> &'object EranosDiscountValue {
            EranosDiscountValue::transparent_convert(&self.0.value)
        }

        /// Sets how the discount is expressed.
        pub fn set_value(&mut self, value: &EranosDiscountValue) {
            self.0.value.clone_from(&value.0);
        }

        /// What the discount is taken off.
        #[must_use]
        pub fn scope(&self) -> EranosDiscountScope {
            self.0.scope.into()
        }

        /// Sets what the discount is taken off.
        pub fn set_scope(&mut self, scope: EranosDiscountScope) {
            self.0.scope = scope.into();
        }
    }

    /// What a discount is taken off.
    #[derive(Debug)]
    #[diplomat::enum_convert(eranos_bindings::DiscountScope)]
    pub enum EranosDiscountScope {
        /// The line total, the unit price times the quantity.
        Line,
        /// The price of each unit, before it is multiplied by the quantity.
        Unit,
    }

    /// How a discount is expressed.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosDiscountValue(pub(crate) eranos_bindings::DiscountValue);

    impl EranosDiscountValue {
        /// A percentage of what the discount reduces, at most 100 %.
        #[must_use]
        pub fn create_percentage(basis_points: i32) -> Box<Self> {
            Box::new(Self(eranos_bindings::DiscountValue::Percentage {
                basis_points,
            }))
        }

        /// A fixed amount in the item's currency, at most what the discount reduces.
        #[must_use]
        pub fn create_fixed(amount: &EranosMoney) -> Box<Self> {
            Box::new(Self(eranos_bindings::DiscountValue::Fixed {
                amount: amount.0.clone(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosDiscountValue` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosDiscountValueKind {
            match &self.0 {
                eranos_bindings::DiscountValue::Percentage { .. } => {
                    EranosDiscountValueKind::Percentage
                }
                eranos_bindings::DiscountValue::Fixed { .. } => EranosDiscountValueKind::Fixed,
            }
        }

        /// The amount. Present in the kind `Fixed` alone.
        #[must_use]
        pub fn amount<'object>(&'object self) -> Option<&'object EranosMoney> {
            match &self.0 {
                eranos_bindings::DiscountValue::Fixed { amount, .. } => {
                    Some(EranosMoney::transparent_convert(amount))
                }
                eranos_bindings::DiscountValue::Percentage { .. } => None,
            }
        }

        /// The percentage, in basis points: 1 000 for 10 %. Present in the kind `Percentage` alone.
        #[must_use]
        pub const fn basis_points(&self) -> Option<i32> {
            match &self.0 {
                eranos_bindings::DiscountValue::Percentage { basis_points, .. } => {
                    Some(*basis_points)
                }
                eranos_bindings::DiscountValue::Fixed { .. } => None,
            }
        }
    }

    /// The kinds of `EranosDiscountValue`.
    #[derive(Debug)]
    pub enum EranosDiscountValueKind {
        /// A percentage of what the discount reduces, at most 100 %.
        Percentage,
        /// A fixed amount in the item's currency, at most what the discount reduces.
        Fixed,
    }

    /// Something bought for the group.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosExpense(pub(crate) eranos_bindings::Expense);

    impl EranosExpense {
        /// A new `EranosExpense` from its required fields; every other field starts absent, empty,
        /// or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            id: &DiplomatStr,
            name: &DiplomatStr,
            cost: &EranosCost,
            payers: &EranosSplit,
            split: &EranosExpenseSplit,
            date: EranosCalendarDate,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::Expense {
                id: crate::text(id)?.to_owned(),
                name: crate::text(name)?.to_owned(),
                cost: cost.0.clone(),
                payers: payers.0.clone(),
                split: split.0.clone(),
                date: date.into(),
                tip: eranos_bindings::tip_rule_none(),
                time: None,
                category: eranos_bindings::category_id_uncategorised(),
                note: None,
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The identifier, which the app gives: its own, or one `identifier_generate` returns.
        pub fn id(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.id);
        }

        /// Sets the identifier, which the app gives: its own, or one `identifier_generate` returns.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_id(&mut self, id: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(id)?.clone_into(&mut self.0.id);
            Ok(())
        }

        /// What was bought.
        pub fn name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.name);
        }

        /// Sets what was bought.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_name(&mut self, name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(name)?.clone_into(&mut self.0.name);
            Ok(())
        }

        /// What it cost.
        #[must_use]
        pub fn cost<'object>(&'object self) -> &'object EranosCost {
            EranosCost::transparent_convert(&self.0.cost)
        }

        /// Sets what it cost.
        pub fn set_cost(&mut self, cost: &EranosCost) {
            self.0.cost.clone_from(&cost.0);
        }

        /// Who paid the total, amount plus tip, and how much each.
        #[must_use]
        pub fn payers<'object>(&'object self) -> &'object EranosSplit {
            EranosSplit::transparent_convert(&self.0.payers)
        }

        /// Sets who paid the total, amount plus tip, and how much each.
        pub fn set_payers(&mut self, payers: &EranosSplit) {
            self.0.payers.clone_from(&payers.0);
        }

        /// How the amount is shared.
        #[must_use]
        pub fn split<'object>(&'object self) -> &'object EranosExpenseSplit {
            EranosExpenseSplit::transparent_convert(&self.0.split)
        }

        /// Sets how the amount is shared.
        pub fn set_split(&mut self, split: &EranosExpenseSplit) {
            self.0.split.clone_from(&split.0);
        }

        /// The day it was bought.
        #[must_use]
        pub fn date(&self) -> EranosCalendarDate {
            self.0.date.into()
        }

        /// Sets the day it was bought.
        pub fn set_date(&mut self, date: EranosCalendarDate) {
            self.0.date = date.into();
        }

        /// The tip on top of the amount: the no-tip rule, `tip_rule_none`, for an expense without
        /// one.
        #[must_use]
        pub fn tip<'object>(&'object self) -> &'object EranosTipRule {
            EranosTipRule::transparent_convert(&self.0.tip)
        }

        /// Sets the tip on top of the amount: the no-tip rule, `tip_rule_none`, for an expense
        /// without one.
        pub fn set_tip(&mut self, tip: &EranosTipRule) {
            self.0.tip.clone_from(&tip.0);
        }

        /// The time of day it was bought.
        #[must_use]
        pub fn time(&self) -> Option<EranosTimeOfDay> {
            self.0.time.map(Into::into)
        }

        /// Sets the time of day it was bought.
        pub fn set_time(&mut self, time: EranosTimeOfDay) {
            self.0.time = Some(time.into());
        }

        /// Clears the time of day it was bought.
        pub const fn clear_time(&mut self) {
            self.0.time = None;
        }

        /// The category, as its identifier: the built-in one's, `category_id_uncategorised`, until
        /// it is given another.
        pub fn category(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.category);
        }

        /// Sets the category, as its identifier: the built-in one's, `category_id_uncategorised`,
        /// until it is given another.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_category(&mut self, category: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(category)?.clone_into(&mut self.0.category);
            Ok(())
        }

        /// A note on it. Writes it, if present; absent otherwise.
        pub fn note(&self, write: &mut DiplomatWrite) -> Option<()> {
            crate::write_optional(write, self.0.note.as_deref())
        }

        /// Sets a note on it.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_note(&mut self, note: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.note = Some(crate::text(note)?.to_owned());
            Ok(())
        }

        /// Clears a note on it.
        pub fn clear_note(&mut self) {
            self.0.note = None;
        }

        /// The tip in the expense's currency, zero without one.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Expense` for a tip the expense cannot have, and of the kind
        /// `Money` for an amount out of range.
        pub fn tip_amount(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
            eranos_bindings::expense_tip_amount(&self.0)
                .map(|money| Box::new(EranosMoney(money)))
                .map_err(crate::failed)
        }

        /// The amount with the tip, what the payers paid.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Expense` for a tip the expense cannot have, and of the kind
        /// `Money` for an amount out of range.
        pub fn total(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
            eranos_bindings::expense_total(&self.0)
                .map(|money| Box::new(EranosMoney(money)))
                .map_err(crate::failed)
        }

        /// The identifiers of every member the expense names, payers and participants, each once
        /// and in the order of their identifiers.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Id` for an identifier that is not one.
        pub fn participants(&self) -> Result<Box<EranosTextList>, Box<EranosError>> {
            eranos_bindings::expense_members(&self.0)
                .map(|members| Box::new(EranosTextList(members)))
                .map_err(crate::failed)
        }
    }

    /// A line of an itemised bill.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosExpenseItem(pub(crate) eranos_bindings::ExpenseItem);

    impl EranosExpenseItem {
        /// A new `EranosExpenseItem` from its required fields; every other field starts absent,
        /// empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            name: &DiplomatStr,
            unit_price: &EranosMoney,
            split: &EranosSplit,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::ExpenseItem {
                name: crate::text(name)?.to_owned(),
                unit_price: unit_price.0.clone(),
                split: split.0.clone(),
                quantity: 10000,
                discount: None,
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// What was bought.
        pub fn name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.name);
        }

        /// Sets what was bought.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_name(&mut self, name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(name)?.clone_into(&mut self.0.name);
            Ok(())
        }

        /// The price of one unit, in the expense's currency.
        #[must_use]
        pub fn unit_price<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.unit_price)
        }

        /// Sets the price of one unit, in the expense's currency.
        pub fn set_unit_price(&mut self, unit_price: &EranosMoney) {
            self.0.unit_price.clone_from(&unit_price.0);
        }

        /// How the line total divides.
        #[must_use]
        pub fn split<'object>(&'object self) -> &'object EranosSplit {
            EranosSplit::transparent_convert(&self.0.split)
        }

        /// Sets how the line total divides.
        pub fn set_split(&mut self, split: &EranosSplit) {
            self.0.split.clone_from(&split.0);
        }

        /// How many units, in ten-thousandths: 10 000 for one unit, 4 520 for 0.452.
        #[must_use]
        pub const fn quantity(&self) -> i64 {
            self.0.quantity
        }

        /// Sets how many units, in ten-thousandths: 10 000 for one unit, 4 520 for 0.452.
        pub const fn set_quantity(&mut self, quantity: i64) {
            self.0.quantity = quantity;
        }

        /// The discount off the line or off each unit.
        #[must_use]
        pub fn discount<'object>(&'object self) -> Option<&'object EranosDiscount> {
            self.0
                .discount
                .as_ref()
                .map(EranosDiscount::transparent_convert)
        }

        /// Sets the discount off the line or off each unit.
        pub fn set_discount(&mut self, discount: &EranosDiscount) {
            self.0.discount = Some(discount.0.clone());
        }

        /// Clears the discount off the line or off each unit.
        pub fn clear_discount(&mut self) {
            self.0.discount = None;
        }

        /// The unit price times the quantity, rounded half away from zero to the currency's minor
        /// unit, as the library computes it: the line total before the discount, zero when the
        /// product is below half a minor unit.
        ///
        /// # Errors
        ///
        /// As for `line_total`.
        pub fn line_total_before_discount(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
            eranos_bindings::expense_item_line_total_before_discount(&self.0)
                .map(|money| Box::new(EranosMoney(money)))
                .map_err(crate::failed)
        }

        /// What the discount takes off the line, as the library computes it: the line total before
        /// the discount minus the line total, zero without a discount.
        ///
        /// # Errors
        ///
        /// As for `line_total`.
        pub fn discount_amount(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
            eranos_bindings::expense_item_discount_amount(&self.0)
                .map(|money| Box::new(EranosMoney(money)))
                .map_err(crate::failed)
        }

        /// The unit price times the quantity, rounded half away from zero to the currency's minor
        /// unit, less the discount, as the library computes it: zero for a free line, whose product
        /// is below half a minor unit or whose discount takes the whole price.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Money` for a quantity that is not positive, a percentage
        /// discount below zero, or an amount in a currency the library does not list, of the kind
        /// `Expense` for an item the library refuses, a discount the line cannot take, a split that
        /// does not divide the line total, or a line total out of range among them, and of the kind
        /// `Id` for an identifier that is not one.
        pub fn line_total(&self) -> Result<Box<EranosMoney>, Box<EranosError>> {
            eranos_bindings::expense_item_line_total(&self.0)
                .map(|money| Box::new(EranosMoney(money)))
                .map_err(crate::failed)
        }
    }

    /// A list of `EranosExpenseItem` records.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosExpenseItemList(pub(crate) Vec<eranos_bindings::ExpenseItem>);

    impl EranosExpenseItemList {
        /// An empty list.
        #[must_use]
        pub fn create() -> Box<Self> {
            Box::new(Self(Vec::new()))
        }

        /// Adds a copy of `element` at the end.
        pub fn push(&mut self, element: &EranosExpenseItem) {
            self.0.push(element.0.clone());
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosExpenseItem> {
            self.0
                .get(index)
                .map(EranosExpenseItem::transparent_convert)
        }
    }

    /// A list of `EranosExpense` records.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosExpenseList(pub(crate) Vec<eranos_bindings::Expense>);

    impl EranosExpenseList {
        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosExpense> {
            self.0.get(index).map(EranosExpense::transparent_convert)
        }
    }

    /// How one expense divides, in the group currency.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosExpenseShares(pub(crate) eranos_bindings::ExpenseShares);

    impl EranosExpenseShares {
        /// What every member paid and consumed.
        #[must_use]
        pub fn members<'object>(&'object self) -> &'object EranosMemberShareList {
            EranosMemberShareList::transparent_convert(&self.0.members)
        }

        /// The total: the amount and the tip.
        #[must_use]
        pub fn total<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.total)
        }

        /// The tip.
        #[must_use]
        pub fn tip<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.tip)
        }
    }

    /// How an expense's cost is shared: as a whole, or item by item.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosExpenseSplit(pub(crate) eranos_bindings::ExpenseSplit);

    impl EranosExpenseSplit {
        /// The whole amount is divided by one split.
        #[must_use]
        pub fn create_whole(split: &EranosSplit) -> Box<Self> {
            Box::new(Self(eranos_bindings::ExpenseSplit::Whole {
                split: split.0.clone(),
            }))
        }

        /// Every item is divided by its own split.
        #[must_use]
        pub fn create_itemised(items: &EranosExpenseItemList) -> Box<Self> {
            Box::new(Self(eranos_bindings::ExpenseSplit::Itemised {
                items: items.0.clone(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosExpenseSplit` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosExpenseSplitKind {
            match &self.0 {
                eranos_bindings::ExpenseSplit::Whole { .. } => EranosExpenseSplitKind::Whole,
                eranos_bindings::ExpenseSplit::Itemised { .. } => EranosExpenseSplitKind::Itemised,
            }
        }

        /// The lines of the bill. Present in the kind `Itemised` alone.
        #[must_use]
        pub fn items<'object>(&'object self) -> Option<&'object EranosExpenseItemList> {
            match &self.0 {
                eranos_bindings::ExpenseSplit::Itemised { items, .. } => {
                    Some(EranosExpenseItemList::transparent_convert(items))
                }
                eranos_bindings::ExpenseSplit::Whole { .. } => None,
            }
        }

        /// How the amount divides. Present in the kind `Whole` alone.
        #[must_use]
        pub fn split<'object>(&'object self) -> Option<&'object EranosSplit> {
            match &self.0 {
                eranos_bindings::ExpenseSplit::Whole { split, .. } => {
                    Some(EranosSplit::transparent_convert(split))
                }
                eranos_bindings::ExpenseSplit::Itemised { .. } => None,
            }
        }

        /// The identifiers of every member who shares the cost, each once and in the order of their
        /// identifiers.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Id` for an identifier that is not one, and the errors of an
        /// item that does not convert.
        pub fn participants(&self) -> Result<Box<EranosTextList>, Box<EranosError>> {
            eranos_bindings::expense_split_participants(&self.0)
                .map(|members| Box::new(EranosTextList(members)))
                .map_err(crate::failed)
        }
    }

    /// The kinds of `EranosExpenseSplit`.
    #[derive(Debug)]
    pub enum EranosExpenseSplitKind {
        /// The whole amount is divided by one split.
        Whole,
        /// Every item is divided by its own split.
        Itemised,
    }

    /// An IBAN, with the country code it starts with.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosIban(pub(crate) eranos_bindings::Iban);

    impl EranosIban {
        /// The IBAN written `text`, without spaces, in capitals, with its country code.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `PaymentAccount` for text that is not an IBAN, and of the
        /// kind `InvalidText` for text that is not UTF-8.
        pub fn parse(text: &DiplomatStr) -> Result<Box<Self>, Box<EranosError>> {
            eranos_bindings::iban_parse(crate::text(text)?)
                .map(|value| Box::new(Self(value)))
                .map_err(crate::failed)
        }

        /// The IBAN, without spaces, in capitals: "RO49AAAA1B31007593840000".
        pub fn iban(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.iban);
        }

        /// The two-letter code of the IBAN's country: "RO".
        pub fn country_code(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.country_code);
        }
    }

    /// A person in the group.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMember(pub(crate) eranos_bindings::Member);

    impl EranosMember {
        /// A new `EranosMember` from its required fields; every other field starts absent, empty,
        /// or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            id: &DiplomatStr,
            first_name: &DiplomatStr,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::Member {
                id: crate::text(id)?.to_owned(),
                first_name: crate::text(first_name)?.to_owned(),
                last_name: None,
                email: None,
                phone: None,
                accounts: Vec::new(),
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The identifier, which the app gives: its own, or one `identifier_generate` returns.
        pub fn id(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.id);
        }

        /// Sets the identifier, which the app gives: its own, or one `identifier_generate` returns.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_id(&mut self, id: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(id)?.clone_into(&mut self.0.id);
            Ok(())
        }

        /// The first name.
        pub fn first_name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.first_name);
        }

        /// Sets the first name.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_first_name(&mut self, first_name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(first_name)?.clone_into(&mut self.0.first_name);
            Ok(())
        }

        /// The last name. Writes it, if present; absent otherwise.
        pub fn last_name(&self, write: &mut DiplomatWrite) -> Option<()> {
            crate::write_optional(write, self.0.last_name.as_deref())
        }

        /// Sets the last name.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_last_name(&mut self, last_name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.last_name = Some(crate::text(last_name)?.to_owned());
            Ok(())
        }

        /// Clears the last name.
        pub fn clear_last_name(&mut self) {
            self.0.last_name = None;
        }

        /// The email address, without surrounding whitespace. Writes it, if present; absent
        /// otherwise.
        pub fn email(&self, write: &mut DiplomatWrite) -> Option<()> {
            crate::write_optional(write, self.0.email.as_deref())
        }

        /// Sets the email address, without surrounding whitespace.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_email(&mut self, email: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.email = Some(crate::text(email)?.to_owned());
            Ok(())
        }

        /// Clears the email address, without surrounding whitespace.
        pub fn clear_email(&mut self) {
            self.0.email = None;
        }

        /// The phone number, in E.164 form and in international form.
        #[must_use]
        pub fn phone<'object>(&'object self) -> Option<&'object EranosPhoneNumber> {
            self.0
                .phone
                .as_ref()
                .map(EranosPhoneNumber::transparent_convert)
        }

        /// Sets the phone number, in E.164 form and in international form.
        ///
        /// The library parses the number, which it writes in E.164 form, and fills its
        /// international form.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Contact` for text that is not a phone number, and of the
        /// kind `InvalidText` for text that is not UTF-8.
        pub fn set_phone(&mut self, phone: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.phone = Some(
                eranos_bindings::phone_number_parse(crate::text(phone)?).map_err(crate::failed)?,
            );
            Ok(())
        }

        /// Clears the phone number, in E.164 form and in international form.
        pub fn clear_phone(&mut self) {
            self.0.phone = None;
        }

        /// Where the member can be paid, in the order they were given.
        #[must_use]
        pub fn accounts<'object>(&'object self) -> &'object EranosPaymentAccountList {
            EranosPaymentAccountList::transparent_convert(&self.0.accounts)
        }

        /// Sets where the member can be paid, in the order they were given.
        pub fn set_accounts(&mut self, accounts: &EranosPaymentAccountList) {
            self.0.accounts.clone_from(&accounts.0);
        }
    }

    /// An exact amount one member pays.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberAmount(pub(crate) eranos_bindings::MemberAmount);

    impl EranosMemberAmount {
        /// A new `EranosMemberAmount` from its required fields; every other field starts absent,
        /// empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            member: &DiplomatStr,
            amount: &EranosMoney,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::MemberAmount {
                member: crate::text(member)?.to_owned(),
                amount: amount.0.clone(),
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member, as their identifier.
        pub fn member(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.member);
        }

        /// Sets the member, as their identifier.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_member(&mut self, member: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(member)?.clone_into(&mut self.0.member);
            Ok(())
        }

        /// The amount.
        #[must_use]
        pub fn amount<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.amount)
        }

        /// Sets the amount.
        pub fn set_amount(&mut self, amount: &EranosMoney) {
            self.0.amount.clone_from(&amount.0);
        }
    }

    /// A list of `EranosMemberAmount` records.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberAmountList(pub(crate) Vec<eranos_bindings::MemberAmount>);

    impl EranosMemberAmountList {
        /// An empty list.
        #[must_use]
        pub fn create() -> Box<Self> {
            Box::new(Self(Vec::new()))
        }

        /// Adds a copy of `element` at the end.
        pub fn push(&mut self, element: &EranosMemberAmount) {
            self.0.push(element.0.clone());
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosMemberAmount> {
            self.0
                .get(index)
                .map(EranosMemberAmount::transparent_convert)
        }
    }

    /// What one member's shares add up to in each category.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberCategoryTotals(pub(crate) eranos_bindings::MemberCategoryTotals);

    impl EranosMemberCategoryTotals {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member, as their identifier.
        pub fn member(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.member);
        }

        /// The member's total in every category they have a share in.
        #[must_use]
        pub fn totals<'object>(&'object self) -> &'object EranosCategoryTotalList {
            EranosCategoryTotalList::transparent_convert(&self.0.totals)
        }
    }

    /// A list of `EranosMemberCategoryTotals` records.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberCategoryTotalsList(
        pub(crate) Vec<eranos_bindings::MemberCategoryTotals>,
    );

    impl EranosMemberCategoryTotalsList {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(
            &'object self,
            index: usize,
        ) -> Option<&'object EranosMemberCategoryTotals> {
            self.0
                .get(index)
                .map(EranosMemberCategoryTotals::transparent_convert)
        }
    }

    /// A list of `EranosMember` records.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosMemberList(pub(crate) Vec<eranos_bindings::Member>);

    impl EranosMemberList {
        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosMember> {
            self.0.get(index).map(EranosMember::transparent_convert)
        }
    }

    /// The parts one member pays in proportion to.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberParts(pub(crate) eranos_bindings::MemberParts);

    impl EranosMemberParts {
        /// A new `EranosMemberParts` from its required fields; every other field starts absent,
        /// empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            member: &DiplomatStr,
            hundredths: i32,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::MemberParts {
                member: crate::text(member)?.to_owned(),
                hundredths,
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member, as their identifier.
        pub fn member(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.member);
        }

        /// Sets the member, as their identifier.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_member(&mut self, member: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(member)?.clone_into(&mut self.0.member);
            Ok(())
        }

        /// The parts, in hundredths: 50 for half a part.
        #[must_use]
        pub const fn hundredths(&self) -> i32 {
            self.0.hundredths
        }

        /// Sets the parts, in hundredths: 50 for half a part.
        pub const fn set_hundredths(&mut self, hundredths: i32) {
            self.0.hundredths = hundredths;
        }
    }

    /// A list of `EranosMemberParts` records.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberPartsList(pub(crate) Vec<eranos_bindings::MemberParts>);

    impl EranosMemberPartsList {
        /// An empty list.
        #[must_use]
        pub fn create() -> Box<Self> {
            Box::new(Self(Vec::new()))
        }

        /// Adds a copy of `element` at the end.
        pub fn push(&mut self, element: &EranosMemberParts) {
            self.0.push(element.0.clone());
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosMemberParts> {
            self.0
                .get(index)
                .map(EranosMemberParts::transparent_convert)
        }
    }

    /// The percentage one member pays.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberPercentage(pub(crate) eranos_bindings::MemberPercentage);

    impl EranosMemberPercentage {
        /// A new `EranosMemberPercentage` from its required fields; every other field starts
        /// absent, empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            member: &DiplomatStr,
            basis_points: i32,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::MemberPercentage {
                member: crate::text(member)?.to_owned(),
                basis_points,
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member, as their identifier.
        pub fn member(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.member);
        }

        /// Sets the member, as their identifier.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_member(&mut self, member: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(member)?.clone_into(&mut self.0.member);
            Ok(())
        }

        /// The percentage, in basis points: 2 500 for 25 %.
        #[must_use]
        pub const fn basis_points(&self) -> i32 {
            self.0.basis_points
        }

        /// Sets the percentage, in basis points: 2 500 for 25 %.
        pub const fn set_basis_points(&mut self, basis_points: i32) {
            self.0.basis_points = basis_points;
        }
    }

    /// A list of `EranosMemberPercentage` records.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberPercentageList(pub(crate) Vec<eranos_bindings::MemberPercentage>);

    impl EranosMemberPercentageList {
        /// An empty list.
        #[must_use]
        pub fn create() -> Box<Self> {
            Box::new(Self(Vec::new()))
        }

        /// Adds a copy of `element` at the end.
        pub fn push(&mut self, element: &EranosMemberPercentage) {
            self.0.push(element.0.clone());
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(
            &'object self,
            index: usize,
        ) -> Option<&'object EranosMemberPercentage> {
            self.0
                .get(index)
                .map(EranosMemberPercentage::transparent_convert)
        }
    }

    /// What one member paid of an expense and what their share of it is.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberShare(pub(crate) eranos_bindings::MemberShare);

    impl EranosMemberShare {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member, as their identifier.
        pub fn member(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.member);
        }

        /// What the member paid, tip included.
        #[must_use]
        pub fn paid<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.paid)
        }

        /// The member's share, tip included.
        #[must_use]
        pub fn share<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.share)
        }
    }

    /// A list of `EranosMemberShare` records.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberShareList(pub(crate) Vec<eranos_bindings::MemberShare>);

    impl EranosMemberShareList {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosMemberShare> {
            self.0
                .get(index)
                .map(EranosMemberShare::transparent_convert)
        }
    }

    /// A member's totals, in the group currency.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberSummary(pub(crate) eranos_bindings::MemberSummary);

    impl EranosMemberSummary {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member, as their identifier.
        pub fn member(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.member);
        }

        /// What the member paid for expenses.
        #[must_use]
        pub fn paid<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.paid)
        }

        /// The member's share of the expenses: what they consumed.
        #[must_use]
        pub fn share<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.share)
        }

        /// What the member sent in transfers.
        #[must_use]
        pub fn sent<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.sent)
        }

        /// What the member received in transfers.
        #[must_use]
        pub fn received<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.received)
        }

        /// What the member is owed, less what they owe: positive when they get money back.
        #[must_use]
        pub fn net<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.net)
        }

        /// Where the member stands.
        #[must_use]
        pub fn balance<'object>(&'object self) -> &'object EranosBalance {
            EranosBalance::transparent_convert(&self.0.balance)
        }
    }

    /// A list of `EranosMemberSummary` records.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosMemberSummaryList(pub(crate) Vec<eranos_bindings::MemberSummary>);

    impl EranosMemberSummaryList {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosMemberSummary> {
            self.0
                .get(index)
                .map(EranosMemberSummary::transparent_convert)
        }
    }

    /// What a new group starts with.
    #[diplomat::opaque_mut]
    #[derive(Debug)]
    pub struct EranosNewExpenseGroup(pub(crate) eranos_bindings::NewExpenseGroup);

    impl EranosNewExpenseGroup {
        /// A new `EranosNewExpenseGroup` from its required fields; every other field starts absent,
        /// empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            id: &DiplomatStr,
            name: &DiplomatStr,
            currency: &DiplomatStr,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::NewExpenseGroup {
                id: crate::text(id)?.to_owned(),
                name: crate::text(name)?.to_owned(),
                currency: crate::text(currency)?.to_owned(),
                note: None,
                language: None,
            })))
        }

        /// The identifier, which the app gives: its own, or one `identifier_generate` returns.
        pub fn id(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.id);
        }

        /// Sets the identifier, which the app gives: its own, or one `identifier_generate` returns.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_id(&mut self, id: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(id)?.clone_into(&mut self.0.id);
            Ok(())
        }

        /// The group's name.
        pub fn name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.name);
        }

        /// Sets the group's name.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_name(&mut self, name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(name)?.clone_into(&mut self.0.name);
            Ok(())
        }

        /// The ISO 4217 code of the group currency, which every total is in.
        pub fn currency(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.currency);
        }

        /// Sets the ISO 4217 code of the group currency, which every total is in.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_currency(&mut self, currency: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(currency)?.clone_into(&mut self.0.currency);
            Ok(())
        }

        /// A note on it. Writes it, if present; absent otherwise.
        pub fn note(&self, write: &mut DiplomatWrite) -> Option<()> {
            crate::write_optional(write, self.0.note.as_deref())
        }

        /// Sets a note on it.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_note(&mut self, note: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.note = Some(crate::text(note)?.to_owned());
            Ok(())
        }

        /// Clears a note on it.
        pub fn clear_note(&mut self) {
            self.0.note = None;
        }

        /// The language the apps show the group in, as a BCP 47 tag; blank text is none. Writes it,
        /// if present; absent otherwise.
        pub fn language(&self, write: &mut DiplomatWrite) -> Option<()> {
            crate::write_optional(write, self.0.language.as_deref())
        }

        /// Sets the language the apps show the group in, as a BCP 47 tag; blank text is none.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_language(&mut self, language: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.language = Some(crate::text(language)?.to_owned());
            Ok(())
        }

        /// Clears the language the apps show the group in, as a BCP 47 tag; blank text is none.
        pub fn clear_language(&mut self) {
            self.0.language = None;
        }
    }

    /// One payment of a settlement: `sender` pays `amount` to `receiver`.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosPayment(pub(crate) eranos_bindings::Payment);

    impl EranosPayment {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The member who pays, as their identifier.
        pub fn sender(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.sender);
        }

        /// The member who is paid, as their identifier.
        pub fn receiver(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.receiver);
        }

        /// The amount, in the group currency.
        #[must_use]
        pub fn amount<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.amount)
        }
    }

    /// A place to send a member money: a bank account or a payment-app username, with a label.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosPaymentAccount(pub(crate) eranos_bindings::PaymentAccount);

    impl EranosPaymentAccount {
        /// A new `EranosPaymentAccount` from its required fields; every other field starts absent,
        /// empty, or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            name: &DiplomatStr,
            details: &EranosPaymentAccountDetails,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::PaymentAccount {
                name: crate::text(name)?.to_owned(),
                details: details.0.clone(),
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The label: "Main account".
        pub fn name(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.name);
        }

        /// Sets the label: "Main account".
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_name(&mut self, name: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(name)?.clone_into(&mut self.0.name);
            Ok(())
        }

        /// The IBAN or the username.
        #[must_use]
        pub fn details<'object>(&'object self) -> &'object EranosPaymentAccountDetails {
            EranosPaymentAccountDetails::transparent_convert(&self.0.details)
        }

        /// Sets the IBAN or the username.
        pub fn set_details(&mut self, details: &EranosPaymentAccountDetails) {
            self.0.details.clone_from(&details.0);
        }
    }

    /// Where a member can be paid, without its label.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosPaymentAccountDetails(pub(crate) eranos_bindings::PaymentAccountDetails);

    impl EranosPaymentAccountDetails {
        /// A bank account.
        ///
        /// The library parses the IBAN, which it writes without spaces and in capitals, and fills
        /// its country code.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `PaymentAccount` for text that is not an IBAN, and of the
        /// kind `InvalidText` for text that is not UTF-8.
        pub fn create_iban(iban: &DiplomatStr) -> Result<Box<Self>, Box<EranosError>> {
            eranos_bindings::iban_parse(crate::text(iban)?)
                .map(|eranos_bindings::Iban { iban, country_code }| {
                    Box::new(Self(eranos_bindings::PaymentAccountDetails::Iban {
                        iban,
                        country_code,
                    }))
                })
                .map_err(crate::failed)
        }

        /// A username in a payment app.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create_username(username: &DiplomatStr) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(
                eranos_bindings::PaymentAccountDetails::Username {
                    username: crate::text(username)?.to_owned(),
                },
            )))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosPaymentAccountDetails` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosPaymentAccountDetailsKind {
            match &self.0 {
                eranos_bindings::PaymentAccountDetails::Iban { .. } => {
                    EranosPaymentAccountDetailsKind::Iban
                }
                eranos_bindings::PaymentAccountDetails::Username { .. } => {
                    EranosPaymentAccountDetailsKind::Username
                }
            }
        }

        /// The two-letter code of the IBAN's country: "RO". Present in the kind `Iban` alone.
        /// Writes it, if present; absent otherwise.
        pub fn country_code(&self, write: &mut DiplomatWrite) -> Option<()> {
            match &self.0 {
                eranos_bindings::PaymentAccountDetails::Iban { country_code, .. } => {
                    crate::write_optional(write, Some(country_code))
                }
                eranos_bindings::PaymentAccountDetails::Username { .. } => None,
            }
        }

        /// The IBAN, without spaces, in capitals: "RO49AAAA1B31007593840000". Present in the kind
        /// `Iban` alone. Writes it, if present; absent otherwise.
        pub fn iban(&self, write: &mut DiplomatWrite) -> Option<()> {
            match &self.0 {
                eranos_bindings::PaymentAccountDetails::Iban { iban, .. } => {
                    crate::write_optional(write, Some(iban))
                }
                eranos_bindings::PaymentAccountDetails::Username { .. } => None,
            }
        }

        /// The username, without surrounding whitespace. Present in the kind `Username` alone.
        /// Writes it, if present; absent otherwise.
        pub fn username(&self, write: &mut DiplomatWrite) -> Option<()> {
            match &self.0 {
                eranos_bindings::PaymentAccountDetails::Username { username, .. } => {
                    crate::write_optional(write, Some(username))
                }
                eranos_bindings::PaymentAccountDetails::Iban { .. } => None,
            }
        }
    }

    /// The kinds of `EranosPaymentAccountDetails`.
    #[derive(Debug)]
    pub enum EranosPaymentAccountDetailsKind {
        /// A bank account.
        Iban,
        /// A username in a payment app.
        Username,
    }

    /// A list of `EranosPaymentAccount` records.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosPaymentAccountList(pub(crate) Vec<eranos_bindings::PaymentAccount>);

    impl EranosPaymentAccountList {
        /// An empty list.
        #[must_use]
        pub fn create() -> Box<Self> {
            Box::new(Self(Vec::new()))
        }

        /// Adds a copy of `element` at the end.
        pub fn push(&mut self, element: &EranosPaymentAccount) {
            self.0.push(element.0.clone());
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosPaymentAccount> {
            self.0
                .get(index)
                .map(EranosPaymentAccount::transparent_convert)
        }
    }

    /// A list of `EranosPayment` records.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosPaymentList(pub(crate) Vec<eranos_bindings::Payment>);

    impl EranosPaymentList {
        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosPayment> {
            self.0.get(index).map(EranosPayment::transparent_convert)
        }
    }

    /// A phone number, in the two forms the library writes it in.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosPhoneNumber(pub(crate) eranos_bindings::PhoneNumber);

    impl EranosPhoneNumber {
        /// The phone number written `text`, in E.164 form and in international form.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Contact` for text that is not a phone number, and of the
        /// kind `InvalidText` for text that is not UTF-8.
        pub fn parse(text: &DiplomatStr) -> Result<Box<Self>, Box<EranosError>> {
            eranos_bindings::phone_number_parse(crate::text(text)?)
                .map(|value| Box::new(Self(value)))
                .map_err(crate::failed)
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The number in E.164 form: "+40712345678".
        pub fn e164(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.e164);
        }

        /// The number in international form, grouped as its country groups it: "+40 712 345 678".
        pub fn international(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.international);
        }
    }

    /// The payments that settle every balance.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosSettlementPlan(pub(crate) eranos_bindings::SettlementPlan);

    impl EranosSettlementPlan {
        /// The payments, ordered by payer and then by recipient.
        #[must_use]
        pub fn payments<'object>(&'object self) -> &'object EranosPaymentList {
            EranosPaymentList::transparent_convert(&self.0.payments)
        }

        /// The strategy that produced them: the one asked for, or, for the adaptive strategy, the
        /// one whose plan it chose.
        #[must_use]
        pub fn strategy(&self) -> EranosSettlementStrategy {
            self.0.strategy.into()
        }
    }

    /// How balances turn into payments.
    #[derive(Debug)]
    #[diplomat::enum_convert(eranos_bindings::SettlementStrategy)]
    pub enum EranosSettlementStrategy {
        /// The fewest payments while at most 20 balances are left after exact opposites pay each
        /// other, the greedy plan beyond; the settlement names the strategy whose plan it is.
        Adaptive,
        /// The fewest payments possible.
        MinimumTransfers,
        /// The largest debtor pays the largest creditor, repeatedly, after exact opposites pay each
        /// other where that saves a payment.
        Greedy,
        /// Everyone pays back the people who paid for them.
        Direct,
    }

    /// How an amount divides among members.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosSplit(pub(crate) eranos_bindings::Split);

    impl EranosSplit {
        /// Every member pays the same.
        #[must_use]
        pub fn create_equal(members: &EranosTextList) -> Box<Self> {
            Box::new(Self(eranos_bindings::Split::Equal {
                members: members.0.clone(),
            }))
        }

        /// Every member pays in proportion to their parts.
        #[must_use]
        pub fn create_parts(shares: &EranosMemberPartsList) -> Box<Self> {
            Box::new(Self(eranos_bindings::Split::Parts {
                shares: shares.0.clone(),
            }))
        }

        /// Every member pays a percentage; the percentages add up to 100 %.
        #[must_use]
        pub fn create_percentages(shares: &EranosMemberPercentageList) -> Box<Self> {
            Box::new(Self(eranos_bindings::Split::Percentages {
                shares: shares.0.clone(),
            }))
        }

        /// Every member pays an exact amount; the amounts add up to what they divide.
        #[must_use]
        pub fn create_amounts(shares: &EranosMemberAmountList) -> Box<Self> {
            Box::new(Self(eranos_bindings::Split::Amounts {
                shares: shares.0.clone(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosSplit` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosSplitKind {
            match &self.0 {
                eranos_bindings::Split::Equal { .. } => EranosSplitKind::Equal,
                eranos_bindings::Split::Parts { .. } => EranosSplitKind::Parts,
                eranos_bindings::Split::Percentages { .. } => EranosSplitKind::Percentages,
                eranos_bindings::Split::Amounts { .. } => EranosSplitKind::Amounts,
            }
        }

        /// The amount of every member. Present in the kind `Amounts` alone.
        #[must_use]
        pub fn amounts_shares<'object>(&'object self) -> Option<&'object EranosMemberAmountList> {
            match &self.0 {
                eranos_bindings::Split::Amounts { shares, .. } => {
                    Some(EranosMemberAmountList::transparent_convert(shares))
                }
                eranos_bindings::Split::Equal { .. }
                | eranos_bindings::Split::Parts { .. }
                | eranos_bindings::Split::Percentages { .. } => None,
            }
        }

        /// The members, as identifiers. Present in the kind `Equal` alone.
        #[must_use]
        pub fn members<'object>(&'object self) -> Option<&'object EranosTextList> {
            match &self.0 {
                eranos_bindings::Split::Equal { members, .. } => {
                    Some(EranosTextList::transparent_convert(members))
                }
                eranos_bindings::Split::Parts { .. }
                | eranos_bindings::Split::Percentages { .. }
                | eranos_bindings::Split::Amounts { .. } => None,
            }
        }

        /// The parts of every member. Present in the kind `Parts` alone.
        #[must_use]
        pub fn parts_shares<'object>(&'object self) -> Option<&'object EranosMemberPartsList> {
            match &self.0 {
                eranos_bindings::Split::Parts { shares, .. } => {
                    Some(EranosMemberPartsList::transparent_convert(shares))
                }
                eranos_bindings::Split::Equal { .. }
                | eranos_bindings::Split::Percentages { .. }
                | eranos_bindings::Split::Amounts { .. } => None,
            }
        }

        /// The percentage of every member. Present in the kind `Percentages` alone.
        #[must_use]
        pub fn percentages_shares<'object>(
            &'object self,
        ) -> Option<&'object EranosMemberPercentageList> {
            match &self.0 {
                eranos_bindings::Split::Percentages { shares, .. } => {
                    Some(EranosMemberPercentageList::transparent_convert(shares))
                }
                eranos_bindings::Split::Equal { .. }
                | eranos_bindings::Split::Parts { .. }
                | eranos_bindings::Split::Amounts { .. } => None,
            }
        }

        /// The identifiers of the members the split divides among, in the order it lists them.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `Id` for an identifier that is not one.
        pub fn participants(&self) -> Result<Box<EranosTextList>, Box<EranosError>> {
            eranos_bindings::split_members(&self.0)
                .map(|members| Box::new(EranosTextList(members)))
                .map_err(crate::failed)
        }
    }

    /// The kinds of `EranosSplit`.
    #[derive(Debug)]
    pub enum EranosSplitKind {
        /// Every member pays the same.
        Equal,
        /// Every member pays in proportion to their parts.
        Parts,
        /// Every member pays a percentage; the percentages add up to 100 %.
        Percentages,
        /// Every member pays an exact amount; the amounts add up to what they divide.
        Amounts,
    }

    /// The group's totals: overall, per member, per category, and per member per category, all in
    /// the group currency.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosSummary(pub(crate) eranos_bindings::Summary);

    impl EranosSummary {
        /// What the group spent.
        #[must_use]
        pub fn total_spent<'object>(&'object self) -> &'object EranosMoney {
            EranosMoney::transparent_convert(&self.0.total_spent)
        }

        /// The totals of every member.
        #[must_use]
        pub fn members<'object>(&'object self) -> &'object EranosMemberSummaryList {
            EranosMemberSummaryList::transparent_convert(&self.0.members)
        }

        /// The total of every category.
        #[must_use]
        pub fn category_totals<'object>(&'object self) -> &'object EranosCategoryTotalList {
            EranosCategoryTotalList::transparent_convert(&self.0.category_totals)
        }

        /// The totals per category of every member.
        #[must_use]
        pub fn member_category_totals<'object>(
            &'object self,
        ) -> &'object EranosMemberCategoryTotalsList {
            EranosMemberCategoryTotalsList::transparent_convert(&self.0.member_category_totals)
        }

        /// The totals of the member with the identifier `member`: all zero, and settled, for a
        /// member without entries.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn member(
            &self,
            member: &DiplomatStr,
        ) -> Result<Box<EranosMemberSummary>, Box<EranosError>> {
            Ok(Box::new(EranosMemberSummary(
                self.0.member(crate::text(member)?),
            )))
        }

        /// The spending in the category with the identifier `category`: zero for a category without
        /// expenses.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn category_total(
            &self,
            category: &DiplomatStr,
        ) -> Result<Box<EranosMoney>, Box<EranosError>> {
            Ok(Box::new(EranosMoney(
                self.0.category_total(crate::text(category)?),
            )))
        }

        /// The share of the member with the identifier `member` of the spending in the category
        /// with the identifier `category`: zero when they have none there.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn member_category_total(
            &self,
            member: &DiplomatStr,
            category: &DiplomatStr,
        ) -> Result<Box<EranosMoney>, Box<EranosError>> {
            Ok(Box::new(EranosMoney(self.0.member_category_total(
                crate::text(member)?,
                crate::text(category)?,
            ))))
        }
    }

    /// How a tip is shared among the participants.
    #[derive(Debug)]
    #[diplomat::enum_convert(eranos_bindings::TipDistribution)]
    pub enum EranosTipDistribution {
        /// In proportion to each participant's share of the amount.
        Proportional,
        /// The same for every participant with a share of the amount above zero.
        Equal,
    }

    /// A tip on top of an expense, covered by its payers.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosTipRule(pub(crate) eranos_bindings::TipRule);

    impl EranosTipRule {
        /// A new `EranosTipRule` from its required fields; every other field starts absent, empty,
        /// or at its default.
        #[must_use]
        pub fn create(value: &EranosTipValue, distribution: EranosTipDistribution) -> Box<Self> {
            Box::new(Self(eranos_bindings::TipRule {
                value: value.0.clone(),
                distribution: distribution.into(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// How the tip is expressed.
        #[must_use]
        pub fn value<'object>(&'object self) -> &'object EranosTipValue {
            EranosTipValue::transparent_convert(&self.0.value)
        }

        /// Sets how the tip is expressed.
        pub fn set_value(&mut self, value: &EranosTipValue) {
            self.0.value.clone_from(&value.0);
        }

        /// How the tip is shared.
        #[must_use]
        pub fn distribution(&self) -> EranosTipDistribution {
            self.0.distribution.into()
        }

        /// Sets how the tip is shared.
        pub fn set_distribution(&mut self, distribution: EranosTipDistribution) {
            self.0.distribution = distribution.into();
        }

        /// The no-tip rule, which an expense without a tip has: 0 % of the amount, shared
        /// proportionally.
        #[must_use]
        pub fn none() -> Box<Self> {
            Box::new(Self(eranos_bindings::tip_rule_none()))
        }
    }

    /// How a tip is expressed.
    #[diplomat::opaque]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosTipValue(pub(crate) eranos_bindings::TipValue);

    impl EranosTipValue {
        /// A percentage of the expense's amount.
        #[must_use]
        pub fn create_percentage(basis_points: i32) -> Box<Self> {
            Box::new(Self(eranos_bindings::TipValue::Percentage { basis_points }))
        }

        /// A fixed amount in the expense's currency.
        #[must_use]
        pub fn create_fixed(amount: &EranosMoney) -> Box<Self> {
            Box::new(Self(eranos_bindings::TipValue::Fixed {
                amount: amount.0.clone(),
            }))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// Which kind of `EranosTipValue` it is.
        #[must_use]
        pub const fn kind(&self) -> EranosTipValueKind {
            match &self.0 {
                eranos_bindings::TipValue::Percentage { .. } => EranosTipValueKind::Percentage,
                eranos_bindings::TipValue::Fixed { .. } => EranosTipValueKind::Fixed,
            }
        }

        /// The amount. Present in the kind `Fixed` alone.
        #[must_use]
        pub fn amount<'object>(&'object self) -> Option<&'object EranosMoney> {
            match &self.0 {
                eranos_bindings::TipValue::Fixed { amount, .. } => {
                    Some(EranosMoney::transparent_convert(amount))
                }
                eranos_bindings::TipValue::Percentage { .. } => None,
            }
        }

        /// The percentage, in basis points: 1 000 for 10 %. Present in the kind `Percentage` alone.
        #[must_use]
        pub const fn basis_points(&self) -> Option<i32> {
            match &self.0 {
                eranos_bindings::TipValue::Percentage { basis_points, .. } => Some(*basis_points),
                eranos_bindings::TipValue::Fixed { .. } => None,
            }
        }
    }

    /// The kinds of `EranosTipValue`.
    #[derive(Debug)]
    pub enum EranosTipValueKind {
        /// A percentage of the expense's amount.
        Percentage,
        /// A fixed amount in the expense's currency.
        Fixed,
    }

    /// Money one member paid another, such as a repayment.
    #[diplomat::opaque_mut]
    #[diplomat::transparent_convert]
    #[derive(Debug)]
    pub struct EranosTransfer(pub(crate) eranos_bindings::Transfer);

    impl EranosTransfer {
        /// A new `EranosTransfer` from its required fields; every other field starts absent, empty,
        /// or at its default.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn create(
            id: &DiplomatStr,
            sender: &DiplomatStr,
            receiver: &DiplomatStr,
            cost: &EranosCost,
            date: EranosCalendarDate,
        ) -> Result<Box<Self>, Box<EranosError>> {
            Ok(Box::new(Self(eranos_bindings::Transfer {
                id: crate::text(id)?.to_owned(),
                sender: crate::text(sender)?.to_owned(),
                receiver: crate::text(receiver)?.to_owned(),
                cost: cost.0.clone(),
                date: date.into(),
                time: None,
                note: None,
            })))
        }

        /// A copy of `object`, which lives apart from what lends it, and none of none.
        #[must_use]
        pub fn copy(object: Option<&Self>) -> Option<Box<Self>> {
            Some(Box::new(Self(object?.0.clone())))
        }

        /// The identifier, which the app gives: its own, or one `identifier_generate` returns.
        pub fn id(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.id);
        }

        /// Sets the identifier, which the app gives: its own, or one `identifier_generate` returns.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_id(&mut self, id: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(id)?.clone_into(&mut self.0.id);
            Ok(())
        }

        /// The member who paid, as their identifier.
        pub fn sender(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.sender);
        }

        /// Sets the member who paid, as their identifier.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_sender(&mut self, sender: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(sender)?.clone_into(&mut self.0.sender);
            Ok(())
        }

        /// The member who was paid, as their identifier.
        pub fn receiver(&self, write: &mut DiplomatWrite) {
            crate::write_text(write, &self.0.receiver);
        }

        /// Sets the member who was paid, as their identifier.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_receiver(&mut self, receiver: &DiplomatStr) -> Result<(), Box<EranosError>> {
            crate::text(receiver)?.clone_into(&mut self.0.receiver);
            Ok(())
        }

        /// What was paid.
        #[must_use]
        pub fn cost<'object>(&'object self) -> &'object EranosCost {
            EranosCost::transparent_convert(&self.0.cost)
        }

        /// Sets what was paid.
        pub fn set_cost(&mut self, cost: &EranosCost) {
            self.0.cost.clone_from(&cost.0);
        }

        /// The day it was paid.
        #[must_use]
        pub fn date(&self) -> EranosCalendarDate {
            self.0.date.into()
        }

        /// Sets the day it was paid.
        pub fn set_date(&mut self, date: EranosCalendarDate) {
            self.0.date = date.into();
        }

        /// The time of day it was paid.
        #[must_use]
        pub fn time(&self) -> Option<EranosTimeOfDay> {
            self.0.time.map(Into::into)
        }

        /// Sets the time of day it was paid.
        pub fn set_time(&mut self, time: EranosTimeOfDay) {
            self.0.time = Some(time.into());
        }

        /// Clears the time of day it was paid.
        pub const fn clear_time(&mut self) {
            self.0.time = None;
        }

        /// A note on the transfer. Writes it, if present; absent otherwise.
        pub fn note(&self, write: &mut DiplomatWrite) -> Option<()> {
            crate::write_optional(write, self.0.note.as_deref())
        }

        /// Sets a note on the transfer.
        ///
        /// # Errors
        ///
        /// [`EranosError`] of the kind `InvalidText` for text that is not UTF-8.
        pub fn set_note(&mut self, note: &DiplomatStr) -> Result<(), Box<EranosError>> {
            self.0.note = Some(crate::text(note)?.to_owned());
            Ok(())
        }

        /// Clears a note on the transfer.
        pub fn clear_note(&mut self) {
            self.0.note = None;
        }
    }

    /// A list of `EranosTransfer` records.
    #[diplomat::opaque]
    #[derive(Debug)]
    pub struct EranosTransferList(pub(crate) Vec<eranos_bindings::Transfer>);

    impl EranosTransferList {
        /// How many records the list holds.
        #[must_use]
        pub const fn len(&self) -> usize {
            self.0.len()
        }

        /// Whether the list holds no record.
        #[must_use]
        pub const fn is_empty(&self) -> bool {
            self.0.is_empty()
        }

        /// The record at `index`, absent past the end.
        #[must_use]
        pub fn get<'object>(&'object self, index: usize) -> Option<&'object EranosTransfer> {
            self.0.get(index).map(EranosTransfer::transparent_convert)
        }
    }
}
