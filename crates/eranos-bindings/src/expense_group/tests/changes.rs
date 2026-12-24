//! Every change of a group, in its synchronous and its asynchronous form. A
//! form that changed the group another way, or let a refusal through as a
//! success, would give an app another group by the call it chose.

use std::assert_matches;

use eranos::cooperative::block_on;

use super::*;
use crate::{ExpenseGroupFailure, MoneyFailure};

/// A category change's two forms would change the group differently.
#[test]
fn categories_change_alike_in_both_forms() {
    let handle = flat().handle;
    let travel = handle.add_category(&new_category("Travel")).unwrap();
    let rent = block_on(handle.add_category_async(new_category("Rent"), None)).unwrap();

    let trips = Category {
        id: travel.clone().into(),
        name: "Trips".into(),
    };
    let home = Category {
        id: rent.clone().into(),
        name: "Home".into(),
    };

    assert_eq!(
        handle.replace_category(&trips).map(|old| old.name),
        Ok("Travel".into())
    );
    assert_eq!(
        block_on(handle.replace_category_async(home.clone(), None)).map(|old| old.name),
        Ok("Rent".into())
    );

    assert_eq!(handle.remove_category(&travel), Ok(trips));
    assert_eq!(block_on(handle.remove_category_async(rent, None)), Ok(home));
    assert_eq!(handle.categories().len(), 2);
}

/// A member change's two forms would change the group differently, and a
/// member either form removed would still read as archived or active.
#[test]
fn members_change_alike_in_both_forms() {
    let handle = flat().handle;
    let carol = handle.add_member(&new_member("Carol")).unwrap();
    let dan = block_on(handle.add_member_async(new_member("Dan"), None)).unwrap();

    let carol_popa = Member {
        id: carol.clone().into(),
        last_name: Some("Popa".into()),
        ..new_member("Carol")
    };
    let dan_popa = Member {
        id: dan.clone().into(),
        last_name: Some("Popa".into()),
        ..new_member("Dan")
    };

    handle.replace_member(&carol_popa).unwrap();
    block_on(handle.replace_member_async(dan_popa.clone(), None)).unwrap();

    handle.archive_member(&carol).unwrap();
    block_on(handle.archive_member_async(dan.clone(), None)).unwrap();

    assert_eq!(
        [
            handle.is_archived(&carol),
            block_on(handle.is_archived_async(dan.clone(), None))
        ],
        [Ok(Some(true)), Ok(Some(true))]
    );

    handle.unarchive_member(&carol).unwrap();
    block_on(handle.unarchive_member_async(dan.clone(), None)).unwrap();

    assert_eq!(
        [
            handle.is_archived(&carol),
            block_on(handle.is_archived_async(dan.clone(), None))
        ],
        [Ok(Some(false)), Ok(Some(false))]
    );

    assert_eq!(handle.remove_member(&carol), Ok(carol_popa));
    assert_eq!(
        block_on(handle.remove_member_async(dan.clone(), None)),
        Ok(dan_popa)
    );

    // A member the group no longer holds is neither archived nor active.
    assert_eq!(
        [
            handle.is_archived(&carol),
            block_on(handle.is_archived_async(dan, None))
        ],
        [Ok(None), Ok(None)]
    );
}

/// An expense change's two forms would change the group differently.
#[test]
fn expenses_change_alike_in_both_forms() {
    let flat = flat();
    let (ana, bob, handle) = (flat.ana.as_str(), flat.bob.as_str(), &flat.handle);

    let lunch = handle
        .add_expense(&new_expense("Lunch", ana, &[ana, bob]))
        .unwrap();
    let supper =
        block_on(handle.add_expense_async(new_expense("Supper", bob, &[ana, bob]), None)).unwrap();

    let late_lunch = Expense {
        id: lunch.clone().into(),
        ..new_expense("Late lunch", ana, &[ana])
    };
    let late_supper = Expense {
        id: supper.clone().into(),
        ..new_expense("Late supper", bob, &[bob])
    };

    assert_eq!(
        handle.replace_expense(&late_lunch).map(|old| old.name),
        Ok("Lunch".into())
    );
    assert_eq!(
        block_on(handle.replace_expense_async(late_supper.clone(), None)).map(|old| old.name),
        Ok("Supper".into())
    );

    assert_eq!(handle.remove_expense(&lunch), Ok(late_lunch));
    assert_eq!(
        block_on(handle.remove_expense_async(supper, None)),
        Ok(late_supper)
    );
    assert_eq!(handle.expenses().len(), 1);
}

