//! Tests for the running totals. The summary is what the apps show as the
//! group's spending and everyone's balance, and it is never recomputed: a
//! change applied twice, a row left behind at zero, a pair named the wrong
//! way round, a slot reused while a row still names it, or a half-applied
//! change after an overflow would leave the numbers permanently wrong. A
//! balance converted through `FromBalance` keeps its standing.

use std::cmp::Ordering;
use std::mem;

use proptest::collection::vec;
use proptest::prelude::*;

use super::*;

/// The member `number`; members sort by number.
fn member(number: u8) -> MemberId {
    MemberId::new(&format!("member-{number:03}")).unwrap()
}

/// The category `number`; categories sort by number, after Uncategorised.
fn category(number: u8) -> CategoryId {
    CategoryId::new(&format!("category-{number:03}")).unwrap()
}

const fn eur(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

/// The pair of `from` owing or paying `to`.
const fn pair(from: MemberId, to: MemberId) -> MemberPair {
    MemberPair { from, to }
}

/// What one participant of an expense consumed, in minor units.
#[derive(Debug, Clone, Copy)]
struct Share {
    member: MemberId,
    amount: i64,
}

/// The share of `member`: `amount` minor units.
const fn share(member: MemberId, amount: i64) -> Share {
    Share { member, amount }
}

/// The spending of `total` minor units in `category`.
const fn category_total(category: CategoryId, total: i64) -> CategoryTotal {
    CategoryTotal {
        category,
        total: eur(total),
    }
}

/// An expense of `total` paid by `payer` and consumed by `participants`,
/// with the payer owed every other share.
fn expense(total: i64, payer: MemberId, participants: &[Share]) -> ResolvedExpense {
    let unpaid = |member| unpaid_share(member, 0, CurrencyCode::EUR);
    let mut members: BTreeMap<MemberId, MemberShare> = BTreeMap::new();

    set_paid(members.entry(payer).or_insert_with(|| unpaid(payer)), total);

    for &Share { member, amount } in participants {
        set_share(
            members.entry(member).or_insert_with(|| unpaid(member)),
            amount,
        );
    }

    let position = |member| members.keys().position(|&key| member == key).unwrap();
    let debts = participants
        .iter()
        .filter(|participant| participant.member != payer)
        .map(|debtor| Debt::new(position(debtor.member), position(payer), debtor.amount))
        .collect();

    ResolvedExpense::new(members.into_values().collect(), eur(total), eur(0), debts)
}

/// What the expense `resolved`, filed under `category`, adds.
const fn filed(resolved: &ResolvedExpense, category: CategoryId) -> Posting<'_> {
    Posting::Expense { resolved, category }
}

/// What a transfer of `amount` minor units adds.
const fn transfer(members: MemberPair, amount: i64) -> Posting<'static> {
    Posting::Transfer { members, amount }
}

/// The ledger of `postings`, added one by one.
fn ledger_of(postings: &[Posting<'_>]) -> Ledger {
    let mut ledger = Ledger::new(CurrencyCode::EUR);

    for &posting in postings {
        ledger.apply(&Change::Add(posting)).unwrap();
    }

    ledger
}

/// A netted debt with the members it names, as the settlement reads it.
fn netted(ledger: &Ledger) -> Vec<PairDebt> {
    let members: Vec<_> = ledger.summary().members().collect();
    let mut debts: Vec<_> = ledger
        .debts()
        .map(|debt| PairDebt {
            members: pair(members[debt.from()].member(), members[debt.to()].member()),
            amount: debt.amount(),
        })
        .collect();

    debts.sort_by_key(|debt| debt.members);

    debts
}

/// What `from` owes `to`, netted.
const fn debt(from: MemberId, to: MemberId, amount: i64) -> PairDebt {
    PairDebt {
        members: pair(from, to),
        amount,
    }
}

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

/// Removing a category would leave a row behind, or give Uncategorised
/// other totals than if the expenses had always been filed there.
#[test]
fn moving_a_category_equals_filing_its_expenses_there_from_the_start() {
    let (ana, bob) = (member(1), member(2));
    let (food, fuel, rent) = (category(1), category(2), category(3));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let taxi = expense(600, bob, &[share(ana, 600)]);
    let mut moved = ledger_of(&[filed(&lunch, food), filed(&taxi, fuel)]);

    moved.move_category(food, fuel);

    assert_eq!(moved, ledger_of(&[filed(&lunch, fuel), filed(&taxi, fuel)]));

    // A category without totals moves nothing.
    moved.move_category(food, rent);

    assert_eq!(moved, ledger_of(&[filed(&lunch, fuel), filed(&taxi, fuel)]));

    // One that had no totals of its own takes them.
    moved.move_category(fuel, rent);

    assert_eq!(moved, ledger_of(&[filed(&lunch, rent), filed(&taxi, rent)]));
}

/// Pairs would be listed, and payments sorted, by recipient before payer.
#[test]
fn member_pairs_order_by_the_first_member_then_the_second() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    assert!(pair(ana, carol) < pair(bob, ana));
    assert!(pair(ana, bob) < pair(ana, carol));
    assert_eq!(pair(ana, bob).cmp(&pair(ana, bob)), Ordering::Equal);
}

