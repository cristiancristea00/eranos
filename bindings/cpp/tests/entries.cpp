// The tests of the entries through the group: expenses, transfers, members, and categories added, replaced, archived, and
// removed, the helpers that read them, and the line totals and discounts of items.

#include "eranos.hpp"
// The generated classes that the tests hold the layer's constants to.
#include "eranos/detail/EranosIdentifier.d.hpp"
#include "eranos/detail/EranosTipRule.d.hpp"
#include "support.hpp"
#include "tests.hpp"

#include <cstdint>
#include <optional>
#include <vector>

namespace eranos::tests {
namespace {

/// The totals the library computes for a line, in euro cents.
struct LineTotals final {
  public:
    /// The unit price times the quantity.
    std::int64_t lineTotalBeforeDiscount{0};
    /// What the discount takes off.
    std::int64_t discountAmount{0};
    /// What the line comes to.
    std::int64_t lineTotal{0};
};

/// Whether the library computes @p expected, in cents of @p euro, for @p item.
[[nodiscard]] bool totalsAre(ExpenseItem const &item, CurrencyCode const &euro, LineTotals const &expected) noexcept {
    return lineTotalBeforeDiscount(item) == Money(expected.lineTotalBeforeDiscount, euro) &&
           discountAmount(item) == Money(expected.discountAmount, euro) && lineTotal(item) == Money(expected.lineTotal, euro);
}

/// Whether every total of @p item is refused with an error of @p kind with @p failure.
[[nodiscard]] bool totalsRefused(ExpenseItem const &item, ErrorKind const kind, Failure const failure) noexcept {
    return isFailure(refusal(lineTotalBeforeDiscount(item)), kind, failure) && isFailure(refusal(discountAmount(item)), kind, failure) &&
           isFailure(refusal(lineTotal(item)), kind, failure);
}

} // namespace

/// An expense that came back from the group otherwise than it went in would change what an app shows after a save.
void anExpenseReadsBackAsItWasAdded(Check &check) noexcept {
    Flat flat{};
    auto const lei{CurrencyCode::of("RON").value()};

    Expense lunch{"Lunch", ConvertedCost{.amount = Money(5'000, lei), .rate = ExchangeRate::parse("0.2").value()},
                  PercentagesSplit{{MemberPercentage(flat.ana, Percentage{5'000}), MemberPercentage(flat.bob, Percentage{5'000})}},
                  WholeExpenseSplit{PartsSplit{{MemberParts(flat.ana, Parts{100}), MemberParts(flat.bob, Parts{50})}}}, flat.day};
    lunch.tip = TipRule(PercentageTipValue{Percentage{1'000}}, TipDistribution::PROPORTIONAL);
    lunch.time = TimeOfDay::of(13, 15).value();
    lunch.category = flat.food;
    lunch.note = "By the sea";
    check.that(flat.group.addExpense(lunch) == lunch.id && flat.group.expense(lunch.id) == lunch,
               "a converted expense with every detail reads back unchanged, under its identifier");

    ExpenseItem pizza{"Pizza", flat.euros(1'200), EqualSplit{{flat.ana, flat.bob}}};
    pizza.quantity = Quantity{20'000};

    Expense receipt{
        "Receipt", LocalCost{flat.euros(3'000)}, AmountsSplit{{MemberAmount(flat.bob, flat.euros(3'300))}},
        ItemisedExpenseSplit{{pizza, ExpenseItem("Wine", flat.euros(600), PercentagesSplit{{MemberPercentage(flat.ana, Percentage{10'000})}})}},
        flat.day};
    receipt.tip = TipRule(FixedTipValue{flat.euros(300)}, TipDistribution::EQUAL);
    check.that(flat.group.addExpense(receipt) == receipt.id && flat.group.expense(receipt.id) == receipt,
               "an itemised receipt with a fixed tip reads back unchanged");

    auto const expenses{flat.group.expenses()};
    check.that(3UZ == expenses.size(), "the group holds the dinner, the lunch, and the receipt");
    check.that(!flat.group.expense(ExpenseId("0199a000-0000-7000-8000-00000000ffff")).value().has_value(), "an absent expense is none");
}

static_assert(TipDistribution::PROPORTIONAL == TipRule::none().distribution, "the no-tip rule is made at compile time");

static_assert(36UZ == CategoryId::uncategorised().value().size(), "and so is the built-in category's identifier");

/// An expense the group returned without the built-in category's identifier or the no-tip rule would leave an app unable to tell which category
/// it is in or what tip it has, and a built-in identifier or a no-tip rule other than the library's would file it under a category the group does
/// not hold or give it a tip.
void anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule(Check &check) noexcept {
    check.that(CategoryId::uncategorised() == CategoryId(detail::EranosIdentifier::uncategorised()),
               "the built-in category's identifier is the library's");
    check.that(TipRule::none() == detail::fromDetail(*detail::EranosTipRule::none()), "the no-tip rule is the library's");

    Flat flat{};
    check.that(flat.group.category(CategoryId::uncategorised()) == flat.group.categories().at(0UZ), "the group holds the built-in category under it");

    auto taxi{flat.expense("Taxi", flat.ana, {flat.ana, flat.bob})};
    check.that(CategoryId::uncategorised() == taxi.category && TipRule::none() == taxi.tip, "a new expense starts in it, with the no-tip rule");
    check.that(flat.group.addExpense(taxi) == taxi.id && flat.group.expense(taxi.id) == taxi, "and reads back so from the group");

    taxi.tip = TipRule(PercentageTipValue{Percentage{0}}, TipDistribution::PROPORTIONAL);
    check.that(flat.group.replaceExpense(taxi).has_value() && TipRule::none() == flat.group.expense(taxi.id).value().value().tip,
               "a 0 % tip shared proportionally reads back as the no-tip rule");
}

/// A transfer or a member that came back otherwise than it went in would move money to the wrong account after a save.
void aTransferAndAMemberReadBackAsTheyWereAdded(Check &check) noexcept {
    Flat flat{};
    Transfer cash{flat.ana, flat.bob,
                  ConvertedCost{.amount = Money(1'000, CurrencyCode::of("RON").value()), .rate = ExchangeRate::parse("0.2").value()}, flat.day};
    cash.time = TimeOfDay::of(9, 5).value();
    cash.note = "Cash";
    check.that(flat.group.addTransfer(cash) == cash.id && flat.group.transfer(cash.id) == cash,
               "a converted transfer with a note and a time reads back unchanged");
    check.that(flat.group.transferAmount(cash.id) == flat.euros(200), "the transfer is 2.00 EUR in the group currency");
    check.that(2UZ == flat.group.transfers().size(), "the group holds both transfers");
    check.that(!flat.group.transferAmount(TransferId("0199a000-0000-7000-8000-00000000ffff")).value().has_value(),
               "an absent transfer has no amount");

    Member carla{"Carla"};
    carla.lastName = "Pop";
    carla.email = Email::parse("carla@example.com").value();
    carla.phone = PhoneNumber::parse("+40712345678").value();
    carla.accounts = {
        PaymentAccount("Bank", IbanPaymentAccountDetails{Iban::parse("RO49AAAA1B31007593840000").value()}),
        PaymentAccount("App", UsernamePaymentAccountDetails{Username::parse("carla.pays").value()}),
    };
    check.that(flat.group.addMember(carla) == carla.id && flat.group.member(carla.id) == carla, "a member with every detail reads back unchanged");

    auto const read{flat.group.member(carla.id).value().value()};
    check.that("+40 712 345 678" == read.phone.value().international(), "with the international form of the phone number");
    check.that("RO" == std::get<IbanPaymentAccountDetails>(read.accounts.front().details).iban.countryCode(), "and the IBAN's country code");
    check.that(3UZ == flat.group.members().size(), "the group holds three members");
    check.that(flat.group.category(flat.food) == Category(flat.food, "Food"), "the category reads back");
    check.that(2UZ == flat.group.categories().size(), "the built-in category and the food");
}

/// An edit that lost an entry's identifier, or returned the entry as it became, would leave an app's undo pointing nowhere.
void replacingAnEntryKeepsItsIdentifierAndReturnsItAsItWas(Check &check) noexcept {
    Flat flat{};
    auto const dinner{flat.group.expense(flat.dinner).value().value()};

    auto lunch{dinner};
    lunch.name = "Lunch";
    check.that(flat.group.replaceExpense(lunch) == dinner, "replacing an expense returns it as it was");
    check.that(flat.group.expense(flat.dinner) == lunch, "the expense is replaced under its identifier");

    auto const repayment{flat.group.transfer(flat.repayment).value().value()};
    auto noted{repayment};
    noted.note = "Back";
    check.that(flat.group.replaceTransfer(noted) == repayment && flat.group.transfer(flat.repayment) == noted, "a transfer");
    check.that(flat.group.replaceTransfer(repayment) == noted && flat.group.transfer(flat.repayment) == repayment,
               "a transfer replaced without its note loses it");

    auto const ana{flat.group.member(flat.ana).value().value()};
    auto renamed{ana};
    renamed.firstName = "Ana Maria";
    check.that(flat.group.replaceMember(renamed) == ana && flat.group.member(flat.ana) == renamed, "a member");

    auto const food{flat.group.category(flat.food).value().value()};
    auto meals{food};
    meals.name = "Meals";
    check.that(flat.group.replaceCategory(meals) == food && flat.group.category(flat.food) == meals, "a category");

    auto const duplicate{refusal(flat.group.addExpense(lunch))};
    check.that(isFailure(duplicate, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_EXPENSE),
               "an entry to add takes no identifier the group holds");

    Member const dan{MemberId(" x"), "Dan"};
    check.that(isFailure(refusal(flat.group.addMember(dan)), ErrorKind::ID, Failure::ID_SURROUNDING_WHITESPACE), "nor one the library refuses");
}

/// A replacement of an entry the group does not hold would change another entry, or report a change it never made; each is refused with the
/// failure that names the entry.
void anEntryTheGroupDoesNotHoldIsNotReplaced(Check &check) noexcept {
    Flat flat{};
    auto const snack{flat.expense("Snack", flat.ana, {flat.ana})};
    auto const expense{refusal(flat.group.replaceExpense(snack))};

    check.that(isFailure(expense, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_EXPENSE) && expense.value().expense() == snack.id,
               "an expense");

    Transfer const cash{flat.ana, flat.bob, LocalCost{flat.euros(500)}, flat.day};
    auto const transfer{refusal(flat.group.replaceTransfer(cash))};

    check.that(isFailure(transfer, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_TRANSFER) && transfer.value().transfer() == cash.id,
               "a transfer");

    Member const carla{"Carla"};
    auto const member{refusal(flat.group.replaceMember(carla))};

    check.that(isFailure(member, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_MEMBER) && member.value().member() == carla.id, "a member");

    Category const travel{"Travel"};
    auto const category{refusal(flat.group.replaceCategory(travel))};

    check.that(isFailure(category, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_CATEGORY) && category.value().category() == travel.id,
               "a category");
    check.that(2UZ == flat.group.members().size() && 2UZ == flat.group.categories().size() && 1UZ == flat.group.expenses().size() &&
                   1UZ == flat.group.transfers().size(),
               "and the group holds what it held");
}

/// An entry the group kept under another identifier than the app gave it would break the app's link to its own record, and a second entry under
/// one identifier would stand for the first in every lookup.
void anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt(Check &check) noexcept {
    Flat flat{};
    Member const carla{MemberId::parse("carla").value(), "Carla"};

    check.that(flat.group.addMember(carla) == carla.id && flat.group.member(carla.id).value() == carla, "a member keeps it");

    auto const memberTwice{refusal(flat.group.addMember(carla))};
    check.that(isFailure(memberTwice, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_MEMBER) && memberTwice.value().member() == carla.id,
               "a second member under it is refused");

    Category lodging{CategoryId::parse("lodging").value(), "Lodging"};
    check.that(flat.group.addCategory(lodging) == lodging.id && flat.group.category(lodging.id).value() == lodging, "a category keeps it");

    lodging.name = "Rooms";
    auto const categoryTwice{refusal(flat.group.addCategory(lodging))};
    check.that(isFailure(categoryTwice, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_CATEGORY) &&
                   categoryTwice.value().category() == lodging.id,
               "a second category under it is refused, whatever its name");

    Expense const receipt{ExpenseId::parse("receipt-17").value(),
                          "Receipt",
                          LocalCost{flat.euros(3'000)},
                          EqualSplit{{flat.ana}},
                          WholeExpenseSplit{EqualSplit{{flat.ana, flat.bob}}},
                          flat.day};
    check.that(flat.group.addExpense(receipt) == receipt.id && flat.group.expense(receipt.id).value() == receipt, "an expense keeps it");

    auto const expenseTwice{refusal(flat.group.addExpense(receipt))};
    check.that(isFailure(expenseTwice, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_EXPENSE) &&
                   expenseTwice.value().expense() == receipt.id,
               "a second expense under it is refused");

    Transfer const cash{TransferId::parse("payment-3").value(), flat.ana, flat.bob, LocalCost{flat.euros(500)}, flat.day};
    check.that(flat.group.addTransfer(cash) == cash.id && flat.group.transfer(cash.id).value() == cash, "a transfer keeps it");

    auto const transferTwice{refusal(flat.group.addTransfer(cash))};
    check.that(isFailure(transferTwice, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_TRANSFER) &&
                   transferTwice.value().transfer() == cash.id,
               "a second transfer under it is refused");
}

/// A split that lost the member whose identifier is not text would divide the amount among the others; every kind of split refuses the whole list.
void aMemberWhoseIdentifierIsNotTextRefusesTheSplitTheyAreIn(Check &check) noexcept {
    Flat flat{};
    MemberId const garbled{"\xff"};

    auto taxi{flat.expense("Taxi", flat.ana, {garbled, flat.bob})};
    check.that(isFailure(refusal(flat.group.addExpense(taxi)), ErrorKind::INVALID_TEXT, std::nullopt), "an equal split");

    taxi.split = WholeExpenseSplit{PartsSplit{{MemberParts(garbled, Parts{100}), MemberParts(flat.bob, Parts{100})}}};
    check.that(isFailure(refusal(flat.group.addExpense(taxi)), ErrorKind::INVALID_TEXT, std::nullopt), "a split by parts");

    taxi.split = WholeExpenseSplit{AmountsSplit{{MemberAmount(garbled, flat.euros(1'000)), MemberAmount(flat.bob, flat.euros(2'000))}}};
    check.that(isFailure(refusal(flat.group.addExpense(taxi)), ErrorKind::INVALID_TEXT, std::nullopt), "a split by amounts");
    check.that(1UZ == flat.group.expenses().size(), "and the group holds the dinner alone");
}

/// A removal that returned something else, or left the entry behind, would let an app show a deleted entry.
void removingAnEntryReturnsItAndForgetsIt(Check &check) noexcept {
    Flat flat{};
    auto const dinner{flat.group.expense(flat.dinner).value().value()};

    check.that(flat.group.removeExpense(flat.dinner) == dinner && !flat.group.expense(flat.dinner).value().has_value(), "an expense");

    auto const repayment{flat.group.transfer(flat.repayment).value().value()};
    check.that(flat.group.removeTransfer(flat.repayment) == repayment && !flat.group.transfer(flat.repayment).value().has_value(), "a transfer");

    auto const food{flat.group.category(flat.food).value().value()};
    check.that(flat.group.removeCategory(flat.food) == food && !flat.group.category(flat.food).value().has_value(), "a category");

    auto const bob{flat.group.member(flat.bob).value().value()};
    check.that(flat.group.removeMember(flat.bob) == bob && !flat.group.member(flat.bob).value().has_value(), "a member no entry names");
}

/// A member removed while entries name them would leave shares nobody owes.
void aMemberInUseIsNotRemoved(Check &check) noexcept {
    Flat flat{};
    auto const refused{refusal(flat.group.removeMember(flat.ana))};

    check.that(isFailure(refused, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_MEMBER_IN_USE), "Ana paid the dinner and received the repayment");
    check.that(refused.has_value() && refused.value().member() == flat.ana && refused.value().expenses() == std::vector<ExpenseId>{flat.dinner} &&
                   refused.value().transfers() == std::vector<TransferId>{flat.repayment},
               "the error names the member and every entry that names them");
}

/// An archived member who could join a new expense would owe money for a trip they left.
void anArchivedMemberJoinsNoNewExpense(Check &check) noexcept {
    Flat flat{};
    flat.group.archiveMember(flat.bob).value();
    check.that(std::optional(true) == flat.group.isArchived(flat.bob).value() && std::optional(false) == flat.group.isArchived(flat.ana).value(),
               "Bob is archived and Ana is not");

    auto reader{flat.group.read()};
    check.that(std::optional(true) == reader.isArchived(flat.bob).value() && std::optional(false) == reader.isArchived(flat.ana).value(),
               "and a read handle sees it");

    reader.release();
    auto const refused{refusal(flat.group.addExpense(flat.expense("Snack", flat.ana, {flat.ana, flat.bob})))};
    check.that(isFailure(refused, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_ARCHIVED_MEMBER) && refused.value().member() == flat.bob,
               "the error names Bob");

    flat.group.unarchiveMember(flat.bob).value();
    check.that(std::optional(false) == flat.group.isArchived(flat.bob).value(), "Bob is back");

    auto const unknown{refusal(flat.group.archiveMember(MemberId("0199a000-0000-7000-8000-00000000ffff")))};
    check.that(isFailure(unknown, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_MEMBER) && unknown.value().member().has_value(),
               "an unknown member");
}

/// A helper that read an entry otherwise than the library would show an app a total the group does not hold.
void theHelpersReadAnEntryAsTheLibraryDoes(Check &check) noexcept {
    Flat flat{};
    Split const split{EqualSplit{{flat.bob, flat.ana}}};

    check.that(members(split) == std::vector<MemberId>{flat.bob, flat.ana}, "a split's members, in the order it lists them");

    auto dinner{flat.expense("Dinner", flat.ana, {flat.bob})};
    dinner.tip = TipRule(PercentageTipValue{Percentage{1'000}}, TipDistribution::EQUAL);
    check.that(members(dinner) == std::vector<MemberId>{flat.ana, flat.bob}, "the payer and the participants, in the order of their identifiers");
    check.that(tipAmount(dinner) == flat.euros(300) && total(dinner) == flat.euros(3'300), "a tip of 10 % on 30.00 EUR");
    check.that("owes 12.00 EUR" == toString(Balance{OwesBalance{flat.euros(1'200)}}), "a balance a member owes");
    check.that("settled" == toString(Balance{SettledBalance{}}), "a settled balance");
    check.that("gets back 12.00 EUR" == toString(Balance{GetsBackBalance{flat.euros(1'200)}}), "a balance owed to a member");

    auto const unknown{refusal(members(Split{EqualSplit{{MemberId(" ana")}}}))};
    check.that(isFailure(unknown, ErrorKind::ID, Failure::ID_SURROUNDING_WHITESPACE), "an identifier that is not one");
    check.that(participants(ExpenseSplit{WholeExpenseSplit{EqualSplit{{flat.bob, flat.ana, flat.bob}}}}) == std::vector<MemberId>{flat.ana, flat.bob},
               "who shares a split's cost, each once, in the order of their identifiers");

    auto const unreadable{refusal(participants(ExpenseSplit{WholeExpenseSplit{EqualSplit{{MemberId(" ana")}}}}))};
    check.that(isFailure(unreadable, ErrorKind::ID, Failure::ID_SURROUNDING_WHITESPACE), "the members who share it are identifiers");
}

/// A line total the layer multiplied itself would round a fractional quantity otherwise than the library, which divides the line, and so show an
/// app a receipt that does not add up to the shares.
void anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    MemberId const ana{"0199a000-0000-7000-8000-000000000001"};
    ExpenseItem cheese{"Cheese", Money(4'200, euro), EqualSplit{{ana}}};

    check.that(Quantity{} == cheese.quantity && lineTotal(cheese) == Money(4'200, euro), "one unit, by default, costs the unit price");

    cheese.quantity = Quantity{20'000};
    check.that(lineTotal(cheese) == Money(8'400, euro), "2 at 42.00 EUR are 84.00 EUR, exactly");

    cheese.quantity = Quantity{3'500};
    check.that(lineTotal(cheese) == Money(1'470, euro), "0.35 at 42.00 EUR is 14.70 EUR");

    ExpenseItem olives{"Olives", Money(100, euro), EqualSplit{{ana}}};
    olives.quantity = Quantity{3'350};
    check.that(lineTotal(olives) == Money(34, euro), "0.335 at 1.00 EUR is 33.5 cents, which rounds half away from zero to 0.34 EUR");

    olives.quantity = Quantity{0};
    check.that(isFailure(refusal(lineTotal(olives)), ErrorKind::MONEY, Failure::MONEY_INVALID_QUANTITY), "an item of no quantity has no line total");
}

static_assert(DiscountScope::LINE == Discount(PercentageDiscountValue{Percentage{1'000}}).scope, "a discount starts off the line at compile time");

/// A discount the layer took itself would round a line otherwise than the library, which divides it, and so show an app a receipt that does not
/// add up to the shares: off each unit, the library rounds each unit's discount, so 50 % off three units of 3.33 EUR leaves a cent less than 50 %
/// off their line.
void aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    MemberId const ana{"0199a000-0000-7000-8000-000000000001"};

    ExpenseItem cheese{"Cheese", Money(333, euro), EqualSplit{{ana}}};
    cheese.quantity = Quantity{30'000};
    check.that(!cheese.discount.has_value() && totalsAre(cheese, euro, {.lineTotalBeforeDiscount = 999, .discountAmount = 0, .lineTotal = 999}),
               "an item starts without a discount, and its line loses nothing");

    Discount halfOffEach{PercentageDiscountValue{Percentage{5'000}}};
    halfOffEach.scope = DiscountScope::UNIT;
    cheese.discount = halfOffEach;
    check.that(totalsAre(cheese, euro, {.lineTotalBeforeDiscount = 999, .discountAmount = 501, .lineTotal = 498}),
               "50 % off each of 3 at 3.33 EUR leaves 1.66 EUR a unit, 4.98 EUR");

    cheese.discount = Discount(PercentageDiscountValue{Percentage{5'000}});
    check.that(totalsAre(cheese, euro, {.lineTotalBeforeDiscount = 999, .discountAmount = 500, .lineTotal = 499}),
               "50 % off their line of 9.99 EUR is 5.00 EUR, rounded half away from zero, which leaves 4.99 EUR");

    ExpenseItem lemonade{"Lemonade", Money(300, euro), EqualSplit{{ana}}};
    lemonade.quantity = Quantity{30'000};

    Discount oneOffEach{FixedDiscountValue{Money(100, euro)}};
    oneOffEach.scope = DiscountScope::UNIT;
    lemonade.discount = oneOffEach;
    check.that(totalsAre(lemonade, euro, {.lineTotalBeforeDiscount = 900, .discountAmount = 300, .lineTotal = 600}),
               "1.00 EUR off each of 3 at 3.00 EUR is 3.00 EUR off their line");

    lemonade.discount = Discount(FixedDiscountValue{Money(100, euro)});
    check.that(totalsAre(lemonade, euro, {.lineTotalBeforeDiscount = 900, .discountAmount = 100, .lineTotal = 800}),
               "1.00 EUR off their line of 9.00 EUR leaves 8.00 EUR");

    ExpenseItem dessert{"Papanași", Money(900, euro), EqualSplit{{ana}}};
    dessert.discount = Discount(PercentageDiscountValue{Percentage{10'000}});
    check.that(totalsAre(dessert, euro, {.lineTotalBeforeDiscount = 900, .discountAmount = 900, .lineTotal = 0}), "100 % off makes a free line");

    Discount wholePrice{FixedDiscountValue{Money(900, euro)}};
    wholePrice.scope = DiscountScope::UNIT;
    dessert.discount = wholePrice;
    check.that(totalsAre(dessert, euro, {.lineTotalBeforeDiscount = 900, .discountAmount = 900, .lineTotal = 0}),
               "and so does the whole price off its unit");
}

/// A discount the library refuses, taken, would bill a line below zero or above its price, or mix currencies on one receipt; every total of the
/// item refuses it with the failure of the rule it breaks, which converts from the generated failure by its number.
void aDiscountTheLineCannotTakeIsRefusedByEveryTotal(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    MemberId const ana{"0199a000-0000-7000-8000-000000000001"};

    ExpenseItem dessert{"Papanași", Money(900, euro), EqualSplit{{ana}}};
    dessert.discount = Discount(FixedDiscountValue{Money(-100, euro)});
    check.that(totalsRefused(dessert, ErrorKind::EXPENSE, Failure::EXPENSE_NEGATIVE_DISCOUNT), "a fixed discount below zero");

    dessert.discount = Discount(PercentageDiscountValue{Percentage{10'001}});
    check.that(totalsRefused(dessert, ErrorKind::EXPENSE, Failure::EXPENSE_DISCOUNT_ABOVE_HUNDRED_PERCENT), "a percentage above 100 %");

    dessert.discount = Discount(PercentageDiscountValue{Percentage{-1}});
    check.that(totalsRefused(dessert, ErrorKind::MONEY, Failure::MONEY_INVALID_PERCENTAGE), "a percentage below zero, which no percentage is");

    dessert.discount = Discount(FixedDiscountValue{Money(1'000, euro)});
    check.that(totalsRefused(dessert, ErrorKind::EXPENSE, Failure::EXPENSE_DISCOUNT_ABOVE_PRICE), "10.00 EUR off a line of 9.00 EUR");

    ExpenseItem lemonade{"Lemonade", Money(300, euro), EqualSplit{{ana}}};
    lemonade.quantity = Quantity{30'000};

    Discount tooMuchOffEach{FixedDiscountValue{Money(301, euro)}};
    tooMuchOffEach.scope = DiscountScope::UNIT;
    lemonade.discount = tooMuchOffEach;
    check.that(totalsRefused(lemonade, ErrorKind::EXPENSE, Failure::EXPENSE_DISCOUNT_ABOVE_PRICE),
               "3.01 EUR off each unit of 3.00 EUR, though their line is 9.00 EUR");

    dessert.discount = Discount(FixedDiscountValue{Money(100, CurrencyCode::of("RON").value())});
    check.that(totalsRefused(dessert, ErrorKind::EXPENSE, Failure::EXPENSE_CURRENCY_MISMATCH), "a fixed discount in another currency than the price");
}

/// A discount lost or changed on its way through the group would bill a line at full price once an app reads the expense back, or take a unit's
/// discount off the line; both kinds of discount, off each unit and off the line, cross to the library and back.
void aDiscountedLineReadsBackFromTheGroupAsItWasAdded(Check &check) noexcept {
    Flat flat{};
    ExpenseItem cheese{"Cheese", flat.euros(333), EqualSplit{{flat.ana, flat.bob}}};
    cheese.quantity = Quantity{30'000};

    Discount halfOffEach{PercentageDiscountValue{Percentage{5'000}}};
    halfOffEach.scope = DiscountScope::UNIT;
    cheese.discount = halfOffEach;

    ExpenseItem wine{"Wine", flat.euros(900), EqualSplit{{flat.ana, flat.bob}}};
    wine.discount = Discount(FixedDiscountValue{flat.euros(100)});

    // The lines come to 4.98, 8.00, and 2.00 EUR.
    Expense const market{"Market", LocalCost{flat.euros(1'498)}, EqualSplit{{flat.ana}},
                         ItemisedExpenseSplit{{cheese, wine, ExpenseItem("Bread", flat.euros(200), EqualSplit{{flat.ana, flat.bob}})}}, flat.day};
    check.that(flat.group.addExpense(market) == market.id && flat.group.expense(market.id) == market,
               "lines with a discount off each unit, off the line, and none read back unchanged");
}

} // namespace eranos::tests
