//! The group handle: every group call in a synchronous and an asynchronous
//! form, over a group shared between tasks and threads.

use std::sync::Arc;

use eranos::error::ExpenseGroupError;
use eranos::expense_group::{ExpenseGroupReadGuard, ExpenseGroupWriteGuard, SavedExpenseGroup};
use eranos::{ExpenseGroup, ExpenseGroupId, SharedExpenseGroup};
use eranos_expense_group::FORMAT;
use serde::Deserialize;

use crate::cancellation::{Cancellation, cancellable};
use crate::money::{CurrencyChange, CurrencyRate, currency};
use crate::reader::ExpenseGroupReader;
use crate::settlement::{SettlementPlan, SettlementStrategy};
use crate::values::parsed_language;
use crate::writer::ExpenseGroupWriter;
use crate::{EranosError, Text, identifier};

/// What a new group starts with.
#[eranos_glue_macros::mirrored]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NewExpenseGroup {
    /// The identifier, which the app gives: its own, or one
    /// [`identifier_generate`](crate::identifier_generate) returns.
    pub id: Text,
    /// The group's name.
    pub name: Text,
    /// The ISO 4217 code of the group currency, which every total is in.
    pub currency: Text,
    /// A note on it.
    pub note: Option<Text>,
    /// The language the apps show the group in, as a BCP 47 tag; blank
    /// text is none.
    pub language: Option<Text>,
}

/// A group, shared between the tasks and threads of a binding.
///
/// Every group call comes in two forms. The synchronous one locks the group
/// for the call: it waits for the lock where a thread can sleep, and on wasm,
/// whose one thread must not, it fails with
/// [`ExpenseGroupFailure::Busy`](crate::ExpenseGroupFailure::Busy) instead
/// when another call holds the lock; so a call that cannot fail answers its
/// value itself outside wasm, and a `Result` on wasm. The asynchronous one,
/// named with `_async`, returns a `Send + 'static` future that waits for the
/// lock, runs the call, and stops with [`EranosError::Cancelled`] when its
/// [`Cancellation`] is cancelled first. Reads share the lock and changes take
/// it alone, as [`SharedExpenseGroup`] says.
#[derive(Debug, Clone)]
pub struct ExpenseGroupHandle {
    pub(crate) shared: SharedExpenseGroup,
}

impl ExpenseGroupHandle {
    /// A new group with no members and no entries, under the identifier
    /// `group` gives.
    ///
    /// # Errors
    ///
    /// An [`EranosError::Id`] for an identifier the rules refuse,
    /// [`MoneyFailure::UnknownCurrency`](crate::MoneyFailure::UnknownCurrency),
    /// [`ExpenseGroupFailure::EmptyName`](crate::ExpenseGroupFailure::EmptyName),
    /// and
    /// [`LanguageFailure::InvalidLanguage`](crate::LanguageFailure::InvalidLanguage).
    pub fn new(group: &NewExpenseGroup) -> Result<Self, EranosError> {
        let id: ExpenseGroupId = identifier(&group.id)?;
        let language = parsed_language(group.language.as_deref())?;

        let builder =
            ExpenseGroup::builder_with_id(id, group.name.clone(), currency(&group.currency)?)
                .language(language);

        let builder = match &group.note {
            Some(note) => builder.note(note.as_str()),
            None => builder,
        };

        Ok(Self::from(builder.build()?))
    }

    /// The group saved as `json`, loaded through the same checks as the
    /// calls that add its entries.
    ///
    /// # Errors
    ///
    /// [`EranosError::InvalidJson`] for text that is not the saved form, and
    /// the errors of the checks for entries that do not fit together.
    pub fn load(json: &str) -> Result<Self, EranosError> {
        Ok(Self::from(saved(json)?.into_expense_group()?))
    }

    /// The group saved as `json`, loaded as [`load`](Self::load) does: it
    /// reads the text in one step, without yielding, and yields while it
    /// replays the entries.
    ///
    /// # Errors
    ///
    /// As for [`load`](Self::load), and [`EranosError::Cancelled`].
    pub async fn load_async(
        json: String,
        cancellation: Option<Arc<Cancellation>>,
    ) -> Result<Self, EranosError> {
        // The text is read in one step, however long it is, so a cancelled load
        // is refused before it.
        if cancellation
            .as_deref()
            .is_some_and(Cancellation::is_cancelled)
        {
            return Err(EranosError::cancelled());
        }

        let saved = saved(&json)?;
        drop(json);

        let group = cancellable(saved.into_expense_group_async(), cancellation).await??;

        Ok(Self::from(group))
    }

    // --- Reading and changing under one lock ---------------------------------