/// A regression witness: with one map keyed by member and category, a
/// member's rows were read from the member's Uncategorised row onwards, so
/// the rows of a category whose identifier sorts before the nil UUID text,
/// such as `-food`, vanished from the member's totals. Uncategorised is
/// listed first, in the group's totals and in each member's.
#[test]
fn a_category_that_sorts_before_uncategorised_keeps_its_rows_and_its_place() {
    let (ana, bob) = (member(1), member(2));
    let food = CategoryId::new("-food").unwrap();
    let fuel = category(1);

    assert!(CategoryId::UNCATEGORISED > food);

    let lunch = expense(1000, ana, &[share(ana, 400), share(bob, 600)]);
    let taxi = expense(300, bob, &[share(ana, 300)]);
    let snack = expense(200, ana, &[share(ana, 200)]);
    let mut ledger = ledger_of(&[
        filed(&lunch, food),
        filed(&taxi, fuel),
        filed(&snack, CategoryId::UNCATEGORISED),
    ]);

    let summary = ledger.summary();

    assert_eq!(
        summary.member_category_totals(ana).collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 200),
            category_total(food, 400),
            category_total(fuel, 300),
        ]
    );
    assert_eq!(
        summary.member_category_totals(bob).collect::<Vec<_>>(),
        [category_total(food, 600)]
    );
    assert_eq!(summary.member_category_total(bob, food), eur(600));
    assert_eq!(
        summary.category_totals().collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 200),
            category_total(food, 1000),
            category_total(fuel, 300),
        ]
    );

    // Removing the category moves its rows to Uncategorised.
    ledger.move_category(food, CategoryId::UNCATEGORISED);

    assert_eq!(
        ledger
            .summary()
            .member_category_totals(bob)
            .collect::<Vec<_>>(),
        [category_total(CategoryId::UNCATEGORISED, 600)]
    );
}

/// A member whose last category total returns to zero would keep a row of
/// that category, and the summary would differ from one that never saw the
/// member's entries there.
#[test]
fn a_category_without_a_members_spending_leaves_them_no_row() {
    let (ana, bob) = (member(1), member(2));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let taxi = expense(600, ana, &[share(ana, 300), share(bob, 300)]);
    let mut ledger = ledger_of(&[filed(&lunch, category(1)), filed(&taxi, category(2))]);

    ledger
        .apply(&Change::Remove(filed(&lunch, category(1))))
        .unwrap();

    assert_eq!(ledger, ledger_of(&[filed(&taxi, category(2))]));
    assert_eq!(ledger.summary().member_category_totals(ana).count(), 1);
    assert_eq!(
        ledger.summary().member_category_total(ana, category(1)),
        eur(0)
    );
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

/// A change that would push any total out of range is refused whole, so the
/// ledger never holds a half-applied entry.
#[test]
fn an_overflowing_change_is_refused_whole() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let big = expense(i64::MAX, ana, &[share(bob, i64::MAX)]);
    let big = filed(&big, CategoryId::UNCATEGORISED);
    let mut ledger = ledger_of(&[big]);
    let before = ledger.clone();

    // A second one would overflow the spending total, and names a member and
    // a category the ledger does not hold.
    let small = expense(1, bob, &[share(ana, 1), share(carol, 0)]);
    let small = filed(&small, category(1));

    assert_eq!(ledger.apply(&Change::Add(small)), Err(MoneyError::Overflow));
    assert_eq!(ledger, before);

    // So would a larger version of an entry; it fits once the big one goes.
    ledger.apply(&Change::Remove(big)).unwrap();
    ledger.apply(&Change::Add(small)).unwrap();

    let with_small = ledger.clone();
    let other = expense(i64::MAX, ana, &[share(carol, i64::MAX)]);

    ledger
        .apply(&Change::Replace {
            previous: small,
            replacement: filed(&other, category(2)),
        })
        .unwrap();

    assert_eq!(ledger.apply(&Change::Add(small)), Err(MoneyError::Overflow));

    ledger
        .apply(&Change::Replace {
            previous: filed(&other, category(2)),
            replacement: small,
        })
        .unwrap();

    assert_eq!(ledger, with_small);
}

