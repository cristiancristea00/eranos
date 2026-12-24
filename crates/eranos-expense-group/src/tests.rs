//! Tests for the group aggregate. The group is the only way the apps change
//! data, so these pin its consistency rules: references are checked, a
//! failed change leaves the group exactly as it was, the incremental totals
//! always equal a full rebuild, archived members follow their rules, cached
//! settlements are dropped exactly when balances change, and a currency
//! change re-converts every entry. The random-operations property drives
//! all of it at once.

use eranos_calendar::CalendarDate;
use eranos_expense::{ExpenseBuilder, MemberAmount, MemberParts, Split};
use eranos_money::{Cost, Parts};
use eranos_transfer::TransferBuilder;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use proptest::prelude::*;

use super::*;

fn eur(text: &str) -> Money {
    Money::parse(text, CurrencyCode::EUR).unwrap()
}

fn day() -> CalendarDate {
    CalendarDate::new(2026, 9, 23).unwrap()
}

fn person(name: &str) -> Member {
    Member::builder(name).build().unwrap()
}

/// A group with three members, and the members in creation order.
struct Trip {
    group: ExpenseGroup,
    ana: MemberId,
    bob: MemberId,
    carol: MemberId,
}

/// A group with three members, in creation order.
fn trip() -> Trip {
    let mut group = ExpenseGroup::builder("Trip", CurrencyCode::EUR)
        .build()
        .unwrap();
    let ana = group.add_member(person("Ana")).unwrap();
    let bob = group.add_member(person("Bob")).unwrap();
    let carol = group.add_member(person("Carol")).unwrap();

    Trip {
        group,
        ana,
        bob,
        carol,
    }
}

fn shared(amount: &str, payer: MemberId, participants: &[MemberId]) -> Expense {
    Expense::builder(
        "Shared",
        eur(amount),
        payer,
        Split::equal(participants.iter().copied()),
        day(),
    )
    .build()
    .unwrap()
}

fn transfer(sender: MemberId, receiver: MemberId, amount: &str) -> Transfer {
    Transfer::builder(sender, receiver, eur(amount), day())
        .build()
        .unwrap()
}

/// A new version of the group's expense `id`, made as an app makes one: the
/// stored expense's builder, changed by `edit`.
fn edited_expense(
    group: &ExpenseGroup,
    id: ExpenseId,
    edit: impl FnOnce(ExpenseBuilder) -> ExpenseBuilder,
) -> Expense {
    edit(group.expense(id).unwrap().to_builder())
        .build()
        .unwrap()
}

/// A new version of the group's transfer `id`, made as an app makes one:
/// the stored transfer's builder, changed by `edit`.
fn edited_transfer(
    group: &ExpenseGroup,
    id: TransferId,
    edit: impl FnOnce(TransferBuilder) -> TransferBuilder,
) -> Transfer {
    edit(group.transfer(id).unwrap().to_builder())
        .build()
        .unwrap()
}

/// The ledger recomputed from scratch from the group's entries, checking
/// that every entry is kept under its own identifier along the way.
fn rebuilt(group: &ExpenseGroup) -> Ledger {
    let mut tally = Tally::new(group.currency);

    for (&id, expense) in &group.expenses {
        assert_eq!(id, expense.id());

        let resolved = resolve_expense(expense, group.currency).unwrap();
        tally.add(posting(&resolved, expense));
    }

    for (&id, transfer) in &group.transfers {
        assert_eq!(id, transfer.id());

        tally.add(transfer_posting(transfer, group.currency).unwrap());
    }

    tally.into_ledger().unwrap()
}

/// Asserts that `change` fails with `expected` and leaves the group,
/// including its derived totals, exactly as it was.
fn assert_unchanged<Returned: std::fmt::Debug>(
    group: &mut ExpenseGroup,
    expected: &ExpenseGroupError,
    change: impl FnOnce(&mut ExpenseGroup) -> Result<Returned, ExpenseGroupError>,
) {
    let before = group.clone();
    let result = change(group);

    assert_eq!(result.err().as_ref(), Some(expected));
    assert_eq!(*group, before);
    assert_eq!(group.ledger, before.ledger);
}