    /// A read handle, which holds the shared lock until it is released or
    /// dropped, so that its reads see no change in between.
    ///
    /// Any synchronous call on the thread that holds a read handle can wait
    /// forever: a change waits for the handle, which that thread cannot
    /// release meanwhile, and a read waits behind a change another thread
    /// started, which the lock lets turn new reads away. Release or drop the
    /// handle first.
    ///
    /// # Errors
    ///
    /// [`ExpenseGroupFailure::Busy`](crate::ExpenseGroupFailure::Busy) on wasm
    /// while a change holds the lock.
    pub fn read(&self) -> Result<ExpenseGroupReader, EranosError> {
        self.read_lock().map(ExpenseGroupReader::new)
    }

    /// A read handle, as a future that waits for the lock.
    ///
    /// # Errors
    ///
    /// [`EranosError::Cancelled`].
    pub fn read_async(
        &self,
        cancellation: Option<Arc<Cancellation>>,
    ) -> impl Future<Output = Result<ExpenseGroupReader, EranosError>> + Send + 'static {
        let shared = self.shared.clone();

        async move {
            Ok(ExpenseGroupReader::new(
                cancellable(shared.read(), cancellation).await?,
            ))
        }
    }

    /// A write handle, which holds the exclusive lock until it is released or
    /// dropped, so that its reads and changes run with no other call in
    /// between.
    ///
    /// Any synchronous call on the thread that holds a write handle waits
    /// forever: it waits for the handle, which that thread cannot release
    /// meanwhile. Release or drop the handle first.
    ///
    /// # Errors
    ///
    /// [`ExpenseGroupFailure::Busy`](crate::ExpenseGroupFailure::Busy) on wasm
    /// while another call holds the lock.
    pub fn write(&self) -> Result<ExpenseGroupWriter, EranosError> {
        self.write_lock().map(ExpenseGroupWriter::new)
    }

    /// A write handle, as a future that waits for the lock.
    ///
    /// # Errors
    ///
    /// [`EranosError::Cancelled`].
    pub fn write_async(
        &self,
        cancellation: Option<Arc<Cancellation>>,
    ) -> impl Future<Output = Result<ExpenseGroupWriter, EranosError>> + Send + 'static {
        let shared = self.shared.clone();

        async move {
            Ok(ExpenseGroupWriter::new(
                cancellable(shared.write(), cancellation).await?,
            ))
        }
    }

    // --- Locking -------------------------------------------------------------

    /// Runs `read` under the shared lock of a synchronous call.
    pub(crate) fn reading<Answer>(
        &self,
        read: impl FnOnce(&ExpenseGroup) -> Result<Answer, EranosError>,
    ) -> Result<Answer, EranosError> {
        self.read_lock().and_then(|group| read(&group))
    }

    /// Runs `write` under the exclusive lock of a synchronous call.
    pub(crate) fn writing<Answer>(
        &self,
        write: impl FnOnce(&mut ExpenseGroup) -> Result<Answer, EranosError>,
    ) -> Result<Answer, EranosError> {
        self.write_lock().and_then(|mut group| write(&mut group))
    }

    /// Runs `read` under the shared lock of a synchronous call that cannot
    /// fail, waited for where a thread can sleep.
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn reading_unfailing<Answer>(
        &self,
        read: impl FnOnce(&ExpenseGroup) -> Answer,
    ) -> Answer {
        read(&self.shared.read_blocking())
    }

    /// Runs `write` under the exclusive lock of a synchronous call that
    /// cannot fail, waited for where a thread can sleep.
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn writing_unfailing<Answer>(
        &self,
        write: impl FnOnce(&mut ExpenseGroup) -> Answer,
    ) -> Answer {
        write(&mut self.shared.write_blocking())
    }

    /// A future that runs `read` under the shared lock once it has it.
    pub(crate) fn reading_async<Answer: Send + 'static>(
        &self,
        cancellation: Option<Arc<Cancellation>>,
        read: impl FnOnce(&ExpenseGroup) -> Result<Answer, EranosError> + Send + 'static,
    ) -> impl Future<Output = Result<Answer, EranosError>> + Send + 'static {
        let shared = self.shared.clone();

        async move { read(&*cancellable(shared.read(), cancellation).await?) }
    }

    /// A future that runs `write` under the exclusive lock once it has it.
    pub(crate) fn writing_async<Answer: Send + 'static>(
        &self,
        cancellation: Option<Arc<Cancellation>>,
        write: impl FnOnce(&mut ExpenseGroup) -> Result<Answer, EranosError> + Send + 'static,
    ) -> impl Future<Output = Result<Answer, EranosError>> + Send + 'static {
        let shared = self.shared.clone();

        async move { write(&mut *cancellable(shared.write(), cancellation).await?) }
    }

    /// The shared lock of a synchronous call: waited for where a thread can
    /// sleep.
    #[cfg(not(target_family = "wasm"))]
    #[expect(
        clippy::unnecessary_wraps,
        reason = "on wasm the same call fails when the lock is taken"
    )]
    fn read_lock(&self) -> Result<ExpenseGroupReadGuard, EranosError> {
        Ok(self.shared.read_blocking())
    }

    /// The shared lock of a synchronous call: tried, since wasm's one thread
    /// must not wait.
    #[cfg(target_family = "wasm")]
    fn read_lock(&self) -> Result<ExpenseGroupReadGuard, EranosError> {
        self.try_read_lock()
    }

    /// The exclusive lock of a synchronous call: waited for where a thread
    /// can sleep.
    #[cfg(not(target_family = "wasm"))]
    #[expect(
        clippy::unnecessary_wraps,
        reason = "on wasm the same call fails when the lock is taken"
    )]
    fn write_lock(&self) -> Result<ExpenseGroupWriteGuard, EranosError> {
        Ok(self.shared.write_blocking())
    }

    /// The exclusive lock of a synchronous call: tried, since wasm's one
    /// thread must not wait.
    #[cfg(target_family = "wasm")]
    fn write_lock(&self) -> Result<ExpenseGroupWriteGuard, EranosError> {
        self.try_write_lock()
    }

    /// The shared lock, taken without waiting, as a synchronous call takes
    /// it on wasm.
    #[cfg(any(test, target_family = "wasm"))]
    pub(crate) fn try_read_lock(&self) -> Result<ExpenseGroupReadGuard, EranosError> {
        Ok(self.shared.try_read()?)
    }

    /// The exclusive lock, taken without waiting, as a synchronous call
    /// takes it on wasm.
    #[cfg(any(test, target_family = "wasm"))]
    pub(crate) fn try_write_lock(&self) -> Result<ExpenseGroupWriteGuard, EranosError> {
        Ok(self.shared.try_write()?)
    }
}