/// A removal would leave a balance out of range though every entry was
/// accepted, or a replacement would be refused because the totals without
/// either version are out of range, though those with the new one are not.
#[test]
fn a_change_is_checked_by_the_totals_it_leads_to() {
    let (ana, bob) = (member(1), member(2));
    let sent = |amount| transfer(pair(ana, bob), amount);
    let lunch = expense(3, bob, &[share(ana, 3)]);

    // Ana received the most an amount holds and consumed 0.03; the 0.05 she
    // sent keep her balance in range.
    let mut ledger = ledger_of(&[
        sent(5),
        transfer(pair(bob, ana), i64::MAX),
        filed(&lunch, CategoryId::UNCATEGORISED),
    ]);
    let before = ledger.clone();
    let replaced = |amount| Change::Replace {
        previous: sent(5),
        replacement: sent(amount),
    };

    // Without what she sent, or with 0.02, she would owe too much.
    for change in &[Change::Remove(sent(5)), replaced(2)] {
        assert_eq!(ledger.apply(change), Err(MoneyError::Overflow));
        assert_eq!(ledger, before);
    }

    // With 0.03 she owes exactly the most.
    ledger.apply(&replaced(3)).unwrap();

    assert_eq!(ledger.summary().member(ana).net(), eur(-i64::MAX));
    assert_eq!(netted(&ledger), [debt(ana, bob, i64::MAX)]);
}

/// Every value the ledger keeps is range-checked, including those no group
/// entry can push out of range: a check missing on one would let a new kind
/// of change show a wrong total.
#[test]
fn every_value_is_range_checked() {
    let (ana, bob) = (member(1), member(2));
    let beyond = i128::from(i64::MAX) + 1;
    let lunch = expense(1000, ana, &[share(ana, 400), share(bob, 600)]);
    let valid = Tally {
        ledger: ledger_of(&[filed(&lunch, category(1))]),
    };

    assert!(valid.clone().into_ledger().is_ok());

    let breaks: [fn(&mut Ledger, i128); 8] = [
        |ledger, value| ledger.summary.total_spent = value,
        |ledger, value| ledger.summary.categories.iter_mut().next().unwrap().row = value,
        |ledger, value| first_member(ledger).totals.paid = value,
        |ledger, value| first_member(ledger).totals.share = value,
        |ledger, value| first_member(ledger).totals.sent = value,
        |ledger, value| first_member(ledger).totals.received = value,
        |ledger, value| first_member(ledger).categories[0].total = value,
        |ledger, value| *ledger.pairs.values_mut().next().unwrap() = value,
    ];

    for (position, set) in breaks.into_iter().enumerate() {
        for value in [beyond, -beyond, i128::from(i64::MIN)] {
            let mut tally = valid.clone();
            set(&mut tally.ledger, value);

            assert_eq!(
                tally.into_ledger(),
                Err(MoneyError::Overflow),
                "value {position} at {value}"
            );
        }
    }

    // The net, of totals in range.
    let mut tally = valid;
    let totals = &mut first_member(&mut tally.ledger).totals;

    totals.paid = i128::from(i64::MAX);
    totals.sent = i128::from(i64::MAX);

    assert_eq!(tally.into_ledger(), Err(MoneyError::Overflow));
}

/// The row of the first member of `ledger`.
fn first_member(ledger: &mut Ledger) -> &mut MemberRow {
    &mut ledger.summary.members.iter_mut().next().unwrap().row
}