/// A new group starts empty, with its normalised details and an
/// identifier of its own.
#[test]
fn a_new_group_starts_empty() {
    let group = ExpenseGroup::builder("  Lisbon ", CurrencyCode::EUR)
        .note(" ")
        .language(Language::parse("pt-PT").unwrap())
        .build()
        .unwrap();
    let other = ExpenseGroup::builder("Lisbon", CurrencyCode::EUR)
        .build()
        .unwrap();

    assert_ne!(group.id(), other.id());
    assert_eq!(group.name(), "Lisbon");
    assert_eq!(group.note(), None);
    assert_eq!(group.currency(), CurrencyCode::EUR);
    assert_eq!(group.language().map(Language::as_str), Some("pt-PT"));
    assert_eq!(group.members().len(), 0);
    assert_eq!(group.summary().total_spent(), eur("0"));

    // A blank name is refused.
    assert!(
        ExpenseGroup::builder(" ", CurrencyCode::EUR)
            .build()
            .is_err()
    );
}

/// A new group's note would keep stray whitespace, or a note set before a
/// clear, or after it, would end up otherwise than the last call says.
#[test]
fn a_new_group_description_is_trimmed_and_the_last_call_wins() {
    let builder = || ExpenseGroup::builder("Lisbon", CurrencyCode::EUR);
    let described = builder().note("  Weekend \n").build().unwrap();

    assert_eq!(described.note(), Some("Weekend"));

    let set_after = builder().clear_note().note("Weekend").build().unwrap();
    assert_eq!(set_after.note(), Some("Weekend"));

    let cleared_after = builder().note("Weekend").clear_note().build().unwrap();
    assert_eq!(cleared_after.note(), None);
}

/// A group from an app's own store would get another identifier than its
/// key, two groups would share a generated one, or a builder would keep its
/// identifier when it is given another.
#[test]
fn a_new_group_takes_the_identifier_it_is_given() {
    let id = ExpenseGroupId::new("Lisboa · 2026").unwrap();
    let group = ExpenseGroup::builder_with_id(id, "Lisbon", CurrencyCode::EUR)
        .build()
        .unwrap();

    assert_eq!(group.id(), id);

    // Without one, each group generates its own.
    let generated = || {
        ExpenseGroup::builder("Lisbon", CurrencyCode::EUR)
            .build()
            .unwrap()
            .id()
    };
    assert_ne!(generated(), generated());

    // The last call wins.
    let other = ExpenseGroupId::new("zz").unwrap();
    let moved = ExpenseGroup::builder_with_id(id, "Lisbon", CurrencyCode::EUR)
        .id(other)
        .build()
        .unwrap();

    assert_eq!(moved.id(), other);
}

/// Entries from an app's own store would be stored under other identifiers
/// than their keys, or a second entry under a key the group holds would
/// replace the first.
#[test]
fn entries_take_the_identifiers_they_are_given_once() {
    let mut group = ExpenseGroup::builder("Trip", CurrencyCode::EUR)
        .build()
        .unwrap();
    let (ana_id, bob_id) = (MemberId::new("!a").unwrap(), MemberId::new("zz").unwrap());
    let ana = Member::builder_with_id(ana_id, "Ana").build().unwrap();

    assert_eq!(group.add_member(ana), Ok(ana_id));
    assert_eq!(
        group.add_member(Member::builder_with_id(bob_id, "Bob").build().unwrap()),
        Ok(bob_id)
    );

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateMember(ana_id),
        |group| group.add_member(Member::builder_with_id(ana_id, "Anna").build().unwrap()),
    );
    let food_id = CategoryId::new("-food").unwrap();

    assert_eq!(
        group.add_category(Category::with_id(food_id, "Food").unwrap()),
        Ok(food_id)
    );

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(food_id),
        |group| group.add_category(Category::with_id(food_id, "Fuel").unwrap()),
    );
    let dinner_id = ExpenseId::new("Ωmega").unwrap();
    let dinner = || {
        shared("30.00", ana_id, &[ana_id, bob_id])
            .to_builder()
            .id(dinner_id)
            .category(food_id)
    };

    assert_eq!(group.add_expense(dinner().build().unwrap()), Ok(dinner_id));

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateExpense(dinner_id),
        |group| group.add_expense(dinner().name("Lunch").build().unwrap()),
    );
    let repayment_id = TransferId::new("repayment 1").unwrap();
    let repayment = || {
        transfer(bob_id, ana_id, "15.00")
            .to_builder()
            .id(repayment_id)
    };

    assert_eq!(
        group.add_transfer(repayment().build().unwrap()),
        Ok(repayment_id)
    );

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateTransfer(repayment_id),
        |group| group.add_transfer(repayment().note("Again").build().unwrap()),
    );

    // Each is stored under its key, and the books balance.
    assert_eq!(
        group.members().map(Member::id).collect::<Vec<_>>(),
        [ana_id, bob_id]
    );
    assert_eq!(group.expense(dinner_id).map(Expense::name), Some("Shared"));
    assert_eq!(
        group.transfer(repayment_id).map(Transfer::amount),
        Some(eur("15.00"))
    );
    assert!(
        group
            .summary()
            .members()
            .all(|member| member.net().is_zero())
    );
    assert_eq!(&group.ledger, &rebuilt(&group));
}

