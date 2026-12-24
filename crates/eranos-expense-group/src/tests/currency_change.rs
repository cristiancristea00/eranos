//! Changing a group's currency. An entry left in the old currency, a rate
//! that is missing or given twice, or a change dropped halfway would leave
//! totals that add up amounts of two currencies.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use eranos_money::Cost;

use super::*;

/// A currency change re-converts every entry and rewrites the rates, and a
/// missing or repeated rate changes nothing.
#[test]
fn a_currency_change_reconverts_every_entry() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let local = group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();
    let foreign = Expense::builder(
        "Taxi",
        Money::parse("50.00", CurrencyCode::RON)
            .unwrap()
            .at(ExchangeRate::parse("0.2").unwrap()),
        bob,
        Split::equal([ana, bob]),
        day(),
    )
    .build()
    .unwrap();
    let foreign = group.add_expense(foreign).unwrap();
    let repayment = group.add_transfer(transfer(bob, ana, "5.00")).unwrap();
    let eur_to_ron = ExchangeRate::parse("5").unwrap();

    // Moving to the current currency does nothing.
    group.change_currency(CurrencyCode::EUR, &[]).unwrap();

    // Every currency in use needs exactly one rate.
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MissingExchangeRate {
            currency: CurrencyCode::EUR,
        },
        |group| group.change_currency(CurrencyCode::RON, &[]),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateExchangeRate {
            currency: CurrencyCode::EUR,
        },
        |group| {
            group.change_currency(
                CurrencyCode::RON,
                &[
                    CurrencyRate::new(CurrencyCode::EUR, eur_to_ron),
                    CurrencyRate::new(CurrencyCode::EUR, eur_to_ron),
                ],
            )
        },
    );

    group
        .change_currency(
            CurrencyCode::RON,
            &[CurrencyRate::new(CurrencyCode::EUR, eur_to_ron)],
        )
        .unwrap();

    assert_eq!(group.currency(), CurrencyCode::RON);

    // 10.00 EUR became 50.00 RON; the RON taxi is local.
    let ron = |text| Money::parse(text, CurrencyCode::RON).unwrap();
    assert_eq!(group.summary().total_spent(), ron("100.00"));
    assert_eq!(
        group.expense(local).map(Expense::cost),
        Some(eur("10.00").at(eur_to_ron))
    );
    assert_eq!(
        group.expense(foreign).map(Expense::cost),
        Some(Cost::from(ron("50.00")))
    );
    assert_eq!(group.transfer_amount(repayment), Some(ron("25.00")));
    assert_eq!(group.ledger, rebuilt(&group));
}

/// A currency change dropped at one of its yields would leave some entries
/// converted and others not: it changes nothing until it completes.
#[test]
fn a_currency_change_changes_nothing_until_it_completes() {
    // 2 100 entries: the change yields after the 1 024th and the 2 048th.
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();

    for _ in 0..2_000 {
        group.add_expense(shared("1.00", ana, &[ana, bob])).unwrap();
    }

    for _ in 0..100 {
        group.add_transfer(transfer(bob, ana, "0.50")).unwrap();
    }

    let rates = [CurrencyRate::new(CurrencyCode::EUR, two())];
    let mut context = Context::from_waker(Waker::noop());

    for yields in 1..=2 {
        let mut changed = group.clone();

        {
            let call = changed.change_currency_async(CurrencyCode::RON, &rates);
            let mut call = pin!(call.into_future());

            for _ in 0..yields {
                assert!(call.as_mut().poll(&mut context).is_pending());
            }
        }

        assert_eq!(changed, group);
        assert_eq!(changed.ledger, group.ledger);
    }

    // Polled to the end, it yields twice and converts every entry.
    {
        let call = group.change_currency_async(CurrencyCode::RON, &rates);
        let mut call = pin!(call.into_future());

        for _ in 0..2 {
            assert!(call.as_mut().poll(&mut context).is_pending());
        }

        assert_eq!(call.as_mut().poll(&mut context), Poll::Ready(Ok(())));
    }

    assert_eq!(group.currency(), CurrencyCode::RON);
    assert_eq!(
        group.summary().total_spent(),
        Money::parse("4000.00", CurrencyCode::RON).unwrap()
    );
    assert_eq!(group.ledger, rebuilt(&group));
}

/// A currency change needs a rate for the currency of every transfer as
/// well as every expense, or that transfer could not be converted.
#[test]
fn a_currency_change_needs_a_rate_for_every_transfer_too() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();

    let cash = Transfer::builder(
        bob,
        ana,
        Money::parse("100", CurrencyCode::HUF)
            .unwrap()
            .at(ExchangeRate::parse("0.0025").unwrap()),
        day(),
    )
    .build()
    .unwrap();
    group.add_transfer(cash).unwrap();

    // A rate for the euro expense, none for the forint transfer.
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MissingExchangeRate {
            currency: CurrencyCode::HUF,
        },
        |group| {
            group.change_currency(
                CurrencyCode::RON,
                &[CurrencyRate::new(
                    CurrencyCode::EUR,
                    ExchangeRate::parse("5").unwrap(),
                )],
            )
        },
    );
}