/// A load or a currency change would be refused for a sum between two
/// entries, in an order the group was not built in, or accepted with a total
/// out of range.
#[test]
fn a_tally_is_checked_after_its_last_entry() {
    let (ana, bob) = (member(1), member(2));
    let most = transfer(pair(ana, bob), i64::MAX);
    let back = transfer(pair(bob, ana), i64::MAX);
    let lunch = expense(1000, bob, &[share(ana, 1000)]);
    let lunch = filed(&lunch, CategoryId::UNCATEGORISED);

    // Bob received the most and paid 10.00; in another order, what Ana
    // consumed takes her balance out of range until the transfer back.
    let mut tally = Tally::new(CurrencyCode::EUR);

    for posting in [lunch, back, most] {
        tally.add(posting);
    }

    assert_eq!(tally.into_ledger(), Ok(ledger_of(&[most, back, lunch])));

    let mut beyond = Tally::new(CurrencyCode::EUR);

    for posting in [most, transfer(pair(ana, bob), 1), back] {
        beyond.add(posting);
    }

    assert_eq!(beyond.into_ledger(), Err(MoneyError::Overflow));
}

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

/// Per-member category totals list only that member's categories,
/// uncategorised first, and never leak another member's rows.
#[test]
fn member_category_totals_list_only_that_member() {
    let (ana, bob) = (member(1), member(2));
    let (food, fuel) = (category(1), category(2));
    let lunch = expense(1000, ana, &[share(ana, 500), share(bob, 500)]);
    let taxi = expense(600, bob, &[share(ana, 600)]);
    let snack = expense(300, ana, &[share(ana, 300)]);

    // The later categories come first, so the order of the rows is not the
    // order the entries came in.
    let ledger = ledger_of(&[
        filed(&taxi, fuel),
        filed(&lunch, food),
        filed(&snack, CategoryId::UNCATEGORISED),
    ]);

    let summary = ledger.summary();

    assert_eq!(
        summary.member_category_totals(ana).collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 300),
            category_total(food, 500),
            category_total(fuel, 600),
        ]
    );
    assert_eq!(
        summary.member_category_totals(bob).collect::<Vec<_>>(),
        [category_total(food, 500)]
    );
    assert_eq!(
        summary.category_totals().collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 300),
            category_total(food, 1000),
            category_total(fuel, 600),
        ]
    );
}

/// A member whose rows lie between other members' would have their list cut
/// short, or padded with a neighbour's rows.
#[test]
fn member_category_totals_list_a_member_between_others_whole() {
    let (ana, bob, carol) = (member(1), member(2), member(3));
    let (food, fuel) = (category(1), category(2));
    let everyone = [share(ana, 200), share(bob, 200), share(carol, 200)];
    let (rent, lunch) = (expense(600, ana, &everyone), expense(600, carol, &everyone));
    let snack = expense(400, bob, &[share(bob, 400)]);
    let ledger = ledger_of(&[
        filed(&rent, CategoryId::UNCATEGORISED),
        filed(&snack, food),
        filed(&lunch, fuel),
    ]);

    let summary = ledger.summary();

    assert_eq!(
        summary.member_category_totals(bob).collect::<Vec<_>>(),
        [
            category_total(CategoryId::UNCATEGORISED, 200),
            category_total(food, 400),
            category_total(fuel, 200),
        ]
    );

    // The members before and after keep their own rows.
    for neighbour in [ana, carol] {
        assert_eq!(
            summary
                .member_category_totals(neighbour)
                .collect::<Vec<_>>(),
            [
                category_total(CategoryId::UNCATEGORISED, 200),
                category_total(fuel, 200),
            ]
        );
    }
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

/// An entry of the randomised test: an expense, whose shares are all equal,
/// or a transfer.
#[derive(Debug, Clone)]
enum RandomEntry {
    Expense {
        payer: u8,
        participants: Vec<u8>,
        each: i64,
        category: u8,
    },
    Transfer {
        from: u8,
        to: u8,
        amount: i64,
    },
}

impl RandomEntry {
    /// Expenses and transfers among eight members and four categories.
    fn any() -> impl Strategy<Value = Self> {
        prop_oneof![
            3 => (0..8_u8, vec(0..8_u8, 1..6), 0..50_i64, 0..4_u8).prop_map(
                |(payer, mut participants, each, category)| {
                    participants.sort_unstable();
                    participants.dedup();
                    Self::Expense { payer, participants, each, category }
                }
            ),
            1 => (0..8_u8, 1..8_u8, 0..50_i64).prop_map(|(from, step, amount)| {
                Self::Transfer { from, to: (from + step) % 8, amount }
            }),
        ]
    }

    /// The expense, resolved, and its category; `None` for a transfer.
    fn resolved(&self) -> Option<Resolved> {
        let Self::Expense {
            payer,
            participants,
            each,
            category: filed_under,
        } = self
        else {
            return None;
        };
        let shares: Vec<Share> = participants
            .iter()
            .map(|&number| share(member(number), *each))
            .collect();
        let total = each * i64::try_from(shares.len()).unwrap();

        Some(Resolved {
            expense: expense(total, member(*payer), &shares),
            category: category(*filed_under),
        })
    }

    /// What the entry adds, `resolved` being its own.
    fn posting<'entry>(&self, resolved: Option<&'entry Resolved>) -> Posting<'entry> {
        match self {
            Self::Expense { .. } => {
                let resolved = resolved.unwrap();
                filed(&resolved.expense, resolved.category)
            }
            Self::Transfer { from, to, amount } => {
                transfer(pair(member(*from), member(*to)), *amount)
            }
        }
    }
}