/// Group details change without touching entries or totals.
#[test]
fn details_change_in_place() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();

    let summary = group.summary().clone();
    group.set_name("Porto").unwrap();
    group.set_note("  Weekend  ");
    group.set_language(Language::parse("en").unwrap());

    assert_eq!(group.name(), "Porto");
    assert_eq!(group.note(), Some("Weekend"));
    assert_eq!(group.language().map(Language::as_str), Some("en"));

    // Clearing works, with blank text or by name, and a blank name is
    // refused.
    group.set_note("");
    group.set_language(None);

    assert_eq!(group.note(), None);
    assert_eq!(group.language(), None);

    group.set_note("Weekend");
    group.clear_note();

    assert_eq!(group.note(), None);
    assert!(group.set_name(" ").is_err());
    assert_eq!(group.name(), "Porto");
    assert_eq!(*group.summary(), summary);
}

/// Members are listed in the order they were built, a replacement keeps a
/// member's identifier, and the same member is added only once.
#[test]
fn members_are_added_replaced_and_listed_in_creation_order() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let ids: Vec<MemberId> = group.members().map(Member::id).collect();

    assert_eq!(ids, vec![ana, bob, carol]);
    assert!(ana < bob && bob < carol);

    // Replacing returns the previous details.
    let robert = group
        .member(bob)
        .unwrap()
        .to_builder()
        .first_name("Robert")
        .build()
        .unwrap();
    let previous = group.replace_member(robert).unwrap();

    assert_eq!(previous.first_name(), "Bob");
    assert_eq!(group.member(bob).map(Member::first_name), Some("Robert"));

    // The same member is added once, under its own identifier.
    let dan = person("Dan");
    assert_eq!(group.add_member(dan.clone()), Ok(dan.id()));

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateMember(dan.id()),
        |group| group.add_member(dan),
    );

    // A member the group does not have cannot be replaced.
    let eve = person("Eve");
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(eve.id()),
        |group| group.replace_member(eve.clone()),
    );

    assert_eq!(group.member(eve.id()), None);
}

/// Archiving keeps a member's history and balance but keeps them out of new
/// expenses, while transfers and replacements that keep them in their role
/// still work; a replacement that made an archived participant a payer, or
/// an archived payer a participant, would give them a new part in an
/// expense they can no longer be asked about.
#[test]
fn an_archived_member_keeps_history_but_joins_no_new_expense() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let dinner = group
        .add_expense(shared("30.00", ana, &[ana, bob, carol]))
        .unwrap();
    let lunch = group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();
    let coffee = group
        .add_expense(shared("6.00", carol, &[ana, bob]))
        .unwrap();

    group.archive_member(carol).unwrap();
    group.archive_member(carol).unwrap();

    assert_eq!(group.is_archived(carol), Some(true));

    // New details keep her archived.
    let renamed = group
        .member(carol)
        .unwrap()
        .to_builder()
        .last_name("Ionescu")
        .build()
        .unwrap();
    group.replace_member(renamed).unwrap();

    assert_eq!(group.is_archived(carol), Some(true));

    // A new expense with Carol is refused.
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.add_expense(shared("5.00", ana, &[ana, carol])),
    );

    // Replacing an expense she was in may keep her in her role: a
    // participant of the dinner, the payer of the coffee.
    let dearer = edited_expense(&group, dinner, |builder| builder.cost(eur("36.00")));
    group.replace_expense(dearer).unwrap();

    let pricier = edited_expense(&group, coffee, |builder| builder.cost(eur("7.00")));
    group.replace_expense(pricier).unwrap();

    // It cannot move her to the other role.
    let paid_by_her = edited_expense(&group, dinner, |builder| builder.paid_by(carol));
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.replace_expense(paid_by_her),
    );
    let shared_with_her = edited_expense(&group, coffee, |builder| {
        builder.split(Split::equal([ana, bob, carol]))
    });
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.replace_expense(shared_with_her),
    );

    // Replacing one she was not in cannot add her.
    let with_her = edited_expense(&group, lunch, |builder| {
        builder.split(Split::equal([ana, bob, carol]))
    });
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.replace_expense(with_her),
    );
    group.remove_expense(lunch).unwrap();

    // She can still settle up.
    group.add_transfer(transfer(carol, ana, "5.00")).unwrap();

    assert_eq!(
        group.summary().member(carol).balance(),
        eranos_ledger::Balance::Settled
    );

    // Unarchived, she joins expenses again.
    group.unarchive_member(carol).unwrap();
    group
        .add_expense(shared("5.00", ana, &[ana, carol]))
        .unwrap();

    assert_eq!(group.ledger, rebuilt(&group));
}

