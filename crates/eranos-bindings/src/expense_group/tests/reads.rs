//! What a handle answers. A new group without what it starts with, a read
//! whose two forms differ, a settlement refused in one form alone, or a clone
//! with a group of its own would show an app two states of one group.

use std::assert_matches;

use eranos::cooperative::block_on;

use super::*;
use crate::{ExpenseGroupFailure, IdFailure, LanguageFailure, MoneyFailure, SettlementFailure};

/// A new group would drop what it starts with, its identifier included,
/// keep a blank note, or start from an identifier, a currency, a
/// name, or a language the library refuses.
#[test]
fn a_new_group_takes_what_it_starts_with() {
    let named = ExpenseGroupHandle::new(&NewExpenseGroup {
        id: "flat-12".into(),
        ..new_group()
    })
    .unwrap();
    assert_eq!(named.id(), "flat-12");

    let generated = new_group();
    let handle = ExpenseGroupHandle::new(&generated).unwrap();

    assert_eq!(handle.id(), &*generated.id);
    assert_eq!(handle.currency(), Currency::from(CurrencyCode::EUR));
    assert_eq!(handle.name(), "Flat");
    assert_eq!(handle.note(), Some("Rent".into()));
    assert_eq!(handle.language(), Some("pt-PT".into()));

    let plain = ExpenseGroupHandle::new(&NewExpenseGroup {
        note: None,
        language: None,
        ..new_group()
    })
    .unwrap();
    assert_eq!(plain.note(), None);
    assert_eq!(plain.language(), None);

    let blank = ExpenseGroupHandle::new(&NewExpenseGroup {
        note: Some(" ".into()),
        language: Some(" ".into()),
        ..new_group()
    })
    .unwrap();
    assert_eq!(blank.language(), None);
    assert_eq!(blank.note(), None);

    let refusals = [
        NewExpenseGroup {
            id: "flat\n12".into(),
            ..new_group()
        },
        NewExpenseGroup {
            currency: "XYZ".into(),
            ..new_group()
        },
        NewExpenseGroup {
            name: " ".into(),
            ..new_group()
        },
        NewExpenseGroup {
            language: Some("not a tag".into()),
            ..new_group()
        },
    ]
    .map(|group| ExpenseGroupHandle::new(&group).unwrap_err());
    assert_matches!(
        refusals,
        [
            EranosError::Id {
                failure: IdFailure::ControlCharacter,
                ..
            },
            EranosError::Money {
                failure: MoneyFailure::UnknownCurrency,
                ..
            },
            EranosError::ExpenseGroup {
                failure: ExpenseGroupFailure::EmptyName,
                ..
            },
            EranosError::Language {
                failure: LanguageFailure::InvalidLanguage,
                ..
            },
        ]
    );
}

/// A read's two forms would answer differently, so an app would show one
/// thing from a background task and another from its main thread.
#[test]
fn every_read_answers_alike_in_both_forms() {
    let flat = flat();
    let handle = &flat.handle;
    let (ana, dinner, food) = (&flat.ana, &flat.dinner, &flat.food);

    assert_eq!(block_on(handle.id_async(None)), Ok(handle.id()));
    assert_eq!(
        block_on(handle.categories_async(None)),
        Ok(handle.categories())
    );
    assert_eq!(
        block_on(handle.category_async(food.clone(), None)),
        handle.category(food)
    );
    assert_eq!(block_on(handle.currency_async(None)), Ok(handle.currency()));
    assert_eq!(block_on(handle.expenses_async(None)), Ok(handle.expenses()));
    assert_eq!(
        block_on(handle.expense_async(dinner.clone(), None)),
        handle.expense(dinner)
    );
    assert_eq!(
        block_on(handle.expense_shares_async(dinner.clone(), None)),
        handle.expense_shares(dinner)
    );
    assert_eq!(block_on(handle.summary_async(None)), Ok(handle.summary()));
    assert_eq!(block_on(handle.members_async(None)), Ok(handle.members()));
    assert_eq!(
        block_on(handle.member_async(ana.clone(), None)),
        handle.member(ana)
    );
    assert_eq!(
        block_on(handle.is_archived_async(ana.clone(), None)),
        handle.is_archived(ana)
    );
    assert_eq!(block_on(handle.name_async(None)), Ok(handle.name()));

    for strategy in [
        SettlementStrategy::Adaptive,
        SettlementStrategy::Direct,
        SettlementStrategy::Greedy,
        SettlementStrategy::MinimumTransfers,
    ] {
        assert_eq!(
            block_on(handle.settlement_async(strategy, None)),
            handle.settlement(strategy)
        );
    }

    let repayment = &flat.repayment;
    assert_eq!(
        block_on(handle.transfers_async(None)),
        Ok(handle.transfers())
    );
    assert_eq!(
        block_on(handle.transfer_async(repayment.clone(), None)),
        handle.transfer(repayment)
    );
    assert_eq!(
        block_on(handle.transfer_amount_async(repayment.clone(), None)),
        handle.transfer_amount(repayment)
    );
    assert_eq!(block_on(handle.note_async(None)), Ok(handle.note()));
    assert_eq!(block_on(handle.language_async(None)), Ok(handle.language()));
    assert_eq!(block_on(handle.save_async(None)), Ok(handle.save()));

    let reader = handle.read().unwrap();
    let async_reader = block_on(handle.read_async(None)).unwrap();

    assert_eq!(async_reader.save(), reader.save());
    assert_eq!(reader.save(), Ok(handle.save()));
}

/// A settlement the solver cannot hold would be reported another way in
/// the asynchronous form, or not at all.
#[test]
fn a_settlement_too_large_to_compute_is_refused_in_both_forms() {
    let hub = owed_by_a_hub(63);
    let strategy = SettlementStrategy::MinimumTransfers;

    for refusal in [
        hub.settlement(strategy),
        block_on(hub.settlement_async(strategy, None)),
    ] {
        assert_matches!(
            refusal,
            Err(EranosError::Settlement {
                failure: SettlementFailure::OutOfMemory { .. },
                ..
            })
        );
    }
}

/// A clone of a handle that held a group of its own would let two parts of
/// an app see different groups.
#[test]
fn every_clone_of_a_handle_shares_one_group() {
    let handle = flat().handle;
    let other = handle.clone();

    other.set_name("Home").unwrap();

    assert_eq!(handle.name(), "Home");
}
