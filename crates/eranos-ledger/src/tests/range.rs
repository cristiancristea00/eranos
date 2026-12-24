//! Totals at the end of the range of an amount. A change past it that was
//! applied in part, a value nobody checked, or a check of a sum that no group
//! ever shows would leave wrong totals, or refuse a change that fits.

use super::*;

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