/// A referenced member cannot be removed, and the error lists what still
/// references them; an unreferenced one can.
#[test]
fn only_an_unreferenced_member_can_be_removed() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let dinner = group
        .add_expense(shared("20.00", ana, &[ana, bob]))
        .unwrap();
    let repayment = group.add_transfer(transfer(bob, carol, "1.00")).unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MemberInUse {
            member: bob,
            expenses: vec![dinner],
            transfers: vec![repayment],
        },
        |group| group.remove_member(bob),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MemberInUse {
            member: carol,
            expenses: vec![],
            transfers: vec![repayment],
        },
        |group| group.remove_member(carol),
    );

    // Once the transfer is gone, Carol can be removed.
    group.remove_transfer(repayment).unwrap();

    assert_eq!(
        group
            .remove_member(carol)
            .map(|member| member.first_name().to_owned()),
        Ok("Carol".to_owned())
    );

    let stranger = MemberId::new("stranger").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(stranger),
        |group| group.remove_member(stranger),
    );
}

/// Category names are unique under canonical caseless matching, renames
/// keep that rule, and an unused category is removed.
#[test]
fn categories_keep_unique_names() {
    let Trip { mut group, .. } = trip();
    let food = group.add_category(Category::new("Food").unwrap()).unwrap();
    let fuel = group.add_category(Category::new("Fuel").unwrap()).unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: food },
        |group| group.add_category(Category::new("FOOD").unwrap()),
    );

    // Renaming to its own name in another case is fine; to another's is not.
    let renamed = group.category(food).unwrap().renamed("food").unwrap();
    group.replace_category(renamed).unwrap();

    let clashing = group.category(fuel).unwrap().renamed("Food").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: food },
        |group| group.replace_category(clashing),
    );

    // The same category is added once.
    let again = group.category(fuel).unwrap().renamed("Other").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(fuel),
        |group| group.add_category(again),
    );

    // An unused one goes, and unknown ones are reported.
    let removed = group.remove_category(fuel).unwrap();
    assert_eq!(removed.name(), "Fuel");

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownCategory(fuel),
        |group| group.remove_category(fuel),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownCategory(fuel),
        |group| group.replace_category(removed),
    );

    assert_eq!(
        group.categories().map(Category::id).collect::<Vec<_>>(),
        vec![CategoryId::UNCATEGORISED, food]
    );
    assert_eq!(group.category(food).map(Category::name), Some("food"));
}

/// A group would hold `Straße` and `STRASSE`, or a composed and a
/// decomposed `Café`, as two categories that users see as one.
#[test]
fn category_names_compare_by_canonical_caseless_matching() {
    let Trip { mut group, .. } = trip();
    let street = group
        .add_category(Category::new("Straße").unwrap())
        .unwrap();
    let cafe = group.add_category(Category::new("Café").unwrap()).unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: street },
        |group| group.add_category(Category::new("STRASSE").unwrap()),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName { existing: cafe },
        |group| group.add_category(Category::new("Cafe\u{301}").unwrap()),
    );
}

/// The built-in category would be removed, renamed, or added a second time,
/// leaving expenses with a category the group does not have.
#[test]
fn the_built_in_category_stays() {
    let Trip { mut group, .. } = trip();
    let built_in = group.category(CategoryId::UNCATEGORISED).unwrap().clone();

    assert_eq!(built_in.name(), "Uncategorised");
    assert_eq!(group.categories().len(), 1);

    assert_unchanged(&mut group, &ExpenseGroupError::BuiltInCategory, |group| {
        group.remove_category(CategoryId::UNCATEGORISED)
    });
    let renamed = built_in.renamed("Other").unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::BuiltInCategory, |group| {
        group.replace_category(renamed)
    });
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(CategoryId::UNCATEGORISED),
        |group| group.add_category(built_in),
    );

    // So is another category under its identifier.
    let other = Category::with_id(CategoryId::UNCATEGORISED, "Other").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategory(CategoryId::UNCATEGORISED),
        |group| group.add_category(other),
    );

    // Its name is taken, in any case.
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateCategoryName {
            existing: CategoryId::UNCATEGORISED,
        },
        |group| group.add_category(Category::new("uncategorised").unwrap()),
    );
}

