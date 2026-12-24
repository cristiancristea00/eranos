// The tests of the group: its details, its lookups, its totals and settlements, a change of currency, a saved group, and
// every error a change reports with what it holds.

#include "eranos.hpp"
#include "support.hpp"
#include "tests.hpp"

#include <algorithm>
#include <array>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace eranos::tests {
namespace {

using namespace std::string_literals;

/// Every strategy, in the order they are declared.
constexpr std::array STRATEGIES{
    SettlementStrategy::ADAPTIVE,
    SettlementStrategy::MINIMUM_TRANSFERS,
    SettlementStrategy::GREEDY,
    SettlementStrategy::DIRECT,
};

} // namespace

/// A group that started without the identifier and the details it was given, or whose details did not change as asked, would show an app a name
/// or a language the user replaced.
void aGroupHoldsItsDetailsAndChangesThem(Check &check) noexcept {
    Flat flat{};
    check.that(!flat.group.id().value().empty(), "the group has an identifier");
    check.that("Flat" == flat.group.name() && flat.group.currency() == flat.euro, "the name and the currency");
    check.that("Rent" == flat.group.note() && flat.group.language() == Language::parse("pt-PT").value(), "the options it started with");

    flat.group.setName("Home").value();
    flat.group.setNote(" Rent and bills ").value();
    flat.group.setLanguage(Language::parse("ro-RO").value());
    check.that("Home" == flat.group.name() && "Rent and bills" == flat.group.note() && flat.group.language() == Language::parse("ro-RO").value(),
               "the details as set, the note trimmed");

    flat.group.clearNote();
    flat.group.clearLanguage();
    check.that(!flat.group.note().has_value() && !flat.group.language().has_value(), "the details cleared");

    {
        auto const reader{flat.group.read()};
        check.that(!reader.note().value().has_value() && !reader.language().value().has_value(), "and cleared through a read handle");
    }

    flat.group.setNote("Rent").value();
    flat.group.setNote(" ").value();
    check.that(!flat.group.note().has_value(), "blank text clears the note");
    check.that(isFailure(refusal(flat.group.setName(" ")), ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_EMPTY_NAME), "a blank name");
    check.that(isFailure(refusal(flat.group.setNote("\xff")), ErrorKind::INVALID_TEXT, std::nullopt), "a note that is not text");

    auto const trip{ExpenseGroup::create("Trip", flat.euro).value()};
    check.that(!trip.note().has_value() && !trip.language().has_value(), "a group made without options has neither");
    check.that(trip.id() != flat.group.id(), "a group made without an identifier has a generated one of its own");
    check.that(isFailure(refusal(ExpenseGroup::create(" ", flat.euro)), ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_EMPTY_NAME),
               "a group needs a name");

    auto const home{ExpenseGroup::create(ExpenseGroupId::parse("home").value(), "Home", flat.euro).value()};
    check.that(ExpenseGroupId("home") == home.id(), "a group under the app's identifier keeps it");

    auto const refused{refusal(ExpenseGroup::create(ExpenseGroupId(" x"), "Home", flat.euro))};
    check.that(isFailure(refused, ErrorKind::ID, Failure::ID_SURROUNDING_WHITESPACE), "an identifier the library refuses");
}