/// The asynchronous currency change of the group `shared` holds: the change
/// to `currency` at `rates` is checked under the exclusive lock, as the
/// synchronous form checks it, and the change yields while it holds the
/// lock, so a cancellation stops it at its next yield, the group unchanged.
///
/// # Errors
///
/// The library's refusal, and [`EranosError::Cancelled`].
pub(crate) async fn change_currency(
    shared: SharedExpenseGroup,
    currency: String,
    rates: Vec<CurrencyRate>,
    cancellation: Option<Arc<Cancellation>>,
) -> Result<(), EranosError> {
    let mut group = cancellable(shared.write(), cancellation.clone()).await?;

    let change = CurrencyChange::new(&currency, &rates)?;
    let changing = group.change_currency_async(change.currency, &change.rates);
    let changed = cancellable(changing, cancellation).await?;

    drop(group);

    Ok(changed?)
}

/// The asynchronous settlement of the group `shared` holds by `strategy`:
/// the cooperative computation runs under the shared lock, yielding, so a
/// cancellation stops it at its next yield.
///
/// # Errors
///
/// The library's refusal, and [`EranosError::Cancelled`].
pub(crate) async fn settlement(
    shared: SharedExpenseGroup,
    strategy: SettlementStrategy,
    cancellation: Option<Arc<Cancellation>>,
) -> Result<SettlementPlan, EranosError> {
    let group = cancellable(shared.read(), cancellation.clone()).await?;
    let kept = cancellable(group.settlement_async(strategy.to_library()), cancellation).await??;
    let settlement = SettlementPlan::from_library(kept);

    drop(group);

    Ok(settlement)
}

impl From<ExpenseGroup> for ExpenseGroupHandle {
    fn from(group: ExpenseGroup) -> Self {
        Self {
            shared: SharedExpenseGroup::new(group),
        }
    }
}

/// The saved form `json`, read but not yet loaded.
///
/// # Errors
///
/// [`EranosError::InvalidJson`] for text that is not JSON of the saved form,
/// and
/// [`ExpenseGroupFailure::UnsupportedFormat`](crate::ExpenseGroupFailure::UnsupportedFormat)
/// for a saved group of another format.
fn saved(json: &str) -> Result<SavedExpenseGroup, EranosError> {
    serde_json::from_str(json).map_err(|error| {
        // A key of another shape that stands before `format` stops the reader
        // before it learns the format, so a refused text is read again for the
        // format alone; a text that loads is read once.
        unsupported_format(json).unwrap_or_else(|| EranosError::invalid_json(&error))
    })
}

/// The refusal of `json` when it names another format than the library reads.
fn unsupported_format(json: &str) -> Option<EranosError> {
    let NamedFormat { format } = serde_json::from_str(json).ok()?;

    (FORMAT != format).then(|| ExpenseGroupError::UnsupportedFormat { format }.into())
}

/// The format a saved group names, whatever the shape of its other keys.
#[derive(Deserialize)]
struct NamedFormat {
    format: u32,
}

#[cfg(test)]
mod tests;