/// Removing a category would lose its expenses' totals, change balances, or
/// drop cached settlements that do not depend on categories.
#[test]
fn removing_a_category_moves_its_expenses_to_uncategorised() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let food = group.add_category(Category::new("Food").unwrap()).unwrap();
    let lunch = Expense::builder("Lunch", eur("20.00"), ana, Split::equal([ana, bob]), day())
        .category(food)
        .build()
        .unwrap();
    let lunch = group.add_expense(lunch).unwrap();

    group
        .add_expense(shared("10.00", bob, &[ana, bob]))
        .unwrap();

    let balances: Vec<_> = group.summary().members().collect();
    group.settlement(SettlementStrategy::Greedy).unwrap();

    assert_eq!(group.summary().category_total(food), eur("20.00"));

    group.remove_category(food).unwrap();

    // The expense and its totals move, per member too.
    assert_eq!(
        group.expense(lunch).map(Expense::category),
        Some(CategoryId::UNCATEGORISED)
    );

    let summary = group.summary();
    assert_eq!(
        summary.category_total(CategoryId::UNCATEGORISED),
        eur("30.00")
    );
    assert_eq!(summary.category_total(food), eur("0"));
    assert_eq!(
        summary.member_category_total(bob, CategoryId::UNCATEGORISED),
        eur("15.00")
    );
    assert_eq!(summary.member_category_totals(bob).count(), 1);

    // Balances, and with them the cached settlement, stay.
    assert_eq!(summary.members().collect::<Vec<_>>(), balances);
    assert!(keeps_a_plan(&group));
    assert_eq!(group.ledger, rebuilt(&group));
}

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

/// Whether `group` keeps the plan of some strategy.
fn keeps_a_plan(group: &ExpenseGroup) -> bool {
    format!("{:?}", group.settlements) != format!("{:?}", Settlements::default())
}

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

/// A change whose totals would overflow, or whose conversion leaves the
/// range of an amount, is refused and leaves the group unchanged.
#[test]
fn an_overflowing_expense_is_refused() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    let huge = || {
        let amount = Money::from_minor_units(i64::MAX, CurrencyCode::EUR);

        Expense::builder("Huge", amount, ana, Split::equal([bob]), day())
            .build()
            .unwrap()
    };

    group.add_expense(huge()).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_expense(huge())
    });
    let foreign = Expense::builder(
        "Foreign",
        huge_in_lei().at(two()),
        ana,
        Split::equal([bob]),
        day(),
    )
    .build()
    .unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_expense(foreign)
    });
}

/// Archiving or unarchiving someone who is not a member is an error, not a
/// silent no-op that would hide a stale identifier.
#[test]
fn only_members_are_archived_or_unarchived() {
    let Trip { mut group, .. } = trip();
    let stranger = MemberId::new("stranger").unwrap();
    let unknown = ExpenseGroupError::UnknownMember(stranger);

    assert_unchanged(&mut group, &unknown, |group| group.archive_member(stranger));
    assert_unchanged(&mut group, &unknown, |group| {
        group.unarchive_member(stranger)
    });
}

/// Only a member the group holds is archived or active: answering `false`
/// for a stranger would show an identifier the group does not hold as an
/// active member.
#[test]
fn only_a_member_the_group_holds_is_archived_or_active() {
    let Trip {
        mut group,
        ana,
        carol,
        ..
    } = trip();
    group.archive_member(carol).unwrap();

    assert_eq!(group.is_archived(ana), Some(false));
    assert_eq!(group.is_archived(carol), Some(true));
    assert_eq!(group.is_archived(MemberId::new("stranger").unwrap()), None);
}

/// Amounts for the range tests, in euro cents: two of `LARGE` fit in an
/// amount, and `HUGE` leaves room for less than `EXTRA`.
const LARGE: i64 = 4_000_000_000_000_000_000;
const HUGE: i64 = 9_000_000_000_000_000_000;
const EXTRA: i64 = 1_000_000_000_000_000_000;

