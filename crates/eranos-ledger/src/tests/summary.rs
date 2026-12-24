//! What the apps read from the ledger. A balance on the wrong side, totals
//! that name another member, or ledgers that compare equal while a total or
//! a debt differs would show wrong numbers, or hide that they are wrong.

use super::*;

/// The balance reads the sign of the net: debt is `Owes` with a positive
/// amount, zero is `Settled`, and owed money is `GetsBack`.
#[test]
fn a_balance_reads_the_sign_of_the_net() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let taxi = expense(1200, ana, &[share(bob, 1200)]);
    let ledger = ledger_of(&[filed(&taxi, CategoryId::UNCATEGORISED)]);

    let summary = ledger.summary();

    assert_eq!(summary.member(ana).balance(), Balance::GetsBack(eur(1200)));
    assert_eq!(summary.member(bob).balance(), Balance::Owes(eur(1200)));

    // A member without entries is settled, with zero totals.
    assert_eq!(summary.member(carol).balance(), Balance::Settled);
    assert_eq!(summary.member(carol).paid(), eur(0));

    // The text form the apps may show as is.
    assert_eq!(
        summary.member(ana).balance().to_string(),
        "gets back 12.00 EUR"
    );
    assert_eq!(summary.member(bob).balance().to_string(), "owes 12.00 EUR");
    assert_eq!(Balance::Settled.to_string(), "settled");
}

/// A member's share of one expense is found by member, and an uninvolved
/// member has none.
#[test]
fn expense_shares_look_up_members() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let shares = expense(1000, ana, &[share(ana, 400), share(bob, 600)]).shares;

    assert_eq!(shares.member(bob).map(MemberShare::share), Some(eur(600)));
    assert_eq!(shares.member(ana).map(MemberShare::paid), Some(eur(1000)));
    assert_eq!(shares.member(ana).map(MemberShare::member), Some(ana));
    assert_eq!(shares.member(carol), None);
    assert_eq!(shares.total(), eur(1000));
    assert_eq!(shares.tip(), eur(0));
    assert_eq!(shares.members().len(), 2);
}

/// A member's net total as a screen listing everyone's totals shows it.
#[derive(Debug, PartialEq, Eq)]
struct MemberNet {
    member: MemberId,
    net: Money,
}

/// A screen listing everyone's totals would attribute them to the wrong
/// member, or a looked-up member's totals would name someone else.
#[test]
fn a_member_summary_names_its_member() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let shares = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let ledger = ledger_of(&[filed(&shares, CategoryId::UNCATEGORISED)]);
    let summary = ledger.summary();

    // Every member with totals, in member order.
    assert_eq!(
        summary
            .members()
            .map(|totals| MemberNet {
                member: totals.member(),
                net: totals.net(),
            })
            .collect::<Vec<_>>(),
        [
            MemberNet {
                member: ana,
                net: eur(500),
            },
            MemberNet {
                member: bob,
                net: eur(-500),
            },
        ]
    );

    // One member looked up, with totals or without.
    assert_eq!(summary.member(bob).member(), bob);
    assert_eq!(summary.member(carol).member(), carol);
}

/// Summaries that compared equal while a total differs would let a group's
/// totals drift from its entries unseen: the tests that hold them to a full
/// rebuild rest on this comparison, and so may an app's.
#[test]
fn summaries_that_differ_in_one_total_are_not_equal() {
    let (ana, bob) = (member(1), member(2));
    let (food, fuel) = (category(1), category(2));
    let whole = |payer, eater| expense(1000, payer, &[share(eater, 1000)]);
    let halves = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let (hers, his) = (whole(ana, ana), whole(ana, bob));
    let summary = |postings: &[Posting<'_>]| ledger_of(postings).summary().clone();
    let base = summary(&[filed(&halves, food)]);

    assert_eq!(base, summary(&[filed(&halves, food)]));
    assert_ne!(base, *Ledger::new(CurrencyCode::EUR).summary());

    // The currency alone.
    assert_ne!(
        Ledger::new(CurrencyCode::EUR).summary(),
        Ledger::new(CurrencyCode::USD).summary()
    );

    // The members alone: the same spending in the same category.
    assert_ne!(base, summary(&[filed(&hers, food)]));

    // The categories, and with them each member's.
    assert_ne!(base, summary(&[filed(&halves, fuel)]));

    // What each member spent in each category alone.
    let crossed = [filed(&hers, food), filed(&his, fuel)];
    let straight = [filed(&his, food), filed(&hers, fuel)];
    assert_ne!(summary(&crossed), summary(&straight));

    // The total alone, which no entries leave apart from the categories.
    let mut spent = base.clone();
    spent.total_spent += 1;
    assert_ne!(base, spent);
}

/// Ledgers that compared equal while the debts between members differ would
/// hide that the direct settlement no longer follows the entries.
#[test]
fn ledgers_with_the_same_totals_and_other_debts_are_not_equal() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let around = |members: [MemberId; 3]| {
        let [first, second, third] = members;

        ledger_of(&[
            transfer(pair(first, second), 100),
            transfer(pair(second, third), 100),
            transfer(pair(third, first), 100),
        ])
    };
    let clockwise = around([ana, bob, carol]);
    let the_other_way = around([carol, bob, ana]);

    assert_eq!(clockwise.summary(), the_other_way.summary());
    assert_ne!(clockwise, the_other_way);
    assert_eq!(clockwise, around([bob, carol, ana]));
    assert_ne!(clockwise, ledger_of(&[transfer(pair(ana, bob), 100)]));
}

/// A balance as a crate outside this one converts it.
#[derive(Debug, PartialEq, Eq)]
enum ConvertedBalance {
    Owes(Money),
    Settled,
    GetsBack(Money),
}

impl FromBalance for ConvertedBalance {
    fn owes(amount: Money) -> Self {
        Self::Owes(amount)
    }

    fn settled() -> Self {
        Self::Settled
    }

    fn gets_back(amount: Money) -> Self {
        Self::GetsBack(amount)
    }
}

/// A conversion that called another variant's method would tell a member
/// who is owed money that they owe it.
#[test]
fn a_balance_converts_through_the_method_of_its_variant() {
    assert_eq!(
        ConvertedBalance::from_balance(Balance::Owes(eur(300))),
        ConvertedBalance::Owes(eur(300))
    );
    assert_eq!(
        ConvertedBalance::from_balance(Balance::Settled),
        ConvertedBalance::Settled
    );
    assert_eq!(
        ConvertedBalance::from_balance(Balance::GetsBack(eur(1_200))),
        ConvertedBalance::GetsBack(eur(1_200))
    );
}
