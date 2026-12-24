//! What a change to the ledger moves. A total an entry should not touch, a
//! row or a pair left behind when an entry goes, a debt netted the wrong way
//! round, or a moved debt that is not reported would leave wrong numbers, or
//! a settlement that no longer follows them.

use std::cmp::Ordering;

use super::*;

/// Adding an expense moves every total by exactly its shares: spending,
/// paid, consumed, net, per category, and per member per category.
#[test]
fn an_expense_moves_every_total_by_its_shares() {
    let (ana, bob) = (member(1), member(2));
    let food = category(1);
    let dinner = expense(3000, ana, &[share(ana, 1000), share(bob, 2000)]);
    let ledger = ledger_of(&[filed(&dinner, food)]);

    let summary = ledger.summary();

    assert_eq!(summary.total_spent(), eur(3000));

    // Ana paid 30.00 and consumed 10.00; Bob consumed 20.00.
    assert_eq!(summary.member(ana).paid(), eur(3000));
    assert_eq!(summary.member(ana).share(), eur(1000));
    assert_eq!(summary.member(ana).net(), eur(2000));
    assert_eq!(summary.member(bob).net(), eur(-2000));

    // Categories count the whole total; per member they count the share.
    assert_eq!(summary.category_total(food), eur(3000));
    assert_eq!(summary.category_total(CategoryId::UNCATEGORISED), eur(0));
    assert_eq!(summary.member_category_total(bob, food), eur(2000));

    // Bob owes Ana his share, pairwise.
    assert_eq!(netted(&ledger), [debt(bob, ana, 2000)]);
}

/// Removing an entry is the exact inverse of adding it, and leaves no zero
/// rows behind, so the ledger compares equal to one that never saw it.
#[test]
fn removing_an_entry_restores_the_ledger_exactly() {
    let (ana, bob) = (member(1), member(2));
    let first = expense(3000, ana, &[share(ana, 1500), share(bob, 1500)]);
    let first = filed(&first, CategoryId::UNCATEGORISED);
    let mut ledger = ledger_of(&[first]);
    let before = ledger.clone();

    let second = expense(900, bob, &[share(ana, 450), share(bob, 450)]);
    let second = filed(&second, category(2));
    let repayment = transfer(pair(bob, ana), 700);

    for change in &[
        Change::Add(second),
        Change::Add(repayment),
        Change::Remove(second),
        Change::Remove(repayment),
    ] {
        ledger.apply(change).unwrap();
    }

    assert_eq!(ledger, before);

    // Removing the first as well empties every table.
    ledger.apply(&Change::Remove(first)).unwrap();

    assert_eq!(ledger, Ledger::new(CurrencyCode::EUR));
    assert_eq!(ledger.summary().members().len(), 0);
    assert_eq!(ledger.summary().category_totals().len(), 0);
    assert!(ledger.pairs.is_empty());
}

/// A transfer moves balances but is not spending: sent and received change,
/// totals and categories do not.
#[test]
fn a_transfer_moves_balances_but_not_spending() {
    let (ana, bob) = (member(1), member(2));
    let lunch = expense(2000, ana, &[share(ana, 1000), share(bob, 1000)]);
    let ledger = ledger_of(&[
        filed(&lunch, CategoryId::UNCATEGORISED),
        transfer(pair(bob, ana), 1000),
    ]);

    let summary = ledger.summary();

    assert_eq!(summary.total_spent(), eur(2000));
    assert_eq!(summary.member(bob).sent(), eur(1000));
    assert_eq!(summary.member(ana).received(), eur(1000));

    // Bob's repayment settles both of them, pairwise too.
    assert_eq!(summary.member(ana).balance(), Balance::Settled);
    assert_eq!(summary.member(bob).balance(), Balance::Settled);
    assert_eq!(netted(&ledger), []);
}

/// A foreign amount too small for a minor unit of the group currency adds
/// nothing: a row or a pair kept for it would name the slot of a member
/// without totals, which the next member takes.
#[test]
fn an_entry_that_converts_to_nothing_leaves_no_row() {
    let (ana, bob) = (member(1), member(2));
    let free = expense(0, ana, &[share(ana, 0), share(bob, 0)]);
    let mut ledger = Ledger::new(CurrencyCode::EUR);

    for posting in [filed(&free, category(1)), transfer(pair(ana, bob), 0)] {
        assert_eq!(ledger.apply(&Change::Add(posting)), Ok(false));
        assert_eq!(ledger, Ledger::new(CurrencyCode::EUR));
        assert!(ledger.pairs.is_empty());
        assert_eq!(ledger.apply(&Change::Remove(posting)), Ok(false));
    }
}

/// Pairs would be listed, and payments sorted, by recipient before payer.
#[test]
fn member_pairs_order_by_the_first_member_then_the_second() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    assert!(pair(ana, carol) < pair(bob, ana));
    assert!(pair(ana, bob) < pair(ana, carol));
    assert_eq!(pair(ana, bob).cmp(&pair(ana, bob)), Ordering::Equal);
}

/// Pairs are kept once whichever way the debt runs, so debts in both
/// directions net against each other.
#[test]
fn pair_debts_net_in_both_directions() {
    let (ana, bob) = (member(1), member(2));

    // Bob owes Ana 5.00, and Ana owes Bob 3.00.
    let mut ledger = ledger_of(&[transfer(pair(ana, bob), 500), transfer(pair(bob, ana), 300)]);

    assert_eq!(netted(&ledger), [debt(bob, ana, 200)]);

    // Another 4.00 turns the debt round.
    ledger
        .apply(&Change::Add(transfer(pair(bob, ana), 400)))
        .unwrap();

    assert_eq!(netted(&ledger), [debt(ana, bob, 200)]);
}

/// A plan would be kept though a balance or a debt behind it moved, or
/// computed again after an edit that moved none.
#[test]
fn a_change_says_whether_a_debt_moved() {
    let (ana, bob) = (member(1), member(2));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let dearer = expense(1200, ana, &[share(ana, 600), share(bob, 600)]);

    // Ana's own share grows, and Bob owes what he owed.
    let own = expense(1100, ana, &[share(ana, 600), share(bob, 500)]);
    let alone = expense(700, ana, &[share(ana, 700)]);
    let (food, fuel) = (category(1), category(2));
    let mut ledger = Ledger::new(CurrencyCode::EUR);
    let mut moves = |change| ledger.apply(&change).unwrap();

    assert!(moves(Change::Add(filed(&lunch, food))));
    assert!(!moves(Change::Replace {
        previous: filed(&lunch, food),
        replacement: filed(&lunch, fuel),
    }));
    assert!(!moves(Change::Replace {
        previous: filed(&lunch, fuel),
        replacement: filed(&own, fuel),
    }));
    assert!(moves(Change::Replace {
        previous: filed(&own, fuel),
        replacement: filed(&dearer, fuel),
    }));
    assert!(moves(Change::Remove(filed(&dearer, fuel))));

    // An expense its payer shares with nobody leaves no debt.
    assert!(!moves(Change::Add(filed(&alone, food))));

    // A transfer moves a debt unless it stays as it was.
    let (sent, larger) = (transfer(pair(ana, bob), 100), transfer(pair(ana, bob), 200));
    assert!(moves(Change::Add(sent)));

    for (replacement, moved) in [(sent, false), (larger, true)] {
        assert_eq!(
            moves(Change::Replace {
                previous: sent,
                replacement,
            }),
            moved
        );
    }
}