fn cents(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

fn paid_for(amount: Money, payer: MemberId, participant: MemberId) -> Expense {
    Expense::builder("Large", amount, payer, Split::equal([participant]), day())
        .build()
        .unwrap()
}

fn sent(sender: MemberId, receiver: MemberId, amount: Money) -> Transfer {
    Transfer::builder(sender, receiver, amount, day())
        .build()
        .unwrap()
}

/// `HUGE` in lei: out of range once converted at two euros per leu.
fn huge_in_lei() -> Money {
    Money::from_minor_units(HUGE, CurrencyCode::RON)
}

fn two() -> ExchangeRate {
    ExchangeRate::parse("2").unwrap()
}

/// Moves the group to lei at 2 lei per euro.
fn doubled(group: &mut ExpenseGroup) -> Result<(), ExpenseGroupError> {
    group.change_currency(
        CurrencyCode::RON,
        &[CurrencyRate::new(CurrencyCode::EUR, two())],
    )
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

/// A currency change that would convert an expense out of range changes
/// nothing.
#[test]
fn a_currency_change_converting_an_expense_out_of_range_changes_nothing() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(HUGE), ana, bob)).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, doubled);
}

/// A currency change that would convert a transfer out of range changes
/// nothing.
#[test]
fn a_currency_change_converting_a_transfer_out_of_range_changes_nothing() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_transfer(sent(ana, bob, cents(HUGE))).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, doubled);
}

/// A currency change whose entries convert in range but whose totals do
/// not changes nothing.
#[test]
fn a_currency_change_with_totals_out_of_range_changes_nothing() {
    // Each doubles to 8e18; together they are past i64::MAX.
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();

    for _ in 0..2 {
        group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();
    }

    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, doubled);
}

/// A replacement that would push a total out of range, or whose conversion
/// leaves the range, is refused and leaves the original in place.
#[test]
fn a_replacement_out_of_range_is_refused() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();

    let second = group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();

    // LARGE and HUGE together are past i64::MAX.
    let huge = edited_expense(&group, second, |builder| builder.cost(cents(HUGE)));

    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_expense(huge)
    });
    let foreign = edited_expense(&group, second, |builder| {
        builder.cost(huge_in_lei().at(two()))
    });
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_expense(foreign)
    });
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

/// Removing an expense can overflow too, when it is what keeps two large
/// balances in range; the removal is then refused.
#[test]
fn removing_an_expense_out_of_range_is_refused() {
    // Ana and Bob pay LARGE for each other and Bob sends Ana HUGE: without
    // Ana's payment for Bob, Ana would owe 1.3e19.
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(LARGE), bob, ana)).unwrap();

    let for_bob = group.add_expense(paid_for(cents(LARGE), ana, bob)).unwrap();
    group.add_transfer(sent(bob, ana, cents(HUGE))).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.remove_expense(for_bob)
    });
}

/// Removing a transfer can overflow too, when it is what keeps a large
/// balance in range; the removal is then refused.
#[test]
fn removing_a_transfer_out_of_range_is_refused() {
    // Ana is owed HUGE and passes on to Carol what Bob paid her back:
    // without Bob's repayment, Ana would be owed 1e19.
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    group.add_expense(paid_for(cents(HUGE), ana, bob)).unwrap();

    let repayment = group.add_transfer(sent(bob, ana, cents(EXTRA))).unwrap();
    group.add_transfer(sent(ana, carol, cents(EXTRA))).unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.remove_transfer(repayment)
    });
}

/// A transfer that would push a balance out of range, or whose conversion
/// leaves the range, is refused; so is a replacement with either problem
/// or with a stranger in it.
#[test]
fn a_transfer_out_of_range_is_refused() {
    let Trip {
        mut group,
        ana,
        bob,
        ..
    } = trip();
    group.add_expense(paid_for(cents(HUGE), ana, bob)).unwrap();

    // Ana is owed HUGE; sending Bob EXTRA would put her past i64::MAX.
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_transfer(sent(ana, bob, cents(EXTRA)))
    });
    let foreign = Transfer::builder(bob, ana, huge_in_lei().at(two()), day())
        .build()
        .unwrap();
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.add_transfer(foreign.clone())
    });

    let repayment = group.add_transfer(sent(bob, ana, cents(EXTRA))).unwrap();

    // The other way round, Ana would be owed 1e19.
    let reversed = edited_transfer(&group, repayment, |builder| {
        builder.sender(ana).receiver(bob)
    });

    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_transfer(reversed)
    });
    let converted = edited_transfer(&group, repayment, |builder| builder.cost(foreign.cost()));
    assert_unchanged(&mut group, &ExpenseGroupError::Overflow, |group| {
        group.replace_transfer(converted)
    });
    let stranger = MemberId::new("stranger").unwrap();
    let from_a_stranger = edited_transfer(&group, repayment, |builder| builder.sender(stranger));

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(stranger),
        |group| group.replace_transfer(from_a_stranger),
    );
}

