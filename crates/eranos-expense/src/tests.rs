//! An expense records who paid, who shares the cost, and any tip on top.
//! These tests keep every constructor setting its payers and its split, keep
//! invalid expenses out (a blank name, a non-positive amount, items or
//! shares that do not add up), keep the payers covering the amount plus the
//! tip while the participants divide the amount alone, keep the last setter
//! in force, also between the forms of payers and of splits, keep a
//! replaced cost's rate only when the new cost has one, keep an expense's
//! identifier, given or generated, through every edit, and keep the way a
//! cost is shared through `FromExpenseSplit`.

use eranos_money::{CurrencyCode, Percentage, Quantity};

use super::*;

// Four members, in identifier order.

/// Ana, a member.
fn ana() -> MemberId {
    MemberId::new("ana").unwrap()
}

/// Bob, a member.
fn bob() -> MemberId {
    MemberId::new("bob").unwrap()
}

/// Carol, a member.
fn carol() -> MemberId {
    MemberId::new("carol").unwrap()
}

/// Dan, a member.
fn dan() -> MemberId {
    MemberId::new("dan").unwrap()
}

fn euros(minor_units: i64) -> Money {
    Money::from_minor_units(minor_units, CurrencyCode::EUR)
}

fn per_cent(text: &str) -> Percentage {
    Percentage::parse(text).unwrap()
}

fn september_23() -> CalendarDate {
    CalendarDate::new(2026, 9, 23).unwrap()
}

/// A 90.00 EUR dinner on 23 September 2026 that Ana paid and shared with
/// Bob and Carol; tests replace the payers and the split they check.
fn dinner() -> ExpenseBuilder {
    Expense::builder(
        "Dinner",
        euros(9_000),
        ana(),
        Split::equal([ana(), bob(), carol()]),
        september_23(),
    )
}

/// A line of `minor_units` shared by Ana.
fn item(name: &str, minor_units: i64) -> ExpenseItem {
    ExpenseItem::builder(name, euros(minor_units), [ana()])
        .build()
        .unwrap()
}

/// The dinner with every optional field set and converted at 1 EUR =
/// 4.9765 RON: a 10 % tip, Ana and Bob paying the 99.00 total between them,
/// and three members sharing the 90.00 by percentage.
fn full_expense() -> Expense {
    dinner()
        .cost(euros(9_000).at(ExchangeRate::parse("4.9765").unwrap()))
        .payers(Split::amounts([
            MemberAmount::new(ana(), euros(5_000)),
            MemberAmount::new(bob(), euros(4_900)),
        ]))
        .split(Split::percentages([
            MemberPercentage::new(ana(), per_cent("50")),
            MemberPercentage::new(bob(), per_cent("25")),
            MemberPercentage::new(carol(), per_cent("25")),
        ]))
        .tip(TipRule::percentage(per_cent("10")))
        .time(TimeOfDay::new(20, 30).unwrap())
        .category(CategoryId::new("food").unwrap())
        .note("Birthday")
        .build()
        .unwrap()
}

/// The dinner as a receipt paid by Bob: a pizza for Ana and two glasses of
/// wine for Ana and Carol.
fn itemised_expense() -> Expense {
    let wine = ExpenseItem::builder("Wine", euros(2_000), [ana(), carol()])
        .quantity(Quantity::from_whole(2).unwrap())
        .build()
        .unwrap();
    dinner()
        .paid_by(bob())
        .items([item("Pizza", 5_000), wine])
        .build()
        .unwrap()
}

/// A plain expense would gain details nobody entered, or lose required ones.
#[test]
fn a_minimal_expense_keeps_its_fields_and_defaults() {
    let expense = dinner()
        .paid_by(ana())
        .split(Split::equal([ana(), bob(), carol()]))
        .build()
        .unwrap();
    // Required fields; a plain amount is a local cost, at a rate of 1.
    assert_eq!(expense.name(), "Dinner");
    assert_eq!(expense.cost(), Cost::from(euros(9_000)));
    assert_eq!(expense.amount(), euros(9_000));
    assert_eq!(expense.exchange_rate(), ExchangeRate::ONE);
    assert_eq!(expense.date(), september_23());
    assert_eq!(expense.payers(), &Split::equal([ana()]));
    assert_eq!(
        expense.split(),
        &ExpenseSplit::Whole(Split::equal([ana(), bob(), carol()]))
    );
    // Optional fields are absent or at their defaults: the built-in
    // category and no tip.
    assert_eq!(expense.note(), None);
    assert_eq!(expense.category(), CategoryId::UNCATEGORISED);
    assert_eq!(expense.tip(), TipRule::NONE);
    assert_eq!(expense.time(), None);
    // Without a tip, the total is the amount.
    assert_eq!(expense.total(), euros(9_000));
    assert_eq!(expense.tip_amount(), euros(0));
}