/// A random expense, resolved, and its category.
#[derive(Debug)]
struct Resolved {
    expense: ResolvedExpense,
    category: CategoryId,
}

/// One step of the randomised test, on an entry chosen by its position among
/// those the ledger holds.
#[derive(Debug, Clone)]
enum Step {
    Add(RandomEntry),
    Remove(usize),
    Replace { position: usize, entry: RandomEntry },
    MoveCategory { from: u8, to: u8 },
}

impl Step {
    fn any() -> impl Strategy<Value = Self> {
        prop_oneof![
            4 => RandomEntry::any().prop_map(Self::Add),
            3 => any::<usize>().prop_map(Self::Remove),
            2 => (any::<usize>(), RandomEntry::any())
                .prop_map(|(position, entry)| Self::Replace { position, entry }),
            1 => (0..4_u8, 0..4_u8).prop_map(|(from, to)| Self::MoveCategory { from, to }),
        ]
    }
}

/// The totals of a group as a sum over its entries gives them, in maps keyed
/// by identifier: the simple model of the ledger.
#[derive(Debug, Default, PartialEq, Eq)]
struct Model {
    total_spent: i64,
    paid: BTreeMap<MemberId, i64>,
    share: BTreeMap<MemberId, i64>,
    sent: BTreeMap<MemberId, i64>,
    received: BTreeMap<MemberId, i64>,
    categories: BTreeMap<CategoryKey, i64>,
    member_categories: BTreeMap<MemberId, BTreeMap<CategoryKey, i64>>,
    /// What `from` owes `to`, netted, above zero.
    debts: BTreeMap<MemberPair, i64>,
}

impl Model {
    /// The totals of `entries`.
    fn of(entries: &[RandomEntry]) -> Self {
        let mut model = Self::default();

        for entry in entries {
            let resolved = entry.resolved();

            match entry.posting(resolved.as_ref()) {
                Posting::Expense { resolved, category } => {
                    let category = CategoryKey::new(category);
                    let total = resolved.shares.total.minor_units();

                    model.total_spent += total;
                    *model.categories.entry(category).or_default() += total;

                    for share in &resolved.shares.members {
                        let consumed = share.share;
                        *model.paid.entry(share.member).or_default() += share.paid;
                        *model.share.entry(share.member).or_default() += consumed;
                        *model
                            .member_categories
                            .entry(share.member)
                            .or_default()
                            .entry(category)
                            .or_default() += consumed;
                    }

                    for debt in resolved.debts() {
                        *model.debts.entry(debt.members).or_default() += debt.amount;
                    }
                }
                Posting::Transfer { members, amount } => {
                    *model.sent.entry(members.from).or_default() += amount;
                    *model.received.entry(members.to).or_default() += amount;
                    *model
                        .debts
                        .entry(pair(members.to, members.from))
                        .or_default() += amount;
                }
            }
        }

        let gross = mem::take(&mut model.debts);

        for (&members, &amount) in &gross {
            let net = amount
                - gross
                    .get(&pair(members.to, members.from))
                    .copied()
                    .unwrap_or(0);

            if 0 < net {
                model.debts.insert(members, net);
            }
        }

        for totals in [
            &mut model.paid,
            &mut model.share,
            &mut model.sent,
            &mut model.received,
        ] {
            totals.retain(|_, total| 0 != *total);
        }

        model.categories.retain(|_, total| 0 != *total);

        for categories in model.member_categories.values_mut() {
            categories.retain(|_, total| 0 != *total);
        }

        model
            .member_categories
            .retain(|_, categories| !categories.is_empty());

        model
    }

