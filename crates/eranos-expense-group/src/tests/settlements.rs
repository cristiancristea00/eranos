//! The settlements a group keeps. A plan kept after a balance or a debt
//! moved would have the wrong members pay, one dropped too early would be
//! computed again for nothing, and one that counted when groups are compared
//! would part two equal groups.

use std::pin::pin;
use std::task::{Context, Poll, Waker};

use eranos_expense::MemberAmount;

use super::*;

/// What every member with an open balance is owed or owes, in member order.
fn open_balances(group: &ExpenseGroup) -> Vec<Money> {
    group
        .summary()
        .members()
        .map(|member| member.net())
        .filter(|net| !net.is_zero())
        .collect()
}

/// A debt between two members can move while every balance stays, and the
/// direct strategy pays each debt: a plan kept over that would have the wrong
/// members pay.
#[test]
fn a_debt_that_moves_without_a_balance_drops_the_plans() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let shares = |first: MemberId, second: MemberId| {
        Split::amounts([
            MemberAmount::new(first, eur("20.00")),
            MemberAmount::new(second, eur("10.00")),
        ])
    };

    // Ana's balance is zero, and debts to her and by her remain.
    let both = shared("30.00", ana, &[ana])
        .to_builder()
        .payers(shares(ana, bob))
        .split(shares(ana, carol))
        .build()
        .unwrap();

    group.add_expense(both.clone()).unwrap();

    let before = open_balances(&group);

    assert_eq!(
        group.settlement(SettlementStrategy::Direct).unwrap().len(),
        3
    );

    let bobs = both
        .to_builder()
        .cost(eur("10.00"))
        .paid_by(bob)
        .split(Split::equal([carol]))
        .build()
        .unwrap();
    group.replace_expense(bobs).unwrap();

    assert_eq!(open_balances(&group), before);
    assert!(!keeps_a_plan(&group));

    let direct = group.settlement(SettlementStrategy::Direct).unwrap();
    assert_eq!(direct.payments()[0].sender(), carol);
    assert_eq!(direct.payments()[0].receiver(), bob);
}

/// A cached settlement is reused until a balance changes, and changes that
/// do not touch balances keep it.
#[test]
fn settlements_are_cached_until_a_balance_changes() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let dinner = group
        .add_expense(shared("30.00", ana, &[ana, bob, carol]))
        .unwrap();

    assert!(!keeps_a_plan(&group));
    assert_eq!(
        group.settlement(SettlementStrategy::Greedy).unwrap().len(),
        2
    );
    assert!(keeps_a_plan(&group));

    // Members and categories move no balance, and neither does an edit of an
    // expense that leaves its cost and shares as they were.
    group.add_member(person("Dan")).unwrap();

    let food = group.add_category(Category::new("Food").unwrap()).unwrap();
    let noted = group.expense(dinner).unwrap().to_builder();

    group
        .replace_expense(noted.note("Tapas").category(food).build().unwrap())
        .unwrap();

    assert!(keeps_a_plan(&group));

    // Another payer of a cost shared alike moves balances.
    let bobs = group.expense(dinner).unwrap().to_builder();
    group
        .replace_expense(bobs.paid_by(bob).build().unwrap())
        .unwrap();

    assert!(!keeps_a_plan(&group));

    let restored = group.expense(dinner).unwrap().to_builder();
    group
        .replace_expense(restored.paid_by(ana).build().unwrap())
        .unwrap();

    assert_eq!(
        group.settlement(SettlementStrategy::Greedy).unwrap().len(),
        2
    );

    // A transfer moves them too, so the next request computes the plan again.
    group.add_transfer(transfer(bob, ana, "10.00")).unwrap();

    assert!(!keeps_a_plan(&group));
    assert_eq!(
        group.settlement(SettlementStrategy::Greedy).unwrap().len(),
        1
    );

    for &strategy in SettlementStrategy::all() {
        assert_eq!(
            group.settlement(strategy).unwrap().payments()[0].sender(),
            carol
        );
    }
}

/// A plan computed asynchronously would be computed again by the
/// synchronous call, or kept after the balances change.
#[test]
fn an_asynchronous_settlement_fills_the_cache_the_synchronous_call_reads() {
    // Sixteen members each paid a different amount for a seventeenth:
    // seventeen open balances, so the exact solver yields once.
    let mut group = ExpenseGroup::builder("Club", CurrencyCode::EUR)
        .build()
        .unwrap();
    let hub = group.add_member(person("Hub")).unwrap();
    let mut last = hub;

    for minor_units in 1..=16 {
        last = group.add_member(person("Member")).unwrap();
        group
            .add_expense(paid_for(cents(minor_units), last, hub))
            .unwrap();
    }

    let strategy = SettlementStrategy::MinimumTransfers;

    {
        let mut context = Context::from_waker(Waker::noop());
        let mut call = pin!(group.settlement_async(strategy).into_future());

        assert!(call.as_mut().poll(&mut context).is_pending());

        let Poll::Ready(Ok(computed)) = call.as_mut().poll(&mut context) else {
            panic!("the plan did not complete after its one yield");
        };
        assert_eq!(computed.len(), 16);
        assert_eq!(computed, group.settlement(strategy).unwrap());
        assert!(keeps_a_plan(&group));
    }

    // Settling the last member's balance clears the cache.
    group.add_transfer(sent(hub, last, cents(16))).unwrap();

    assert_eq!(
        group
            .settlement_async(strategy)
            .complete()
            .map(SettlementPlan::len),
        Ok(15)
    );
}

/// Groups compare by their details and entries, never by their caches.
#[test]
fn equality_ignores_the_caches() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();

    let copy = group.clone();
    group.settlement(SettlementStrategy::Direct).unwrap();

    assert_eq!(group, copy);

    // Any entry difference is a difference.
    let mut other = copy.clone();
    other.add_transfer(transfer(bob, ana, "5.00")).unwrap();

    assert_ne!(group, other);

    let mut archived = copy.clone();
    archived.archive_member(bob).unwrap();

    assert_ne!(copy, archived);
}