/// Expenses would be listed with stray spaces or with no name at all.
#[test]
fn the_expense_name_is_trimmed_and_required() {
    // Surrounding whitespace.
    let expense = Expense::builder(
        "  Dinner \n",
        euros(9_000),
        ana(),
        Split::equal([ana()]),
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(expense.name(), "Dinner");
    // Blank names.
    for name in ["", "   "] {
        assert_eq!(
            dinner()
                .name(name)
                .paid_by(ana())
                .split(Split::equal([ana()]))
                .build(),
            Err(ExpenseError::EmptyName),
            "{name:?}"
        );
    }
}

/// A free or negative expense would be accepted and move balances the wrong
/// way.
#[test]
fn a_non_positive_amount_is_rejected() {
    // Zero and negative amounts.
    for amount in [euros(0), euros(-9_000)] {
        assert_eq!(
            dinner()
                .cost(amount)
                .paid_by(ana())
                .split(Split::equal([ana()]))
                .build(),
            Err(ExpenseError::NonPositiveAmount)
        );
    }
}

/// An expense started with one constructor would come out with the payers
/// or the split of another.
#[test]
fn every_constructor_sets_its_payers_and_its_split() {
    let pizza = || item("Pizza", 9_000);
    let payers = Split::amounts([
        MemberAmount::new(ana(), euros(5_000)),
        MemberAmount::new(bob(), euros(4_000)),
    ]);
    let everyone = Split::equal([ana(), bob(), carol()]);
    // One payer and a whole split.
    let whole = Expense::builder(
        "Dinner",
        euros(9_000),
        bob(),
        everyone.clone(),
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(whole.payers(), &Split::equal([bob()]));
    assert_eq!(whole.split(), &ExpenseSplit::Whole(everyone.clone()));
    // Several payers and a whole split.
    let shared = Expense::builder(
        "Dinner",
        euros(9_000),
        payers.clone(),
        everyone.clone(),
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(shared.payers(), &payers);
    assert_eq!(shared.split(), &ExpenseSplit::Whole(everyone));
    // One payer and items.
    let itemised = Expense::builder("Dinner", euros(9_000), bob(), [pizza()], september_23())
        .build()
        .unwrap();
    assert_eq!(itemised.payers(), &Split::equal([bob()]));
    assert_eq!(itemised.split(), &ExpenseSplit::Itemised(vec![pizza()]));
    // Several payers and items.
    let shared_receipt = Expense::builder(
        "Dinner",
        euros(9_000),
        payers.clone(),
        [pizza()],
        september_23(),
    )
    .build()
    .unwrap();
    assert_eq!(shared_receipt.payers(), &payers);
    assert_eq!(
        shared_receipt.split(),
        &ExpenseSplit::Itemised(vec![pizza()])
    );
}

/// Correcting the payers or the split before saving would keep what the
/// constructor or an earlier call set.
#[test]
fn the_last_setter_wins() {
    let payers = || Split::amounts([MemberAmount::new(bob(), euros(9_000))]);
    // A list of payers after a single payer, and the reverse.
    let listed = dinner().paid_by(ana()).payers(payers()).build().unwrap();
    assert_eq!(listed.payers(), &payers());
    let single = dinner().payers(payers()).paid_by(carol()).build().unwrap();
    assert_eq!(single.payers(), &Split::equal([carol()]));
    // Items after a whole split, and the reverse.
    let receipt = dinner()
        .split(Split::equal([ana()]))
        .items([item("Pizza", 9_000)])
        .build()
        .unwrap();
    assert_eq!(
        receipt.split(),
        &ExpenseSplit::Itemised(vec![item("Pizza", 9_000)])
    );
    let whole = dinner()
        .items([item("Pizza", 9_000)])
        .split(Split::equal([bob()]))
        .build()
        .unwrap();
    assert_eq!(whole.split(), &ExpenseSplit::Whole(Split::equal([bob()])));
    // The same setter twice: `paid_by`.
    let expense = dinner()
        .paid_by(ana())
        .paid_by(bob())
        .split(Split::equal([ana()]))
        .build()
        .unwrap();
    assert_eq!(expense.payers(), &Split::equal([bob()]));
    // `payers` twice.
    let payers_twice = dinner()
        .payers(Split::amounts([MemberAmount::new(ana(), euros(9_000))]))
        .payers(Split::amounts([MemberAmount::new(bob(), euros(9_000))]))
        .split(Split::equal([ana()]))
        .build()
        .unwrap();
    assert_eq!(
        payers_twice.payers(),
        &Split::amounts([MemberAmount::new(bob(), euros(9_000))])
    );
    // `split` twice.
    let split_twice = dinner()
        .paid_by(ana())
        .split(Split::equal([ana()]))
        .split(Split::equal([bob()]))
        .build()
        .unwrap();
    assert_eq!(
        split_twice.split(),
        &ExpenseSplit::Whole(Split::equal([bob()]))
    );
    // `items` twice.
    let items_twice = dinner()
        .paid_by(ana())
        .items([item("Pizza", 9_000)])
        .items([item("Wine", 9_000)])
        .build()
        .unwrap();
    assert_eq!(
        items_twice.split(),
        &ExpenseSplit::Itemised(vec![item("Wine", 9_000)])
    );
}

/// An itemised expense without lines would be accepted and nobody would
/// share its cost.
#[test]
fn an_itemised_expense_without_items_is_rejected() {
    // An empty receipt.
    assert_eq!(
        dinner().paid_by(ana()).items([]).build(),
        Err(ExpenseError::NoItems)
    );
}

/// Receipt lines that miss the amount would leave part of it unshared or
/// charge too much.
#[test]
fn items_must_add_up_to_the_amount() {
    // Lines of 50.00 and 40.00 on a 90.00 receipt.
    let expense = dinner()
        .paid_by(ana())
        .items([item("Pizza", 5_000), item("Wine", 4_000)])
        .build()
        .unwrap();
    assert!(matches!(expense.split(), ExpenseSplit::Itemised(items) if 2 == items.len()));
    // Lines of 50.00 and 30.00.
    assert_eq!(
        dinner()
            .paid_by(ana())
            .items([item("Pizza", 5_000), item("Wine", 3_000)])
            .build(),
        Err(ExpenseError::ItemsDoNotAddUp {
            expected: euros(9_000),
            actual: euros(8_000)
        })
    );
    // Item totals whose sum leaves the 64-bit range.
    assert_eq!(
        dinner()
            .paid_by(ana())
            .items([item("Yacht", i64::MAX), item("Yacht", i64::MAX)])
            .build(),
        Err(ExpenseError::Overflow)
    );
}

/// A free line, whose total rounds to zero, would be refused though the
/// receipt lists it, or count towards the amount; and an expense of free
/// lines alone would record a purchase that cost nothing.
#[test]
fn a_free_line_adds_nothing_and_an_expense_of_free_lines_is_refused() {
    let free = ExpenseItem::builder("Mint", euros(1), [bob()])
        .quantity(Quantity::parse("0.4").unwrap())
        .build()
        .unwrap();
    // Beside a line of 90.00, the free line leaves the amount at 90.00.
    let expense = dinner()
        .paid_by(ana())
        .items([item("Dinner", 9_000), free.clone()])
        .build()
        .unwrap();
    assert!(matches!(expense.split(), ExpenseSplit::Itemised(items) if 2 == items.len()));
    // On its own, it adds up to an amount of zero, which no expense has.
    assert_eq!(
        Expense::builder("Mint", euros(0), ana(), [free.clone()], september_23()).build(),
        Err(ExpenseError::NonPositiveAmount)
    );
    // Any positive amount is more than its line adds up to.
    assert_eq!(
        Expense::builder("Mint", euros(1), ana(), [free], september_23()).build(),
        Err(ExpenseError::ItemsDoNotAddUp {
            expected: euros(1),
            actual: euros(0)
        })
    );
}

/// A line priced in dollars would be counted as euros on a euro receipt.
#[test]
fn an_item_in_another_currency_is_rejected() {
    // A dollar line on a euro receipt.
    let dollars = ExpenseItem::builder(
        "Pizza",
        Money::from_minor_units(9_000, CurrencyCode::USD),
        [ana()],
    )
    .build()
    .unwrap();
    assert_eq!(
        dinner().paid_by(ana()).items([dollars]).build(),
        Err(ExpenseError::CurrencyMismatch {
            expected: CurrencyCode::EUR,
            found: CurrencyCode::USD
        })
    );
}

/// Participants would be charged the tip twice: once in their shares and
/// once in the tip itself.
#[test]
fn the_participants_divide_the_amount_before_the_tip() {
    let tipped = || {
        dinner()
            .paid_by(ana())
            .tip(TipRule::percentage(per_cent("10")))
    };
    // Shares of the 90.00 amount.
    let split = Split::amounts([
        MemberAmount::new(ana(), euros(4_500)),
        MemberAmount::new(bob(), euros(4_500)),
    ]);
    assert!(tipped().split(split).build().is_ok());
    // Shares of the 99.00 total.
    let shares_of_the_total = Split::amounts([
        MemberAmount::new(ana(), euros(4_950)),
        MemberAmount::new(bob(), euros(4_950)),
    ]);
    assert_eq!(
        tipped().split(shares_of_the_total).build(),
        Err(ExpenseError::AmountsDoNotAddUp {
            expected: euros(9_000),
            actual: euros(9_900)
        })
    );
    // Any other invalid split.
    assert_eq!(
        tipped().split(Split::equal([])).build(),
        Err(ExpenseError::EmptySplit)
    );
}

/// The payers' shares would leave the tip unpaid, and the balances would
/// not add up to zero.
#[test]
fn the_payers_cover_the_amount_plus_the_tip() {
    let tipped = || {
        dinner()
            .split(Split::equal([ana(), bob()]))
            .tip(TipRule::percentage(per_cent("10")))
    };
    // Payments adding up to the 99.00 total.
    let payers = Split::amounts([
        MemberAmount::new(ana(), euros(5_000)),
        MemberAmount::new(bob(), euros(4_900)),
    ]);
    assert!(tipped().payers(payers).build().is_ok());
    // Payments adding up to the 90.00 amount only.
    assert_eq!(
        tipped()
            .payers(Split::amounts([MemberAmount::new(ana(), euros(9_000))]))
            .build(),
        Err(ExpenseError::AmountsDoNotAddUp {
            expected: euros(9_900),
            actual: euros(9_000)
        })
    );
    // Any other invalid payers.
    assert_eq!(
        tipped().payers(Split::equal([])).build(),
        Err(ExpenseError::EmptySplit)
    );
}

/// The apps would show a total without the tip, or a tip that differs from
/// the one entered.
#[test]
fn total_and_tip_amount_include_the_tip() {
    let tipped = |tip: TipRule| {
        dinner()
            .paid_by(ana())
            .split(Split::equal([ana(), bob()]))
            .tip(tip)
            .build()
            .unwrap()
    };
    // A percentage tip.
    let expense = tipped(TipRule::percentage(per_cent("10")));
    assert_eq!(expense.tip(), TipRule::percentage(per_cent("10")));
    assert_eq!(expense.tip_amount(), euros(900));
    assert_eq!(expense.total(), euros(9_900));
    // A fixed tip.
    let fixed_tip_expense = tipped(TipRule::fixed(euros(500)));
    assert_eq!(fixed_tip_expense.tip_amount(), euros(500));
    assert_eq!(fixed_tip_expense.total(), euros(9_500));
    // A zero tip.
    let zero_tip_expense = tipped(TipRule::fixed(euros(0)));
    assert_eq!(zero_tip_expense.tip_amount(), euros(0));
    assert_eq!(zero_tip_expense.total(), euros(9_000));
    // A cleared tip.
    let cleared_tip_expense = expense.to_builder().tip(TipRule::NONE).build().unwrap();
    assert_eq!(cleared_tip_expense.tip(), TipRule::NONE);
    assert_eq!(cleared_tip_expense.total(), euros(9_000));
}

/// A negative or foreign tip would be added to the total.
#[test]
fn an_invalid_fixed_tip_is_rejected() {
    let builder = || dinner().paid_by(ana()).split(Split::equal([ana()]));
    // Negative.
    assert_eq!(
        builder().tip(TipRule::fixed(euros(-100))).build(),
        Err(ExpenseError::NegativeTip)
    );
    // Another currency.
    let dollars = Money::from_minor_units(100, CurrencyCode::USD);
    assert_eq!(
        builder().tip(TipRule::fixed(dollars)).build(),
        Err(ExpenseError::CurrencyMismatch {
            expected: CurrencyCode::EUR,
            found: CurrencyCode::USD
        })
    );
}

/// A total too large for 64-bit minor units would wrap around to a wrong
/// amount.
#[test]
fn a_total_out_of_range_is_rejected() {
    let largest = || {
        Expense::builder(
            "Yacht",
            euros(i64::MAX),
            ana(),
            Split::equal([ana()]),
            september_23(),
        )
    };
    // The largest amount without a tip.
    assert!(largest().build().is_ok());
    // A fixed tip on top of it.
    assert_eq!(
        largest().tip(TipRule::fixed(euros(1))).build(),
        Err(ExpenseError::Overflow)
    );
    // A percentage tip that does not fit on its own.
    assert_eq!(
        largest().tip(TipRule::percentage(per_cent("200"))).build(),
        Err(ExpenseError::Overflow)
    );
}

/// A note left blank would be stored as an empty string and shown as
/// an empty line.
#[test]
fn the_description_is_trimmed_and_blank_clears_it() {
    let builder = || dinner().paid_by(ana()).split(Split::equal([ana()]));
    // Surrounding whitespace.
    let expense = builder().note("  Birthday \n").build().unwrap();
    assert_eq!(expense.note(), Some("Birthday"));
    // Blank text is no note.
    let blank_description_expense = builder().note("   ").build().unwrap();
    assert_eq!(blank_description_expense.note(), None);
    // Blank text clears a note set before.
    let cleared_description_expense = full_expense().to_builder().note("").build().unwrap();
    assert_eq!(cleared_description_expense.note(), None);
}

/// An app could remove a note only by passing blank text, or a
/// note set before the clear, or after it, would end up otherwise
/// than the last call says.
#[test]
fn clearing_the_description_removes_it_and_the_last_call_wins() {
    let cleared = full_expense().to_builder().clear_note().build().unwrap();
    assert_eq!(cleared.note(), None);
    let builder = || dinner().paid_by(ana()).split(Split::equal([ana()]));
    let set_after = builder().clear_note().note("Birthday").build().unwrap();
    assert_eq!(set_after.note(), Some("Birthday"));
    let cleared_after = builder().note("Birthday").clear_note().build().unwrap();
    assert_eq!(cleared_after.note(), None);
}

/// Optional details could not be added, or not removed once added.
#[test]
fn optional_fields_are_set_and_cleared_with_none() {
    // Set.
    let expense = full_expense();
    assert_eq!(expense.category(), CategoryId::new("food").unwrap());
    assert_eq!(expense.time(), Some(TimeOfDay::new(20, 30).unwrap()));
    // Cleared.
    let expense = expense
        .to_builder()
        .category(CategoryId::UNCATEGORISED)
        .time(None)
        .build()
        .unwrap();
    assert_eq!(expense.category(), CategoryId::UNCATEGORISED);
    assert_eq!(expense.time(), None);
}

/// Correcting an expense's amount would keep a rate the new cost does not
/// have, or drop the rate of a corrected conversion.
#[test]
fn a_replaced_cost_brings_its_own_rate() {
    let expense = full_expense();
    let rate = ExchangeRate::parse("4.9765").unwrap();
    assert_eq!(expense.cost(), euros(9_000).at(rate));
    assert_eq!(expense.exchange_rate(), rate);
    // A plain amount makes the cost local; Ana pays the new total.
    let local_expense = expense
        .to_builder()
        .cost(euros(4_000))
        .paid_by(ana())
        .build()
        .unwrap();
    assert_eq!(local_expense.cost(), Cost::from(euros(4_000)));
    // A corrected conversion keeps its rate.
    let corrected_expense = expense
        .to_builder()
        .cost(expense.cost().with_amount(euros(4_000)))
        .paid_by(ana())
        .build()
        .unwrap();
    assert_eq!(corrected_expense.cost(), euros(4_000).at(rate));
}

/// A member who only paid, or only shared, would be missing from the
/// expense's members and could be removed from the group.
#[test]
fn members_are_the_payers_and_the_participants() {
    // A payer who does not share.
    let expense = dinner()
        .paid_by(dan())
        .split(Split::equal([ana(), bob()]))
        .build()
        .unwrap();
    assert_eq!(expense.members(), BTreeSet::from([ana(), bob(), dan()]));
    // A payer who also shares is counted once.
    let paid_by_a_participant = dinner()
        .paid_by(ana())
        .split(Split::equal([ana(), bob()]))
        .build()
        .unwrap();
    assert_eq!(
        paid_by_a_participant.members(),
        BTreeSet::from([ana(), bob()])
    );
    // Itemised expenses.
    assert_eq!(
        itemised_expense().members(),
        BTreeSet::from([ana(), bob(), carol()])
    );
}

/// Members who share only one line of a receipt would be missing from the
/// participants.
#[test]
fn participants_are_everyone_who_shares_the_cost() {
    // A whole split.
    let whole = ExpenseSplit::Whole(Split::equal([carol(), ana()]));
    assert_eq!(whole.participants(), BTreeSet::from([ana(), carol()]));
    // Items shared by overlapping members.
    assert_eq!(
        itemised_expense().split().participants(),
        BTreeSet::from([ana(), carol()])
    );
}

/// Two expenses would share an identifier, and with it their tie rotation,
/// or an edited expense would become another entry.
#[test]
fn an_expense_keeps_its_identifier_through_edits() {
    let expense = full_expense();
    assert_ne!(full_expense().id(), expense.id());
    let renamed = expense.to_builder().name("Supper").build().unwrap();
    assert_eq!(renamed.id(), expense.id());
}

/// An expense from an app's own store would get another identifier than its
/// key, and so another tie rotation on every device, a constructor that
/// generates one would repeat it, or an edit would lose it or keep it when
/// the edit gives another.
#[test]
fn an_expense_takes_the_identifier_it_is_given() {
    let id = ExpenseId::new("Ωmega dinner").unwrap();
    let (amount, date) = (euros(9_000), september_23());
    let (payers, split) = (Split::equal([ana()]), Split::equal([ana(), bob()]));
    let items = [item("Soup", 9_000)];
    // Each constructor that takes an identifier keeps it.
    for builder in [
        Expense::builder_with_id(id, "Dinner", amount, ana(), split.clone(), date),
        Expense::builder_with_id(id, "Dinner", amount, payers.clone(), split.clone(), date),
        Expense::builder_with_id(id, "Dinner", amount, ana(), items.clone(), date),
        Expense::builder_with_id(id, "Dinner", amount, payers.clone(), items.clone(), date),
    ] {
        assert_eq!(builder.build().unwrap().id(), id);
    }
    // Each of their twins generates one of its own.
    let generated: BTreeSet<ExpenseId> = [
        Expense::builder("Dinner", amount, ana(), split.clone(), date),
        Expense::builder("Dinner", amount, payers.clone(), split, date),
        Expense::builder("Dinner", amount, ana(), items.clone(), date),
        Expense::builder("Dinner", amount, payers, items, date),
    ]
    .into_iter()
    .map(|builder| builder.build().unwrap().id())
    .collect();
    assert_eq!(generated.len(), 4);
    assert!(!generated.contains(&id));
    let expense = dinner().id(id).build().unwrap();
    assert_eq!(expense.id(), id);
    // An edit keeps it.
    let renamed = expense.to_builder().name("Supper").build().unwrap();
    assert_eq!(renamed.id(), id);
    // The last call wins, and nothing else changes.
    let other = ExpenseId::new("zz").unwrap();
    let moved = expense.to_builder().id(other).build().unwrap();
    assert_eq!(moved.id(), other);
    assert_eq!(moved.to_builder().id(id).build().unwrap(), expense);
}

/// Editing an expense would silently drop fields that were not edited.
#[test]
fn to_builder_rebuilds_an_equal_expense() {
    // Every optional field set, whole split.
    let expense = full_expense();
    assert_eq!(expense.to_builder().build().unwrap(), expense);
    // Itemised split.
    let itemised = itemised_expense();
    assert_eq!(itemised.to_builder().build().unwrap(), itemised);
}

/// Turning a whole expense into a receipt, or back, would be refused as a
/// conflict with the split it already has.
#[test]
fn a_rebuilt_expense_accepts_a_new_form_of_split() {
    // Whole into itemised.
    let expense = full_expense()
        .to_builder()
        .items([item("Pizza", 9_000)])
        .build()
        .unwrap();
    assert_eq!(
        expense.split(),
        &ExpenseSplit::Itemised(vec![item("Pizza", 9_000)])
    );
    // Itemised into whole.
    let whole_expense = itemised_expense()
        .to_builder()
        .split(Split::equal([bob()]))
        .build()
        .unwrap();
    assert_eq!(
        whole_expense.split(),
        &ExpenseSplit::Whole(Split::equal([bob()]))
    );
}

/// Changing who paid an expense would be refused as a conflict with the
/// payers it already has.
#[test]
fn a_rebuilt_expense_accepts_a_new_form_of_payers() {
    // A single payer into a list.
    let expense = itemised_expense()
        .to_builder()
        .payers(Split::amounts([
            MemberAmount::new(ana(), euros(4_500)),
            MemberAmount::new(bob(), euros(4_500)),
        ]))
        .build()
        .unwrap();
    assert_eq!(
        expense.payers(),
        &Split::amounts([
            MemberAmount::new(ana(), euros(4_500)),
            MemberAmount::new(bob(), euros(4_500))
        ])
    );
    // A list into a single payer.
    let single_payer_expense = full_expense()
        .to_builder()
        .paid_by(carol())
        .build()
        .unwrap();
    assert_eq!(single_payer_expense.payers(), &Split::equal([carol()]));
}

/// Editing an expense's name, cost, or date would be lost or skip
/// validation.
#[test]
fn builder_setters_replace_each_field() {
    let base = || {
        dinner()
            .paid_by(ana())
            .split(Split::equal([ana(), bob()]))
            .build()
            .unwrap()
    };
    // Name, cost, and date replaced.
    let lunch_date = CalendarDate::new(2026, 9, 24).unwrap();
    let lunch = base()
        .to_builder()
        .name("Lunch")
        .cost(euros(3_000))
        .date(lunch_date)
        .build()
        .unwrap();
    assert_eq!(lunch.name(), "Lunch");
    assert_eq!(lunch.amount(), euros(3_000));
    assert_eq!(lunch.total(), euros(3_000));
    assert_eq!(lunch.date(), lunch_date);
    // A replaced cost is validated again.
    assert_eq!(
        base().to_builder().cost(euros(0)).build(),
        Err(ExpenseError::NonPositiveAmount)
    );
}

/// The exchange rate fixed when a group changes currency would not be
/// stored, could not be removed, or would change something else.
#[test]
fn a_rate_is_replaced_or_cleared_in_place() {
    let rate = ExchangeRate::parse("0.2011").unwrap();
    // Replaced, and only the cost changes.
    let expense = full_expense();
    let mut converted = expense.clone();
    rerate(&mut converted, Some(rate));
    assert_eq!(converted.cost(), euros(9_000).at(rate));
    assert_eq!(
        converted,
        expense
            .to_builder()
            .cost(euros(9_000).at(rate))
            .build()
            .unwrap()
    );
    // Cleared.
    let mut local = converted;
    rerate(&mut local, None);
    assert_eq!(local.cost(), Cost::from(euros(9_000)));
}

/// The expenses of a removed category would lose their identifier or
/// another detail when they move to Uncategorised.
#[test]
fn an_expense_moves_to_a_category_in_place_and_keeps_the_rest() {
    let expense = full_expense();
    let mut moved = expense.clone();
    recategorise(&mut moved, CategoryId::UNCATEGORISED);
    assert_eq!(moved.category(), CategoryId::UNCATEGORISED);
    assert_eq!(
        moved,
        expense
            .to_builder()
            .category(CategoryId::UNCATEGORISED)
            .build()
            .unwrap()
    );
}

/// Saved expenses would fail to load, load with another total, or an
/// invalid expense would load.
#[cfg(feature = "serde")]
#[test]
fn expenses_round_trip_through_serde() {
    // A whole split with every optional field; the total is derived.
    let expense = full_expense();
    let json = serde_json::to_string(&expense).unwrap();
    assert!(!json.contains("total"));
    assert_eq!(serde_json::from_str::<Expense>(&json).unwrap(), expense);
    // An itemised split without a note or a tip.
    let itemised = itemised_expense();
    let itemised_json = serde_json::to_string(&itemised).unwrap();
    assert!(!itemised_json.contains("note"));
    assert!(!itemised_json.contains(r#""tip":"#));
    // A fixed zero tip is not the default, so it is written.
    let zero_tip = itemised
        .to_builder()
        .tip(TipRule::fixed(euros(0)))
        .build()
        .unwrap();
    let zero_tip_json = serde_json::to_string(&zero_tip).unwrap();
    assert!(zero_tip_json.contains(r#""tip":{"value":{"fixed":"#));
    assert_eq!(
        serde_json::from_str::<Expense>(&zero_tip_json).unwrap(),
        zero_tip
    );
    assert_eq!(
        serde_json::from_str::<Expense>(&itemised_json).unwrap(),
        itemised
    );
    // A conversion at 1 keeps its rate; a local cost is written without one.
    let pegged = itemised
        .to_builder()
        .cost(euros(9_000).at(ExchangeRate::ONE))
        .build()
        .unwrap();
    let pegged_json = serde_json::to_string(&pegged).unwrap();
    assert!(pegged_json.contains(r#""exchange_rate":"1""#));
    assert!(!itemised_json.contains("exchange_rate"));
    assert_eq!(
        serde_json::from_str::<Expense>(&pegged_json).unwrap(),
        pegged
    );
    // Loading validates like the builder.
    let tampered = itemised_json.replace(
        r#""amount":{"minor_units":9000,"currency":"EUR""#,
        r#""amount":{"minor_units":9001,"currency":"EUR""#,
    );
    assert_ne!(tampered, itemised_json);
    assert!(serde_json::from_str::<Expense>(&tampered).is_err());
    // A record that is not an expense's shape is refused before its checks.
    assert!(serde_json::from_str::<Expense>(r#"{"name":"Dinner"}"#).is_err());
}

/// An expense's division as a crate outside this one converts it.
#[derive(Debug, PartialEq, Eq)]
enum ConvertedExpenseSplit {
    Whole(Split),
    Itemised(Vec<ExpenseItem>),
}

impl FromExpenseSplit for ConvertedExpenseSplit {
    fn whole(split: &Split) -> Self {
        Self::Whole(split.clone())
    }

    fn itemised(items: &[ExpenseItem]) -> Self {
        Self::Itemised(items.to_vec())
    }
}

/// A conversion that called another variant's method would hand the
/// bindings an itemised bill as one split, or one split as a bill.
#[test]
fn an_expense_split_converts_through_the_method_of_its_variant() {
    let split = Split::equal([ana(), bob()]);
    assert_eq!(
        ConvertedExpenseSplit::from_expense_split(&ExpenseSplit::Whole(split.clone())),
        ConvertedExpenseSplit::Whole(split)
    );
    let wine = ExpenseItem::builder("Wine", euros(2_400), [ana(), bob()])
        .build()
        .unwrap();
    assert_eq!(
        ConvertedExpenseSplit::from_expense_split(&ExpenseSplit::Itemised(vec![wine.clone()])),
        ConvertedExpenseSplit::Itemised(vec![wine])
    );
}

/// An edit that moves money would leave the group's totals as they were, or
/// one that changes only the words would divide the expense again.
#[test]
fn versions_have_the_same_totals_unless_an_edit_moves_money() {
    let original = dinner().build().unwrap();
    let keeps_totals =
        |edited: ExpenseBuilder| has_same_totals(&original, &edited.build().unwrap());
    let edit = || original.to_builder();
    assert!(keeps_totals(edit()));
    assert!(keeps_totals(
        edit()
            .name("Supper")
            .note("Late")
            .date(CalendarDate::new(2026, 9, 24).unwrap())
            .time(TimeOfDay::new(21, 30).unwrap())
    ));
    for moved in [
        // The identifier decides who gets a leftover cent.
        edit().id(ExpenseId::new("supper").unwrap()),
        edit().cost(euros(9_001)),
        edit().cost(euros(9_000).at(ExchangeRate::ONE)),
        edit().tip(TipRule::percentage(per_cent("10"))),
        edit().category(CategoryId::new("food").unwrap()),
        edit().paid_by(bob()),
        edit().split(Split::equal([ana(), bob()])),
    ] {
        assert!(!keeps_totals(moved.clone()), "{moved:?}");
    }
}