/// A transfer change's two forms would change the group differently.
#[test]
fn transfers_change_alike_in_both_forms() {
    let flat = flat();
    let (ana, bob, handle) = (flat.ana.as_str(), flat.bob.as_str(), &flat.handle);

    let first = handle.add_transfer(&new_transfer(ana, bob, 100)).unwrap();
    let second = block_on(handle.add_transfer_async(new_transfer(bob, ana, 200), None)).unwrap();

    let larger_first = Transfer {
        id: first.clone().into(),
        ..new_transfer(ana, bob, 300)
    };
    let larger_second = Transfer {
        id: second.clone().into(),
        ..new_transfer(bob, ana, 400)
    };

    assert_eq!(
        handle.replace_transfer(&larger_first),
        Ok(Transfer {
            id: first.clone().into(),
            ..new_transfer(ana, bob, 100)
        })
    );
    assert_eq!(
        block_on(handle.replace_transfer_async(larger_second.clone(), None)),
        Ok(Transfer {
            id: second.clone().into(),
            ..new_transfer(bob, ana, 200)
        })
    );

    assert_eq!(handle.remove_transfer(&first), Ok(larger_first));
    assert_eq!(
        block_on(handle.remove_transfer_async(second, None)),
        Ok(larger_second)
    );
    assert_eq!(handle.transfers().len(), 1);
}

/// A change of the name, the note, or the language would take effect in one
/// form only, or a blank or absent note or language would stay set.
#[test]
fn the_name_description_and_language_change_alike_in_both_forms() {
    let handle = flat().handle;
    handle.set_name("Home").unwrap();

    assert_eq!(handle.name(), "Home");

    block_on(handle.set_name_async("House".into(), None)).unwrap();

    assert_eq!(handle.name(), "House");

    handle.set_note(Some("Bills"));

    assert_eq!(handle.note(), Some("Bills".into()));

    block_on(handle.set_note_async(None, None)).unwrap();

    assert_eq!(handle.note(), None);

    block_on(handle.set_note_async(Some("Rent".into()), None)).unwrap();

    assert_eq!(handle.note(), Some("Rent".into()));

    handle.set_note(Some(" "));

    assert_eq!(handle.note(), None);

    handle.set_language(Some("ro")).unwrap();

    assert_eq!(handle.language(), Some("ro".into()));

    block_on(handle.set_language_async(None, None)).unwrap();

    assert_eq!(handle.language(), None);

    handle.set_language(Some("ro")).unwrap();
    handle.set_language(Some(" ")).unwrap();

    assert_eq!(handle.language(), None);

    block_on(handle.set_language_async(Some("ro".into()), None)).unwrap();
    block_on(handle.set_language_async(Some(" ".into()), None)).unwrap();

    assert_eq!(handle.language(), None);
}

/// The currency change's two forms would change the group differently, or
/// the asynchronous one would let a refusal through as a success.
#[test]
fn the_currency_changes_alike_in_both_forms() {
    let handle = flat().handle;
    handle.change_currency("RON", &[rate("EUR", "5")]).unwrap();

    assert_eq!(handle.currency(), Currency::from(CurrencyCode::RON));

    block_on(handle.change_currency_async("EUR".into(), Vec::new(), None)).unwrap();

    assert_eq!(handle.currency(), Currency::from(CurrencyCode::EUR));
    assert_eq!(handle.summary().total_spent, euros(3_000));

    let refusals = [
        block_on(handle.change_currency_async("XYZ".into(), Vec::new(), None)).unwrap_err(),
        block_on(handle.change_currency_async("USD".into(), Vec::new(), None)).unwrap_err(),
    ];
    assert_matches!(
        refusals,
        [
            EranosError::Money {
                failure: MoneyFailure::UnknownCurrency,
                ..
            },
            EranosError::ExpenseGroup {
                failure: ExpenseGroupFailure::MissingExchangeRate { .. },
                ..
            },
        ]
    );
    assert_eq!(handle.currency(), Currency::from(CurrencyCode::EUR));
}