/// A participant drawn for a random expense: the position of the member,
/// and their parts in hundredths.
#[derive(Debug, Clone, Copy)]
struct DrawnParts {
    member: usize,
    hundredths: u32,
}

/// The identifiers an app might give a random entry, outside the shape of a
/// generated one: before the nil UUID text, after every generated text, and
/// beyond ASCII. Drawn more than once, one is refused as a duplicate.
const GIVEN: [&str; 4] = ["-food", "!a", "zz", "Ωmega · 2"];

/// Draws one change to apply to a five-member group.
#[derive(Debug, Clone)]
enum Operation {
    Archive {
        member: usize,
    },
    Unarchive {
        member: usize,
    },
    RemoveCategory {
        category: usize,
    },
    AddExpense {
        id: Option<usize>,
        amount: i64,
        payer: usize,
        participants: Vec<DrawnParts>,
        category: usize,
    },
    NoteExpense {
        position: usize,
    },
    RecategoriseExpense {
        position: usize,
        category: usize,
    },
    ReplaceExpense {
        position: usize,
        amount: i64,
        payer: usize,
    },
    RemoveExpense {
        position: usize,
    },
    AddTransfer {
        id: Option<usize>,
        sender: usize,
        receiver: usize,
        amount: i64,
    },
    RemoveTransfer {
        position: usize,
    },
}

/// Draws a participant of a random expense.
fn drawn_parts() -> impl Strategy<Value = DrawnParts> {
    (0_usize..5, 1_u32..400).prop_map(|(member, hundredths)| DrawnParts { member, hundredths })
}

fn operation() -> impl Strategy<Value = Operation> {
    prop_oneof![
        4 => (proptest::option::of(0..GIVEN.len()), 1_i64..100_000, 0_usize..3, 0_usize..5, proptest::collection::vec(drawn_parts(), 1..5))
            .prop_map(|(id, amount, category, payer, participants)| Operation::AddExpense { id, amount, payer, participants, category }),
        2 => (0_usize..8, 1_i64..100_000, 0_usize..5)
            .prop_map(|(position, amount, payer)| Operation::ReplaceExpense { position, amount, payer }),
        1 => (0_usize..8).prop_map(|position| Operation::NoteExpense { position }),
        1 => (0_usize..8, 0_usize..3)
            .prop_map(|(position, category)| Operation::RecategoriseExpense { position, category }),
        1 => (0_usize..8).prop_map(|position| Operation::RemoveExpense { position }),
        2 => (proptest::option::of(0..GIVEN.len()), 0_usize..5, 0_usize..5, 1_i64..50_000).prop_map(|(id, sender, receiver, amount)| Operation::AddTransfer { id, sender, receiver, amount }),
        1 => (0_usize..8).prop_map(|position| Operation::RemoveTransfer { position }),
        1 => (0_usize..5).prop_map(|member| Operation::Archive { member }),
        1 => (0_usize..5).prop_map(|member| Operation::Unarchive { member }),
        1 => (0_usize..3).prop_map(|category| Operation::RemoveCategory { category }),
    ]
}

/// Replaces the expense at `position` with a version changed by `edit`,
/// returning whether there is one and the group accepted the version.
fn replaces_expense(
    group: &mut ExpenseGroup,
    position: usize,
    edit: impl FnOnce(ExpenseBuilder) -> ExpenseBuilder,
) -> bool {
    let Some(expense) = group.expenses().nth(position) else {
        return false;
    };
    let edited = edit(expense.to_builder()).build();

    edited.is_ok_and(|edited| group.replace_expense(edited).is_ok())
}

