//! The expenses and transfers of a group. An entry that names someone or
//! something the group does not hold, a foreign one without its rate, or one
//! that is not taken back whole when it is replaced or removed would leave
//! totals that no longer follow the entries.

use eranos_expense::MemberParts;
use eranos_money::{Cost, Parts};

use super::*;

/// An expense must reference existing members and categories and carry a
/// rate exactly when it is foreign; every refusal leaves the group as it
/// was.
#[test]
fn an_expense_must_fit_the_group() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let stranger = MemberId::new("stranger").unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(stranger),
        |group| group.add_expense(shared("5.00", ana, &[ana, stranger])),
    );
    let missing = CategoryId::new("missing").unwrap();
    let categorised = shared("5.00", ana, &[ana])
        .to_builder()
        .category(missing)
        .build()
        .unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownCategory(missing),
        |group| group.add_expense(categorised),
    );

    // A foreign expense needs a converted cost; one in the group currency
    // must not have one, even at a rate of 1.
    let foreign = Expense::builder(
        "Taxi",
        Money::parse("50.00", CurrencyCode::RON).unwrap(),
        ana,
        Split::equal([ana, bob]),
        day(),
    )
    .build()
    .unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MissingExchangeRate {
            currency: CurrencyCode::RON,
        },
        |group| group.add_expense(foreign.clone()),
    );
    let rated = shared("5.00", ana, &[ana])
        .to_builder()
        .cost(eur("5.00").at(ExchangeRate::ONE))
        .build()
        .unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnexpectedExchangeRate,
        |group| group.add_expense(rated),
    );

    // With its rate, the foreign expense counts in the group currency.
    let converted = foreign
        .to_builder()
        .cost(foreign.amount().at(ExchangeRate::parse("0.2").unwrap()))
        .build()
        .unwrap();
    group.add_expense(converted).unwrap();

    assert_eq!(group.summary().total_spent(), eur("10.00"));
}

/// Adding, replacing, and removing an expense move the totals by exactly
/// the difference, and the incremental totals always equal a rebuild.
#[test]
fn expenses_move_the_totals_incrementally() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let empty = group.ledger.clone();
    let hotel = group
        .add_expense(shared("90.00", ana, &[ana, bob, carol]))
        .unwrap();

    assert_eq!(
        group.summary().member(bob).balance(),
        eranos_ledger::Balance::Owes(eur("30.00"))
    );
    assert_eq!(group.expense(hotel).map(Expense::name), Some("Shared"));
    assert_eq!(
        group
            .expense_shares(hotel)
            .as_ref()
            .map(ExpenseShares::total),
        Some(eur("90.00"))
    );

    // Replacing moves the totals to the new version and returns the old one.
    let cheaper = edited_expense(&group, hotel, |builder| {
        builder
            .cost(eur("60.00"))
            .paid_by(bob)
            .split(Split::equal([ana, bob]))
    });
    let previous = group.replace_expense(cheaper).unwrap();

    assert_eq!(previous.amount(), eur("90.00"));
    assert_eq!(group.summary().total_spent(), eur("60.00"));
    assert_eq!(
        group.summary().member(ana).balance(),
        eranos_ledger::Balance::Owes(eur("30.00"))
    );
    assert_eq!(group.ledger, rebuilt(&group));

    // Removing restores the empty ledger exactly.
    let removed = group.remove_expense(hotel).unwrap();
    assert_eq!(removed.amount(), eur("60.00"));
    assert_eq!(group.ledger, empty);

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownExpense(hotel),
        |group| group.remove_expense(hotel),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownExpense(hotel),
        |group| group.replace_expense(removed.clone()),
    );

    // An entry with a known identifier, such as one synced from another
    // device, is added once.
    group.add_expense(removed.clone()).unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateExpense(hotel),
        |group| group.add_expense(removed),
    );

    assert_eq!(
        group.expenses().map(Expense::id).collect::<Vec<_>>(),
        vec![hotel]
    );
}