/// Totals that did not add up would tell a member they owe what they do not.
void theSummaryAndTheSharesAddUp(Check &check) noexcept {
    Flat flat{};
    auto const summary{flat.group.summary()};

    check.that(summary.totalSpent == flat.euros(3'000), "the dinner is all that was spent");
    check.that(summary.categoryTotals == std::vector<CategoryTotal>{CategoryTotal(flat.food, flat.euros(3'000))}, "all of it on food");

    auto const ana{std::ranges::find_if(summary.members, [&](MemberSummary const &member) noexcept { return member.member == flat.ana; })};
    check.that(ana != summary.members.end() && ana->paid == flat.euros(3'000) && ana->share == flat.euros(1'500) &&
                   ana->received == flat.euros(1'000) && ana->sent == flat.euros(0) && ana->net == flat.euros(500) &&
                   ana->balance == Balance{GetsBackBalance{flat.euros(500)}},
               "Ana paid 30.00, consumed 15.00, and got 10.00 back, so she is owed 5.00");
    check.that(2UZ == summary.memberCategoryTotals.size(), "both members have a share of the food");
    check.that(summary.member(flat.ana) == *ana, "Ana's totals, looked up");

    MemberId const stranger{"nobody"};
    auto const zero{flat.euros(0)};

    check.that(summary.member(stranger) == MemberSummary(stranger, zero, zero, zero, zero, zero, SettledBalance{}),
               "the totals of a member without entries are zero and settled");
    check.that(summary.categoryTotal(flat.food) == flat.euros(3'000) && summary.categoryTotal(CategoryId::uncategorised()) == zero,
               "the spending in a category, and zero in one without expenses");
    check.that(summary.memberCategoryTotal(flat.ana, flat.food) == flat.euros(1'500) &&
                   summary.memberCategoryTotal(flat.ana, CategoryId::uncategorised()) == zero &&
                   summary.memberCategoryTotal(stranger, flat.food) == zero,
               "a member's share of a category's spending, and zero where they have none");

    auto const shares{flat.group.expenseShares(flat.dinner).value()};
    check.that(shares.has_value() && shares.value().total == flat.euros(3'000) && shares.value().tip == flat.euros(0) &&
                   2UZ == shares.value().members.size(),
               "the dinner's shares");
}

/// A strategy that settled otherwise than the library would ask a member to pay twice.
void eachStrategySettlesEveryBalance(Check &check) noexcept {
    Flat flat{};

    for (auto const strategy : STRATEGIES) {
        auto const settlement{flat.group.settlement(strategy).value()};

        // The fixture's two balances are well within the adaptive strategy's limit, so it settles them exactly.
        auto const computedBy{SettlementStrategy::ADAPTIVE == strategy ? SettlementStrategy::MINIMUM_TRANSFERS : strategy};
        check.that(settlement.strategy == computedBy, "the plan names the strategy whose plan it is");
        check.that(settlement.payments == std::vector<Payment>{Payment(flat.bob, flat.ana, flat.euros(500))}, "Bob pays Ana 5.00");
    }

    auto const payment{flat.group.settlement(SettlementStrategy::GREEDY).value().payments.front()};
    Transfer const repayment{payment, flat.day};

    check.that(repayment.sender == flat.bob && repayment.receiver == flat.ana && repayment.cost == Cost{LocalCost{flat.euros(500)}} &&
                   repayment.date == flat.day,
               "a transfer from the payment's sender to its receiver, of its amount, on the day given");
    check.that(Transfer(repayment.id, payment, flat.day) == repayment, "and the same under its identifier");

    static_cast<void>(flat.group.addTransfer(repayment).value());
    auto const members{flat.group.summary().members};
    check.that(std::ranges::all_of(members, [](MemberSummary const &member) noexcept { return member.balance == Balance{SettledBalance{}}; }),
               "once Bob pays, every balance is settled");
}

/// A strategy that converted to another would settle by a plan the app did not ask for, or name another than the one that made it. No
/// settlement holds the adaptive strategy, so only this round trip converts it back from the generated value.
void everyStrategyConvertsToTheGeneratedOneAndBack(Check &check) noexcept {
    for (auto const strategy : STRATEGIES) {
        check.that(detail::fromDetail(detail::toDetail(strategy)) == strategy, "the strategy converts to the generated one and back");
    }
}

/// A change of currency that left an entry unconverted, or took a rate it was not given, would mix currencies in the totals.
void aChangeOfCurrencyConvertsEveryEntry(Check &check) noexcept {
    Flat flat{};
    auto const lei{CurrencyCode::of("RON").value()};
    auto const missing{refusal(flat.group.changeCurrency(lei, {}))};

    check.that(isFailure(missing, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_MISSING_EXCHANGE_RATE) && flat.euro == missing.value().currency(),
               "the euro needs a rate");

    auto const rate{CurrencyRate(flat.euro, ExchangeRate::parse("5").value())};
    auto const twice{refusal(flat.group.changeCurrency(lei, std::array{rate, rate}))};

    check.that(isFailure(twice, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_EXCHANGE_RATE) && flat.euro == twice.value().currency(),
               "one rate per currency");

    auto converted{flat.expense("Taxi", flat.ana, {flat.ana})};
    converted.cost = ConvertedCost{.amount = flat.euros(1'000), .rate = ExchangeRate::parse("1").value()};

    auto const unexpected{refusal(flat.group.addExpense(converted))};
    check.that(isFailure(unexpected, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNEXPECTED_EXCHANGE_RATE),
               "an amount in the group currency has no rate");

    auto local{converted};
    local.cost = LocalCost{Money(1'000, lei)};

    auto const unconverted{refusal(flat.group.addExpense(local))};
    check.that(isFailure(unconverted, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_MISSING_EXCHANGE_RATE) &&
                   lei == unconverted.value().currency(),
               "an amount in another currency needs a rate");

    flat.group.changeCurrency(lei, std::array{rate}).value();
    check.that(flat.group.currency() == lei && flat.group.summary().totalSpent == Money(15'000, lei), "30.00 EUR at 5 is 150.00 RON");
}

/// A saved group that loaded otherwise than it was saved would lose entries between two runs of an app.
void aSavedGroupLoadsAsItWasSaved(Check &check) noexcept {
    Flat const flat{};
    auto const json{flat.group.save()};

    check.that(ExpenseGroup::load(json).value().save() == json, "the loaded group saves the same text");

    auto const broken{refusal(ExpenseGroup::load("{"))};
    check.that(isFailure(broken, ErrorKind::INVALID_JSON, std::nullopt) && 1 == broken.value().line() && 1 == broken.value().column(),
               "where the text stops being JSON");

    auto tampered{json};
    auto const format{tampered.find("\"format\": 4")};

    tampered.replace(format, std::string_view("\"format\": 4").size(), "\"format\": 5");
    auto const newer{refusal(ExpenseGroup::load(tampered))};
    check.that(isFailure(newer, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNSUPPORTED_FORMAT) && 5 == newer.value().format(),
               "a format this release cannot read");
    check.that("unsupported group format 5: this version reads format 4" == newer.value().message(), "the format it reads");
}

/// An identifier that is not one would reach the library as no entry's, or as another's; each of the group's lookups refuses it with
/// the failure of the rule it breaks, which converts from the generated failure by its number.
void anIdentifierThatIsNotOneIsRefusedByEveryLookup(Check &check) noexcept {
    Flat const flat{};

    for (auto const &[failure, text] : refusedTexts()) {
        check.that(isFailure(refusal(flat.group.category(CategoryId(text))), ErrorKind::ID, failure), "a category");
        check.that(isFailure(refusal(flat.group.expense(ExpenseId(text))), ErrorKind::ID, failure), "an expense");
        check.that(isFailure(refusal(flat.group.expenseShares(ExpenseId(text))), ErrorKind::ID, failure), "an expense's shares");
        check.that(isFailure(refusal(flat.group.member(MemberId(text))), ErrorKind::ID, failure), "a member");
        check.that(isFailure(refusal(flat.group.transfer(TransferId(text))), ErrorKind::ID, failure), "a transfer");
        check.that(isFailure(refusal(flat.group.transferAmount(TransferId(text))), ErrorKind::ID, failure), "a transfer's amount");
    }
}

/// A lookup that reported an error for an identifier nothing has, or found an entry or an answer for it, would make an app treat a deleted
/// entry as a failure, or show one that is gone, or a member who left as active; each lookup, on the group and on a read handle, finds none and
/// reports no error.
void aLookupOfAnIdentifierNothingHasFindsNone(Check &check) noexcept {
    Flat const flat{};
    auto const unknown{"0199a000-0000-7000-8000-00000000ffff"s};
    CategoryId const category{unknown};
    ExpenseId const expense{unknown};
    MemberId const member{unknown};
    TransferId const transfer{unknown};
    auto const findsNone{[](auto const &result) noexcept { return result.has_value() && !result.value().has_value(); }};

    check.that(findsNone(flat.group.category(category)) && findsNone(flat.group.expense(expense)) && findsNone(flat.group.expenseShares(expense)) &&
                   findsNone(flat.group.member(member)) && findsNone(flat.group.isArchived(member)) && findsNone(flat.group.transfer(transfer)) &&
                   findsNone(flat.group.transferAmount(transfer)),
               "the group's lookups");

    auto const reader{flat.group.read()};
    check.that(findsNone(reader.category(category)) && findsNone(reader.expense(expense)) && findsNone(reader.expenseShares(expense)) &&
                   findsNone(reader.member(member)) && findsNone(reader.isArchived(member)) && findsNone(reader.transfer(transfer)) &&
                   findsNone(reader.transferAmount(transfer)),
               "the read handle's lookups");
}

/// An error that lost what it holds would leave an app unable to say which entry, amount, or category the library refused.
void everyErrorHoldsWhatItsFailureHolds(Check &check) noexcept {
    Flat flat{};
    auto uneven{flat.expense("Uneven", flat.ana, {})};
    uneven.split = WholeExpenseSplit{AmountsSplit{{MemberAmount(flat.ana, flat.euros(1'000))}}};

    auto const amounts{refusal(flat.group.addExpense(uneven))};
    check.that(isFailure(amounts, ErrorKind::EXPENSE, Failure::EXPENSE_AMOUNTS_DO_NOT_ADD_UP) && amounts.value().actual() == flat.euros(1'000) &&
                   amounts.value().expectedAmount() == flat.euros(3'000),
               "the amounts and what they should add up to");

    auto foreign{uneven};
    auto const lei{CurrencyCode::of("RON").value()};

    foreign.split = WholeExpenseSplit{AmountsSplit{{MemberAmount(flat.ana, Money(3'000, lei))}}};
    auto const currencies{refusal(flat.group.addExpense(foreign))};
    check.that(isFailure(currencies, ErrorKind::EXPENSE, Failure::EXPENSE_CURRENCY_MISMATCH) && flat.euro == currencies.value().expectedCurrency() &&
                   lei == currencies.value().foundCurrency(),
               "the expense's currency and the share's");

    auto halves{uneven};
    halves.split = WholeExpenseSplit{PercentagesSplit{{MemberPercentage(flat.ana, Percentage{5'000})}}};

    auto const percentages{refusal(flat.group.addExpense(halves))};
    check.that(isFailure(percentages, ErrorKind::EXPENSE, Failure::EXPENSE_PERCENTAGES_DO_NOT_ADD_UP) &&
                   5'000 == percentages.value().totalBasisPoints(),
               "what the percentages add up to");

    auto const duplicate{refusal(flat.group.addCategory(Category("food")))};
    check.that(isFailure(duplicate, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_DUPLICATE_CATEGORY_NAME) &&
                   duplicate.value().existing() == flat.food,
               "the category that has the name");

    CategoryId const absent{"0199a000-0000-7000-8000-00000000ffff"};
    auto uncategorised{flat.expense("Taxi", flat.ana, {flat.ana})};
    uncategorised.category = absent;

    auto const category{refusal(flat.group.addExpense(uncategorised))};
    check.that(isFailure(category, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_CATEGORY) && category.value().category() == absent,
               "the unknown category");

    auto const expense{refusal(flat.group.removeExpense(ExpenseId("0199a000-0000-7000-8000-00000000ffff")))};
    check.that(isFailure(expense, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_EXPENSE) && expense.value().expense().has_value(),
               "the unknown expense");

    auto const transfer{refusal(flat.group.removeTransfer(TransferId("0199a000-0000-7000-8000-00000000ffff")))};
    check.that(isFailure(transfer, ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_TRANSFER) && transfer.value().transfer().has_value(),
               "the unknown transfer");

    auto const identifier{refusal(flat.group.member(MemberId("a\tb")))};
    check.that(isFailure(identifier, ErrorKind::ID, Failure::ID_CONTROL_CHARACTER), "text that is no identifier");
    check.that(identifier.has_value() && !identifier.value().balances().has_value() && !identifier.value().actual().has_value() &&
                   !identifier.value().reason().has_value(),
               "an error holds only what its failure holds");
}

} // namespace eranos::tests