/// Applies `operation`, returning whether the group accepted it;
/// `categories` starts with the built-in one.
fn apply(
    group: &mut ExpenseGroup,
    members: &[MemberId],
    categories: &[CategoryId],
    operation: &Operation,
) -> bool {
    let money = |amount| Money::from_minor_units(amount, CurrencyCode::EUR);
    let expense_at =
        |current: &ExpenseGroup, position: usize| current.expenses().map(Expense::id).nth(position);
    let transfer_at = |current: &ExpenseGroup, position: usize| {
        current.transfers().map(Transfer::id).nth(position)
    };

    match operation.clone() {
        Operation::Archive { member } => group.archive_member(members[member]).is_ok(),
        Operation::Unarchive { member } => group.unarchive_member(members[member]).is_ok(),
        Operation::RemoveCategory { category } => {
            group.remove_category(categories[category]).is_ok()
        }
        Operation::AddExpense {
            id,
            amount,
            payer,
            participants,
            category,
        } => {
            let mut chosen: Vec<MemberParts> = Vec::new();

            for participant in participants {
                let member = members[participant.member];

                if chosen.iter().all(|share| share.member() != member) {
                    chosen.push(MemberParts::new(
                        member,
                        Parts::from_hundredths(participant.hundredths).unwrap(),
                    ));
                }
            }

            let id = id.map_or_else(ExpenseId::generate, |index| {
                ExpenseId::new(GIVEN[index]).unwrap()
            });
            let expense = Expense::builder_with_id(
                id,
                "Random",
                money(amount),
                members[payer],
                Split::parts(chosen),
                day(),
            )
            .category(categories[category])
            .build()
            .unwrap();

            group.add_expense(expense).is_ok()
        }
        Operation::NoteExpense { position } => {
            replaces_expense(group, position, |builder| builder.note("Noted"))
        }
        Operation::RecategoriseExpense { position, category } => {
            replaces_expense(group, position, |builder| {
                builder.category(categories[category])
            })
        }
        Operation::ReplaceExpense {
            position,
            amount,
            payer,
        } => replaces_expense(group, position, |builder| {
            builder.cost(money(amount)).paid_by(members[payer])
        }),
        Operation::RemoveExpense { position } => {
            expense_at(group, position).is_some_and(|id| group.remove_expense(id).is_ok())
        }
        Operation::AddTransfer {
            id,
            sender,
            receiver,
            amount,
        } => {
            let id = id.map_or_else(TransferId::generate, |index| {
                TransferId::new(GIVEN[index]).unwrap()
            });
            let Ok(transfer) = Transfer::builder_with_id(
                id,
                members[sender],
                members[receiver],
                money(amount),
                day(),
            )
            .build() else {
                return false;
            };

            group.add_transfer(transfer).is_ok()
        }
        Operation::RemoveTransfer { position } => {
            transfer_at(group, position).is_some_and(|id| group.remove_transfer(id).is_ok())
        }
    }
}

proptest! {
    /// Whatever sequence of changes the apps make, the incremental totals
    /// equal a full rebuild, balances sum to zero, a refused change leaves
    /// the group untouched, and every settlement clears every balance.
    #[test]
    fn random_changes_keep_the_group_consistent(operations in proptest::collection::vec(operation(), 1..40)) {
        let mut group = ExpenseGroup::builder_with_id(ExpenseGroupId::new(GIVEN[3]).unwrap(), "Random", CurrencyCode::EUR).build().unwrap();

        // Members and categories under given and generated identifiers.
        let mut members: Vec<MemberId> = ["Ana", "Bob", "Carol"].iter().map(|name| group.add_member(person(name)).unwrap()).collect();
        let given = |index: usize| MemberId::new(GIVEN[index]).unwrap();

        members.push(group.add_member(Member::builder_with_id(given(1), "Dan").build().unwrap()).unwrap());
        members.push(group.add_member(Member::builder_with_id(given(2), "Eve").build().unwrap()).unwrap());
        let food = Category::with_id(CategoryId::new(GIVEN[0]).unwrap(), "Food").unwrap();
        let categories = [
            CategoryId::UNCATEGORISED,
            group.add_category(food).unwrap(),
            group.add_category(Category::new("Fuel").unwrap()).unwrap(),
        ];

        for operation in &operations {
            let before = group.clone();

            if !apply(&mut group, &members, &categories, operation) {
                prop_assert_eq!(&group, &before);
                prop_assert_eq!(&group.ledger, &before.ledger);
            }

            prop_assert_eq!(&group.ledger, &rebuilt(&group));

            // The plans asked for before the change, or computed after it, are
            // the ones a group without any gives.
            let mut fresh = group.clone();
            fresh.settlements.clear();

            for &strategy in SettlementStrategy::all() {
                prop_assert_eq!(group.settlement(strategy), fresh.settlement(strategy));
            }

            let nets: i64 = group.summary().members().map(|summary| summary.net().minor_units()).sum();
            prop_assert_eq!(nets, 0);
        }

        for &strategy in SettlementStrategy::all() {
            let mut settled = group.clone();
            let payments = settled.settlement(strategy).unwrap().payments().to_vec();

            for payment in payments {
                settled.add_transfer(Transfer::builder_from_payment(&payment, day()).build().unwrap()).unwrap();
            }

            prop_assert!(settled.summary().members().all(|summary| summary.net().is_zero()));
        }
    }
}