/// Transfers move balances, may involve archived members, convert like
/// expenses, and are replaced and removed exactly.
#[test]
fn transfers_move_balances_exactly() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    group
        .add_expense(shared("30.00", ana, &[ana, bob, carol]))
        .unwrap();
    group.archive_member(bob).unwrap();

    let repayment = group.add_transfer(transfer(bob, ana, "10.00")).unwrap();

    assert_eq!(
        group.summary().member(bob).balance(),
        eranos_ledger::Balance::Settled
    );
    assert_eq!(group.transfer_amount(repayment), Some(eur("10.00")));
    assert_eq!(group.transfer(repayment).map(Transfer::sender), Some(bob));

    // A cash repayment in another currency converts with its rate.
    let lei = Money::parse("50.00", CurrencyCode::RON).unwrap();
    let cash = edited_transfer(&group, repayment, |builder| {
        builder
            .cost(lei.at(ExchangeRate::parse("0.2").unwrap()))
            .sender(carol)
    });
    let previous = group.replace_transfer(cash).unwrap();

    assert_eq!(previous.amount(), eur("10.00"));
    assert_eq!(group.transfer_amount(repayment), Some(eur("10.00")));
    assert_eq!(
        group.summary().member(carol).balance(),
        eranos_ledger::Balance::Settled
    );
    assert_eq!(
        group.summary().member(bob).balance(),
        eranos_ledger::Balance::Owes(eur("10.00"))
    );
    assert_eq!(group.ledger, rebuilt(&group));

    // Unknown members, unknown and duplicate transfers are refused.
    let stranger = MemberId::new("stranger").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(stranger),
        |group| group.add_transfer(transfer(ana, stranger, "1.00")),
    );
    let copy = group.transfer(repayment).unwrap().clone();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateTransfer(repayment),
        |group| group.add_transfer(copy),
    );
    let removed = group.remove_transfer(repayment).unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownTransfer(repayment),
        |group| group.remove_transfer(repayment),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownTransfer(repayment),
        |group| group.replace_transfer(removed),
    );

    assert_eq!(group.transfers().len(), 0);
    assert_eq!(group.transfer_amount(repayment), None);
}

/// A transfer would be totalled in the wrong currency if its cost were not
/// checked as an expense's is: a foreign transfer needs its rate, and one in
/// the group currency must not carry one, when it is added or replaced.
#[test]
fn a_transfer_cost_must_suit_the_group_currency() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let lei = || {
        Transfer::builder(
            ana,
            bob,
            Money::parse("100.00", CurrencyCode::RON).unwrap(),
            day(),
        )
        .build()
        .unwrap()
    };
    let missing = ExpenseGroupError::MissingExchangeRate {
        currency: CurrencyCode::RON,
    };

    assert_unchanged(&mut group, &missing, |group| group.add_transfer(lei()));
    let rated = Transfer::builder(
        ana,
        bob,
        eur("25.00").at(ExchangeRate::parse("2").unwrap()),
        day(),
    )
    .build()
    .unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnexpectedExchangeRate,
        |group| group.add_transfer(rated),
    );

    // A replacement is checked the same way.
    let cash = group.add_transfer(transfer(ana, bob, "25.00")).unwrap();
    let unrated = edited_transfer(&group, cash, |builder| builder.cost(lei().cost()));

    assert_unchanged(&mut group, &missing, |group| {
        group.replace_transfer(unrated)
    });
}

/// A currency pegged at par, such as the Bermudian dollar to the US dollar,
/// is still another currency: a local cost in it would be counted as
/// dollars.
#[test]
fn a_pegged_currency_needs_its_rate_even_at_par() {
    let mut group = ExpenseGroup::builder("Bermuda", CurrencyCode::USD)
        .build()
        .unwrap();
    let ana = group.add_member(person("Ana")).unwrap();
    let bermudian_dollars = Money::from_minor_units(5_000, CurrencyCode::BMD);
    let ferry = |cost: Cost| {
        Expense::builder("Ferry", cost, ana, Split::equal([ana]), day())
            .build()
            .unwrap()
    };

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MissingExchangeRate {
            currency: CurrencyCode::BMD,
        },
        |group| group.add_expense(ferry(Cost::from(bermudian_dollars))),
    );
    group
        .add_expense(ferry(bermudian_dollars.at(ExchangeRate::ONE)))
        .unwrap();

    assert_eq!(
        group.summary().total_spent(),
        Money::from_minor_units(5_000, CurrencyCode::USD)
    );
}

/// An expense of more members than a change keeps on the stack would reach
/// the wrong rows, or leave some behind when it is removed: two members pay
/// for twenty, by unequal parts.
#[test]
fn an_expense_of_many_members_moves_every_total_and_goes_whole() {
    let Trip { mut group, .. } = trip();
    let before = group.clone();
    let guests = Vec::from_fn(20, |_| group.add_member(person("Guest")).unwrap());
    let by_parts =
        |members: &[MemberId]| {
            Split::parts(members.iter().zip(1..).map(|(&member, parts)| {
                MemberParts::new(member, Parts::from_whole(parts).unwrap())
            }))
        };
    let party = Expense::builder(
        "Party",
        eur("1234.56"),
        by_parts(&guests[..2]),
        by_parts(&guests),
        day(),
    );
    let party = group.add_expense(party.build().unwrap()).unwrap();

    assert_eq!(group.ledger, rebuilt(&group));

    let shares = group.expense_shares(party).unwrap();
    assert_eq!(shares.members().len(), 20);

    for share in shares.members() {
        let totals = group.summary().member(share.member());
        assert_eq!(
            (totals.paid(), totals.share()),
            (share.paid(), share.share())
        );
    }

    group.remove_expense(party).unwrap();

    assert_eq!(group.ledger, before.ledger);
}