    /// The totals `ledger` shows.
    fn shown(ledger: &Ledger) -> Self {
        let summary = ledger.summary();
        let column = |read: fn(&MemberSummary) -> Money| {
            summary
                .members()
                .map(|totals| (totals.member(), read(&totals).minor_units()))
                .filter(|&(_, total)| 0 != total)
                .collect()
        };
        let by_category = |totals: &mut dyn Iterator<Item = CategoryTotal>| {
            totals
                .map(|total| {
                    (
                        CategoryKey::new(total.category()),
                        total.total().minor_units(),
                    )
                })
                .collect::<BTreeMap<_, _>>()
        };

        Self {
            total_spent: summary.total_spent().minor_units(),
            paid: column(MemberSummary::paid),
            share: column(MemberSummary::share),
            sent: column(MemberSummary::sent),
            received: column(MemberSummary::received),
            categories: by_category(&mut summary.category_totals()),
            member_categories: summary
                .members()
                .map(|totals| {
                    let member = totals.member();

                    (
                        member,
                        by_category(&mut summary.member_category_totals(member)),
                    )
                })
                .filter(|(_, categories)| !categories.is_empty())
                .collect(),
            debts: netted(ledger)
                .into_iter()
                .map(|debt| (debt.members, debt.amount))
                .collect(),
        }
    }
}

proptest! {
    /// Any sequence of changes would leave totals that differ from a sum
    /// over the entries that remain: a slot given to another member while a
    /// debt or a category's row still names it, or a row that outlives its
    /// last entry. The members and the categories come and go often, since
    /// there are few of them and a third of the steps remove an entry.
    #[test]
    fn a_ledger_equals_the_sum_over_its_entries(steps in vec(Step::any(), 1..60)) {
        let mut ledger = Ledger::new(CurrencyCode::EUR);
        let mut entries: Vec<RandomEntry> = Vec::new();

        for step in steps {
            match step {
                Step::Add(entry) => {
                    let resolved = entry.resolved();
                    ledger.apply(&Change::Add(entry.posting(resolved.as_ref()))).unwrap();
                    entries.push(entry);
                }
                Step::Remove(position) if !entries.is_empty() => {
                    let entry = entries.remove(position % entries.len());
                    let resolved = entry.resolved();

                    ledger.apply(&Change::Remove(entry.posting(resolved.as_ref()))).unwrap();
                }
                Step::Replace { position, entry } if !entries.is_empty() => {
                    let position = position % entries.len();
                    let previous = mem::replace(&mut entries[position], entry);
                    let (resolved, next) = (previous.resolved(), entries[position].resolved());

                    ledger.apply(&Change::Replace {
                        previous: previous.posting(resolved.as_ref()),
                        replacement: entries[position].posting(next.as_ref()),
                    }).unwrap();
                }
                Step::Remove(_) | Step::Replace { .. } => {}
                Step::MoveCategory { from, to } => {
                    ledger.move_category(category(from), category(to));

                    for entry in &mut entries {
                        if let RandomEntry::Expense { category, .. } = entry && from == *category {
                            *category = to;
                        }
                    }
                }
            }

            prop_assert_eq!(Model::shown(&ledger), Model::of(&entries));
        }

        // The same entries, summed in one tally, give an equal ledger, whose
        // slots differ.
        let mut tally = Tally::new(CurrencyCode::EUR);

        for entry in entries.iter().rev() {
            tally.add(entry.posting(entry.resolved().as_ref()));
        }

        prop_assert_eq!(tally.into_ledger().unwrap(), ledger);
    }
}
