// The tests of the asynchronous calls, the read handle, the write handle, and the cancellation.

#include "eranos.hpp"
#include "support.hpp"
#include "tests.hpp"

#include <array>
#include <future>
#include <optional>
#include <string>

namespace eranos::tests {
namespace {

using namespace std::string_literals;

} // namespace

/// An asynchronous call that returned otherwise than its synchronous form would give an app two answers to one question.
void everyAsynchronousCallReturnsWhatItsSynchronousFormReturns(Check &check) noexcept {
    Flat flat{};
    auto &group{flat.group};

    check.that(group.idAsync().get() == group.id() && group.nameAsync().get() == group.name(), "the identifier and the name");
    check.that(group.currencyAsync().get() == group.currency() && group.noteAsync().get().value() == group.note(), "the currency and the note");
    check.that(group.languageAsync().get().value() == group.language() && group.saveAsync().get() == group.save(),
               "the language and the saved group");
    check.that(group.categoriesAsync().get() == group.categories() &&
                   group.categoryAsync(flat.food).get().value() == group.category(flat.food).value(),
               "categories");
    check.that(group.expensesAsync().get() == group.expenses() && group.expenseAsync(flat.dinner).get().value() == group.expense(flat.dinner).value(),
               "expenses");
    check.that(group.expenseSharesAsync(flat.dinner).get().value() == group.expenseShares(flat.dinner).value() &&
                   group.summaryAsync().get() == group.summary(),
               "totals");
    check.that(group.membersAsync().get() == group.members() && group.memberAsync(flat.ana).get().value() == group.member(flat.ana).value(),
               "members");
    check.that(std::optional(false) == group.isArchivedAsync(flat.ana).get().value() && std::optional(false) == group.isArchived(flat.ana).value(),
               "whether a member is archived");
    check.that(group.settlementAsync(SettlementStrategy::GREEDY).get() == group.settlement(SettlementStrategy::GREEDY).value(), "a settlement");
    check.that(group.transfersAsync().get() == group.transfers() &&
                   group.transferAsync(flat.repayment).get().value() == group.transfer(flat.repayment).value(),
               "transfers");
    check.that(group.transferAmountAsync(flat.repayment).get().value() == group.transferAmount(flat.repayment).value(), "a transfer's amount");

    auto const lunch{group.addExpenseAsync(flat.expense("Lunch", flat.bob, {flat.ana})).get().value()};
    auto renamed{group.expense(lunch).value().value()};
    renamed.name = "Brunch";
    check.that("Lunch" == group.replaceExpenseAsync(renamed).get().value().name && group.removeExpenseAsync(lunch).get() == renamed,
               "an expense's life");

    auto const cash{group.addTransferAsync(Transfer(flat.ana, flat.bob, LocalCost{flat.euros(100)}, flat.day)).get().value()};
    auto noted{group.transfer(cash).value().value()};
    noted.note = "Coins";
    check.that(!group.replaceTransferAsync(noted).get().value().note.has_value() && group.removeTransferAsync(cash).get() == noted,
               "a transfer's life");

    auto const carla{group.addMemberAsync(Member("Carla")).get().value()};
    auto renamedCarla{group.member(carla).value().value()};
    renamedCarla.firstName = "Carla Maria";
    check.that("Carla" == group.replaceMemberAsync(renamedCarla).get().value().firstName, "a member replaced");

    group.archiveMemberAsync(carla).get().value();
    check.that(std::optional(true) == group.isArchivedAsync(carla).get().value() && std::optional(true) == group.isArchived(carla).value(),
               "a member archived");

    group.unarchiveMemberAsync(carla).get().value();
    check.that(std::optional(false) == group.isArchived(carla).value() && group.removeMemberAsync(carla).get() == renamedCarla,
               "a member unarchived and removed");

    auto const drinks{group.addCategoryAsync(Category("Drinks")).get().value()};
    auto renamedDrinks{group.category(drinks).value().value()};
    renamedDrinks.name = "Coffee";
    check.that("Drinks" == group.replaceCategoryAsync(renamedDrinks).get().value().name && group.removeCategoryAsync(drinks).get() == renamedDrinks,
               "a category");

    group.setNameAsync("Home").get().value();
    group.setNoteAsync("Bills").get().value();
    group.setLanguageAsync(Language::parse("ro-RO").value()).get().value();
    check.that("Home" == group.name() && "Bills" == group.note() && group.language() == Language::parse("ro-RO").value(), "the details set");

    group.clearNoteAsync().get().value();
    group.clearLanguageAsync().get().value();
    check.that(!group.note().has_value() && !group.language().has_value(), "the details cleared");

    group.changeCurrencyAsync(CurrencyCode::of("RON").value(), std::array{CurrencyRate(flat.euro, ExchangeRate::parse("5").value())}).get().value();
    check.that(group.currency() == CurrencyCode::of("RON").value(), "the currency changed");

    auto const loaded{ExpenseGroup::loadAsync(group.save()).get().value()};
    check.that(loaded.save() == group.save(), "a group loaded on a thread of its own");

    auto const unknown{"0199a000-0000-7000-8000-00000000ffff"s};
    check.that(
        !group.categoryAsync(CategoryId(unknown)).get().value().has_value() && !group.expenseAsync(ExpenseId(unknown)).get().value().has_value() &&
            !group.expenseSharesAsync(ExpenseId(unknown)).get().value().has_value() &&
            !group.memberAsync(MemberId(unknown)).get().value().has_value() && !group.isArchivedAsync(MemberId(unknown)).get().value().has_value() &&
            !group.transferAsync(TransferId(unknown)).get().value().has_value() &&
            !group.transferAmountAsync(TransferId(unknown)).get().value().has_value(),
        "a lookup of an identifier nothing has finds none, as the synchronous one does");
}

/// An asynchronous call that dropped the error its synchronous form returns would leave an app waiting for a change that never happened;
/// one given an entry the layer cannot convert would start a call the library never sees.
void anAsynchronousCallReportsTheErrorItsSynchronousFormReturns(Check &check) noexcept {
    Flat flat{};
    MemberId const nobody{"0199a000-0000-7000-8000-00000000ffff"};
    auto removing{flat.group.removeMemberAsync(nobody)};

    check.that(isFailure(refusal(removing.get()), ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_MEMBER), "a call that returns a value");

    auto archiving{flat.group.archiveMemberAsync(nobody)};
    check.that(isFailure(refusal(archiving.get()), ErrorKind::EXPENSE_GROUP, Failure::EXPENSE_GROUP_UNKNOWN_MEMBER), "a call that returns nothing");

    auto asking{flat.group.isArchivedAsync(MemberId(" x"))};
    check.that(isFailure(refusal(asking.get()), ErrorKind::ID, Failure::ID_SURROUNDING_WHITESPACE), "a call that returns an answer");

    auto loading{ExpenseGroup::loadAsync("{")};
    check.that(isFailure(refusal(loading.get()), ErrorKind::INVALID_JSON, std::nullopt), "a load");

    auto adding{flat.group.addCategoryAsync(Category("\xff"))};
    check.that(isFailure(refusal(adding.get()), ErrorKind::INVALID_TEXT, std::nullopt), "an entry whose text is not UTF-8");
    check.that(2UZ == flat.group.categories().size(), "and the group gains no category");
}

/// A read handle that let a change in, or read after its release, would show a report two states of one group.
void aReaderReadsTheGroupUntilItIsReleased(Check &check) noexcept {
    Flat const flat{};
    auto reader{flat.group.read()};

    check.that(reader.id() == flat.group.id() && "Flat" == reader.name() && reader.currency() == flat.euro, "the details");
    check.that("Rent" == reader.note() && reader.language() == Language::parse("pt-PT").value() && reader.save() == flat.group.save(), "the options");
    check.that(reader.categories() == flat.group.categories() && reader.category(flat.food).value() == flat.group.category(flat.food).value(),
               "the categories");
    check.that(reader.expenses() == flat.group.expenses() && reader.expense(flat.dinner).value() == flat.group.expense(flat.dinner).value(),
               "the expenses");
    check.that(reader.expenseShares(flat.dinner).value() == flat.group.expenseShares(flat.dinner).value() && reader.summary() == flat.group.summary(),
               "the totals");
    check.that(reader.members() == flat.group.members() && reader.member(flat.ana).value() == flat.group.member(flat.ana).value(), "the members");
    check.that(std::optional(false) == reader.isArchived(flat.ana).value(), "whether a member is archived");
    check.that(reader.settlement(SettlementStrategy::DIRECT) == flat.group.settlement(SettlementStrategy::DIRECT).value(), "a settlement");
    check.that(reader.transfers() == flat.group.transfers() && reader.transfer(flat.repayment).value() == flat.group.transfer(flat.repayment).value(),
               "the transfers");
    check.that(reader.transferAmount(flat.repayment) == flat.euros(1'000), "a transfer's amount");

    reader.release();
    auto const released{refusal(reader.name())};
    check.that(isFailure(released, ErrorKind::RELEASED, std::nullopt), "a read after the release");
    check.that(released.has_value() && "the handle was released" == released.value().message(), "the message");

    auto const asynchronous{flat.group.readAsync().get().value()};
    check.that("Flat" == asynchronous.name(), "a read handle from an asynchronous call");
}

/// A write handle that let another call in, or ran after its release, would show a report and a change two states of one group;
/// one that answered another way than the group would show an app entries the group does not hold.
void aWriterReadsAndChangesTheGroupUntilItIsReleased(Check &check) noexcept {
    Flat flat{};
    auto const id{flat.group.id()};
    auto const saved{flat.group.save()};
    auto const categories{flat.group.categories()};
    auto const expenses{flat.group.expenses()};
    auto const shares{flat.group.expenseShares(flat.dinner).value()};
    auto const summary{flat.group.summary()};
    auto const members{flat.group.members()};
    auto const settlement{flat.group.settlement(SettlementStrategy::DIRECT).value()};
    auto const transfers{flat.group.transfers()};
    auto writer{flat.group.write()};

    check.that(writer.id() == id && "Flat" == writer.name() && writer.currency() == flat.euro, "the details");
    check.that("Rent" == writer.note() && writer.language() == Language::parse("pt-PT").value() && writer.save() == saved, "the options");
    check.that(writer.categories() == categories && writer.category(flat.food).value() == categories.back(), "the categories");
    check.that(writer.expenses() == expenses && writer.expense(flat.dinner).value() == expenses.front(), "the expenses");
    check.that(writer.expenseShares(flat.dinner).value() == shares && writer.summary() == summary, "the totals");
    check.that(writer.members() == members && writer.member(flat.ana).value() == members.front(), "the members");
    check.that(std::optional(false) == writer.isArchived(flat.ana).value(), "whether a member is archived");
    check.that(writer.settlement(SettlementStrategy::DIRECT) == settlement, "a settlement");
    check.that(writer.transfers() == transfers && writer.transfer(flat.repayment).value() == transfers.front(), "the transfers");
    check.that(writer.transferAmount(flat.repayment) == flat.euros(1'000), "a transfer's amount");
    check.that(writer.setName("Home").has_value() && writer.setNote("Lease").has_value() && writer.clearNote().has_value() &&
                   writer.setLanguage(Language::parse("ro").value()).has_value() && writer.clearLanguage().has_value(),
               "the details change");
    check.that("Home" == writer.name() && !writer.note().value().has_value() && !writer.language().value().has_value(), "and read back changed");

    auto const &food{categories.back()};
    check.that(writer.replaceCategory(food) == food, "a category's replacement");

    auto const &dinner{expenses.front()};
    check.that(writer.replaceExpense(dinner) == dinner && writer.removeExpense(flat.dinner) == dinner && writer.addExpense(dinner) == flat.dinner,
               "an expense's replacement, removal, and return");

    auto const &repayment{transfers.front()};
    check.that(writer.replaceTransfer(repayment) == repayment && writer.removeTransfer(flat.repayment) == repayment &&
                   writer.addTransfer(repayment) == flat.repayment,
               "a transfer's replacement, removal, and return");

    auto const carol{writer.addMember(Member("Carol")).value()};
    auto const popa{writer.member(carol).value().value()};

    check.that(writer.replaceMember(popa) == popa && writer.archiveMember(carol).has_value() &&
                   std::optional(true) == writer.isArchived(carol).value() && writer.unarchiveMember(carol).has_value() &&
                   writer.removeMember(carol) == popa,
               "a member's addition, replacement, archiving, unarchiving, and removal");
    check.that(writer.removeCategory(flat.food) == food && writer.addCategory(food) == flat.food, "a category's removal and return");

    auto const lei{CurrencyCode::of("RON").value()};
    check.that(writer.changeCurrency(lei, std::array{CurrencyRate(flat.euro, ExchangeRate::parse("5").value())}).has_value() &&
                   writer.currency() == lei,
               "a change of currency");

    writer.release();
    auto const released{refusal(writer.name())};
    check.that(isFailure(released, ErrorKind::RELEASED, std::nullopt), "a read after the release");
    check.that(released.has_value() && "the handle was released" == released.value().message(), "the message");
    check.that(isFailure(refusal(writer.setName("Flat")), ErrorKind::RELEASED, std::nullopt), "a change after the release");

    auto asynchronous{flat.group.writeAsync().get().value()};
    check.that(asynchronous.setName("Flat").has_value() && "Flat" == asynchronous.name(), "a write handle from an asynchronous call");
}

/// A cancelled change that still ran would change the group after the app gave the change up; one that kept waiting would hold
/// the worker thread for a lock it no longer needs.
void aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas(Check &check) noexcept {
    Flat flat{};
    auto reader{flat.group.read()};
    Cancellation cancellation{};
    auto changing{
        flat.group.changeCurrencyAsync(CurrencyCode::of("RON").value(), std::array{CurrencyRate(flat.euro, ExchangeRate::parse("5").value())},
                                       &cancellation),
    };

    check.that(!cancellation.isCancelled(), "a cancellation starts uncancelled");

    cancellation.cancel();
    check.that(cancellation.isCancelled(), "and is cancelled once cancelled");
    check.that(isFailure(refusal(changing.get()), ErrorKind::CANCELLED, std::nullopt), "the change reports its cancellation");

    reader.release();
    check.that(flat.group.currency() == flat.euro, "the group keeps its currency");

    auto const late{refusal(flat.group.nameAsync(&cancellation).get())};
    check.that(isFailure(late, ErrorKind::CANCELLED, std::nullopt), "a call given a cancelled cancellation does not run");
}

/// A kind of call whose outcome lost its failure would leave the app's future waiting, or hand it a value the library never
/// gave; a call given a cancelled cancellation reports the cancellation, whatever it returns.
void everyKindOfAsynchronousCallReportsItsCancellation(Check &check) noexcept {
    Flat flat{};
    Cancellation cancelled{};
    cancelled.cancel();

    auto const reportsIt{[](std::optional<Error> const &error) noexcept { return isFailure(error, ErrorKind::CANCELLED, std::nullopt); }};
    check.that(reportsIt(refusal(flat.group.categoriesAsync(&cancelled).get())), "the categories");
    check.that(reportsIt(refusal(flat.group.categoryAsync(flat.food, &cancelled).get())), "a category");
    check.that(reportsIt(refusal(flat.group.currencyAsync(&cancelled).get())), "the currency");
    check.that(reportsIt(refusal(flat.group.expensesAsync(&cancelled).get())), "the expenses");
    check.that(reportsIt(refusal(flat.group.expenseAsync(flat.dinner, &cancelled).get())), "an expense");
    check.that(reportsIt(refusal(flat.group.expenseSharesAsync(flat.dinner, &cancelled).get())), "an expense's shares");
    check.that(reportsIt(refusal(flat.group.isArchivedAsync(flat.ana, &cancelled).get())), "whether a member is archived");
    check.that(reportsIt(refusal(flat.group.membersAsync(&cancelled).get())), "the members");
    check.that(reportsIt(refusal(flat.group.readAsync(&cancelled).get())), "a read handle");
    check.that(reportsIt(refusal(flat.group.settlementAsync(SettlementStrategy::DIRECT, &cancelled).get())), "a settlement");
    check.that(reportsIt(refusal(flat.group.summaryAsync(&cancelled).get())), "the summary");
    check.that(reportsIt(refusal(flat.group.transferAmountAsync(flat.repayment, &cancelled).get())), "a transfer's amount");
    check.that(reportsIt(refusal(flat.group.transfersAsync(&cancelled).get())), "the transfers");
    check.that(reportsIt(refusal(flat.group.transferAsync(flat.repayment, &cancelled).get())), "a transfer");
    check.that(reportsIt(refusal(flat.group.writeAsync(&cancelled).get())), "a write handle");
}

} // namespace eranos::tests
