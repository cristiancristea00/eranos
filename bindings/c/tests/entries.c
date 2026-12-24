// The tests of the entries: splits, items, tips, costs, expenses, transfers, members and their accounts, categories, and
// balances, each through the functions that make and read it.

#include "eranos.h"
#include "support.h"
#include "tests.h"

#include <stddef.h>
#include <stdint.h>
#include <string.h>

/// A member's share that read back otherwise than it was made would divide an amount among the wrong members.
void everyShareOfASplitReadsBackAsItWasMade(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosMoney *const ten = euros(1'000);

    EranosMemberAmount *amount = nullptr;
    checkSucceeded(check, eranosMemberAmountCreate("ana", ten, &amount), "a member's amount");
    checkThat(check, isAmount(eranosMemberAmountAmount(amount), 1'000, "EUR"), "its amount");

    eranosMemberAmountMember(amount, text);
    checkThat(check, isText(text, "ana"), "its member");

    EranosMoney *const twenty = euros(2'000);
    eranosMemberAmountSetAmount(amount, twenty);
    checkSucceeded(check, eranosMemberAmountSetMember(amount, "bob"), "a member is set");

    eranosMemberAmountMember(amount, text);
    checkThat(check, isAmount(eranosMemberAmountAmount(amount), 2'000, "EUR") && isText(text, "bob"), "the last value set wins");
    checkThat(check, isKind(eranosMemberAmountSetMember(amount, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member is text");

    EranosMemberAmountList *const amounts = eranosMemberAmountListCreate();
    checkThat(check, eranosMemberAmountListIsEmpty(amounts), "an empty list of amounts");

    eranosMemberAmountListPush(amounts, amount);
    EranosMemberAmount *const firstAmount = eranosMemberAmountListGet(amounts, 0U);
    checkThat(check, 1U == eranosMemberAmountListLength(amounts) && nullptr != firstAmount && nullptr == eranosMemberAmountListGet(amounts, 1U),
              "one amount");
    eranosMemberAmountDestroy(firstAmount);

    EranosMemberParts *parts = nullptr;
    checkSucceeded(check, eranosMemberPartsCreate("ana", 100, &parts), "a member's parts");

    eranosMemberPartsSetHundredths(parts, 50);
    checkSucceeded(check, eranosMemberPartsSetMember(parts, "bob"), "a member is set");

    eranosMemberPartsMember(parts, text);
    checkThat(check, 50 == eranosMemberPartsHundredths(parts) && isText(text, "bob"), "half a part for Bob");
    checkThat(check, isKind(eranosMemberPartsSetMember(parts, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member is text");

    EranosMemberPartsList *const partsList = eranosMemberPartsListCreate();
    checkThat(check, eranosMemberPartsListIsEmpty(partsList), "an empty list of parts");

    eranosMemberPartsListPush(partsList, parts);
    EranosMemberParts *const firstParts = eranosMemberPartsListGet(partsList, 0U);
    checkThat(check, 1U == eranosMemberPartsListLength(partsList) && nullptr != firstParts && nullptr == eranosMemberPartsListGet(partsList, 1U),
              "one");
    eranosMemberPartsDestroy(firstParts);

    EranosMemberPercentage *percentage = nullptr;
    checkSucceeded(check, eranosMemberPercentageCreate("ana", 10'000, &percentage), "a member's percentage");

    eranosMemberPercentageSetBasisPoints(percentage, 5'000);
    checkSucceeded(check, eranosMemberPercentageSetMember(percentage, "bob"), "a member is set");

    eranosMemberPercentageMember(percentage, text);
    checkThat(check, 5'000 == eranosMemberPercentageBasisPoints(percentage) && isText(text, "bob"), "half for Bob");
    checkThat(check, isKind(eranosMemberPercentageSetMember(percentage, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member is text");

    EranosMemberPercentageList *const percentages = eranosMemberPercentageListCreate();
    checkThat(check, eranosMemberPercentageListIsEmpty(percentages), "an empty list of percentages");

    eranosMemberPercentageListPush(percentages, percentage);
    EranosMemberPercentage *const firstPercentage = eranosMemberPercentageListGet(percentages, 0U);
    checkThat(check,
              1U == eranosMemberPercentageListLength(percentages) && nullptr != firstPercentage &&
                  nullptr == eranosMemberPercentageListGet(percentages, 1U),
              "one percentage");
    eranosMemberPercentageDestroy(firstPercentage);

    EranosMemberAmount *none = nullptr;
    checkThat(check, isKind(eranosMemberAmountCreate("\xff", ten, &none), ERANOS_ERROR_KIND_INVALID_TEXT), "an amount's member is text");

    EranosMemberParts *noParts = nullptr;
    checkThat(check, isKind(eranosMemberPartsCreate("\xff", 1, &noParts), ERANOS_ERROR_KIND_INVALID_TEXT), "a part's member is text");

    EranosMemberPercentage *noPercentage = nullptr;
    checkThat(check, isKind(eranosMemberPercentageCreate("\xff", 1, &noPercentage), ERANOS_ERROR_KIND_INVALID_TEXT), "a percentage's member is text");

    EranosSplit *const byAmounts = eranosSplitCreateAmounts(amounts);
    EranosSplit *const byParts = eranosSplitCreateParts(partsList);
    EranosSplit *const byPercentages = eranosSplitCreatePercentages(percentages);
    EranosSplit *const equal = equally("ana", "bob");

    checkThat(check,
              ERANOS_SPLIT_KIND_AMOUNTS == eranosSplitKind(byAmounts) && ERANOS_SPLIT_KIND_PARTS == eranosSplitKind(byParts) &&
                  ERANOS_SPLIT_KIND_PERCENTAGES == eranosSplitKind(byPercentages) && ERANOS_SPLIT_KIND_EQUAL == eranosSplitKind(equal),
              "each split has its kind");

    EranosMemberAmountList *const readAmounts = eranosSplitAmountsShares(byAmounts);
    EranosMemberPartsList *const readParts = eranosSplitPartsShares(byParts);
    EranosMemberPercentageList *const readPercentages = eranosSplitPercentagesShares(byPercentages);

    checkThat(check, nullptr != readAmounts && 1U == eranosMemberAmountListLength(readAmounts) && nullptr != readParts && nullptr != readPercentages,
              "each split holds its shares");
    checkThat(check,
              nullptr == eranosSplitAmountsShares(equal) && nullptr == eranosSplitPartsShares(equal) &&
                  nullptr == eranosSplitPercentagesShares(equal) && nullptr == eranosSplitEqualMembers(byAmounts),
              "and none of another kind's");
    checkThat(check, listsMembers(eranosSplitEqualMembers(equal), "ana", "bob"), "an equal split holds its members");

    EranosSplit *const unreadable = equally(" ana", nullptr);
    EranosTextList *participants = nullptr;
    checkThat(check, isFailure(eranosSplitMembers(unreadable, &participants), ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE),
              "a split's members are identifiers");

    eranosSplitDestroy(unreadable);
    eranosMemberPercentageListDestroy(readPercentages);
    eranosMemberPartsListDestroy(readParts);
    eranosMemberAmountListDestroy(readAmounts);
    eranosSplitDestroy(equal);
    eranosSplitDestroy(byPercentages);
    eranosSplitDestroy(byParts);
    eranosSplitDestroy(byAmounts);
    eranosMemberPercentageListDestroy(percentages);
    eranosMemberPercentageDestroy(percentage);
    eranosMemberPartsListDestroy(partsList);
    eranosMemberPartsDestroy(parts);
    eranosMemberAmountListDestroy(amounts);
    eranosMemberAmountDestroy(amount);
    eranosMoneyDestroy(twenty);
    eranosMoneyDestroy(ten);
    eranosTextDestroy(text);
}

/// An item, a tip, or a cost that read back otherwise than it was made would bill a receipt otherwise than it reads.
void itemsTipsAndCostsReadBackAsTheyWereMade(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosMoney *const twelve = euros(1'200);
    EranosSplit *const both = equally("ana", "bob");

    EranosExpenseItem *item = nullptr;
    checkSucceeded(check, eranosExpenseItemCreate("Pizza", twelve, both, &item), "an item");
    checkThat(check, ERANOS_QUANTITY_ONE == eranosExpenseItemQuantity(item), "one unit, by default");

    eranosExpenseItemSetQuantity(item, 20'000);
    checkSucceeded(check, eranosExpenseItemSetName(item, "Pizzas"), "a name is set");

    EranosSplit *const ana = equally("ana", nullptr);
    eranosExpenseItemSetSplit(item, ana);

    EranosMoney *const eleven = euros(1'100);
    eranosExpenseItemSetUnitPrice(item, eleven);
    eranosExpenseItemName(item, text);

    EranosSplit *const itemSplit = eranosExpenseItemSplit(item);
    checkThat(check,
              isText(text, "Pizzas") && 20'000 == eranosExpenseItemQuantity(item) && isAmount(eranosExpenseItemUnitPrice(item), 1'100, "EUR") &&
                  listsMembers(eranosSplitEqualMembers(itemSplit), "ana", nullptr),
              "the item as set");
    checkThat(check, isKind(eranosExpenseItemSetName(item, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a name is text");

    EranosExpenseItem *noItem = nullptr;
    checkThat(check, isKind(eranosExpenseItemCreate("\xff", twelve, both, &noItem), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == noItem,
              "an item's name is text");

    EranosExpenseItemList *const items = eranosExpenseItemListCreate();
    checkThat(check, eranosExpenseItemListIsEmpty(items), "an empty list of items");

    eranosExpenseItemListPush(items, item);
    EranosExpenseItem *const firstItem = eranosExpenseItemListGet(items, 0U);
    checkThat(check, 1U == eranosExpenseItemListLength(items) && nullptr != firstItem && nullptr == eranosExpenseItemListGet(items, 1U), "one item");
    eranosExpenseItemDestroy(firstItem);

    EranosExpenseSplit *const itemised = eranosExpenseSplitCreateItemised(items);
    EranosExpenseSplit *const whole = eranosExpenseSplitCreateWhole(both);
    EranosExpenseItemList *const readItems = eranosExpenseSplitItems(itemised);
    EranosSplit *const readSplit = eranosExpenseSplitSplit(whole);

    checkThat(check,
              ERANOS_EXPENSE_SPLIT_KIND_ITEMISED == eranosExpenseSplitKind(itemised) && nullptr != readItems &&
                  nullptr == eranosExpenseSplitSplit(itemised),
              "an itemised split holds its items");
    checkThat(check,
              ERANOS_EXPENSE_SPLIT_KIND_WHOLE == eranosExpenseSplitKind(whole) && nullptr != readSplit && nullptr == eranosExpenseSplitItems(whole),
              "a whole split holds its split");

    EranosTextList *sharing = nullptr;
    checkSucceeded(check, eranosExpenseSplitParticipants(whole, &sharing), "who shares a whole split");
    checkThat(check, listsMembers(sharing, "ana", "bob"), "each once, in identifier order");
    checkSucceeded(check, eranosExpenseSplitParticipants(itemised, &sharing), "who shares an itemised split");
    checkThat(check, listsMembers(sharing, "ana", nullptr), "every line's members, each once");

    EranosSplit *const unread = equally(" ana", nullptr);
    EranosExpenseSplit *const unreadable = eranosExpenseSplitCreateWhole(unread);

    checkThat(check,
              isFailure(eranosExpenseSplitParticipants(unreadable, &sharing), ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE) &&
                  nullptr == sharing,
              "the members who share it are identifiers");
    eranosExpenseSplitDestroy(unreadable);
    eranosSplitDestroy(unread);

    EranosMoney *const three = euros(300);
    EranosTipValue *const fixed = eranosTipValueCreateFixed(three);
    EranosTipValue *const tenPercent = eranosTipValueCreatePercentage(1'000);

    int32_t basisPoints = 0;
    checkThat(check,
              ERANOS_TIP_VALUE_KIND_FIXED == eranosTipValueKind(fixed) && isAmount(eranosTipValueAmount(fixed), 300, "EUR") &&
                  !eranosTipValueBasisPoints(fixed, &basisPoints),
              "a fixed tip holds its amount");
    checkThat(check,
              ERANOS_TIP_VALUE_KIND_PERCENTAGE == eranosTipValueKind(tenPercent) && eranosTipValueBasisPoints(tenPercent, &basisPoints) &&
                  1'000 == basisPoints && nullptr == eranosTipValueAmount(tenPercent),
              "a percentage tip holds its basis points");

    EranosTipRule *const tip = eranosTipRuleCreate(fixed);
    eranosTipRuleSetDistribution(tip, ERANOS_TIP_DISTRIBUTION_EQUAL);
    eranosTipRuleSetValue(tip, tenPercent);
    eranosTipRuleSetDistribution(tip, ERANOS_TIP_DISTRIBUTION_PROPORTIONAL);

    EranosTipValue *const tipValue = eranosTipRuleValue(tip);
    checkThat(check,
              ERANOS_TIP_DISTRIBUTION_PROPORTIONAL == eranosTipRuleDistribution(tip) &&
                  ERANOS_TIP_VALUE_KIND_PERCENTAGE == eranosTipValueKind(tipValue),
              "a tip as set");

    EranosCost *const local = eranosCostCreateLocal(twelve);
    EranosMoney *const lei = amountOf(5'000, "RON");

    EranosCost *converted = nullptr;
    checkSucceeded(check, eranosCostCreateConverted(lei, "0.2", &converted), "a converted cost");
    checkThat(check,
              ERANOS_COST_KIND_LOCAL == eranosCostKind(local) && isAmount(eranosCostAmount(local), 1'200, "EUR") && !eranosCostRate(local, text),
              "a local cost has no rate");
    checkThat(check,
              ERANOS_COST_KIND_CONVERTED == eranosCostKind(converted) && isAmount(eranosCostAmount(converted), 5'000, "RON") &&
                  eranosCostRate(converted, text) && isText(text, "0.2"),
              "a converted cost holds its rate");

    EranosCost *noCost = nullptr;
    checkThat(check, isKind(eranosCostCreateConverted(lei, "\xff", &noCost), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == noCost, "a rate is text");

    eranosCostDestroy(converted);
    eranosCostDestroy(local);
    eranosMoneyDestroy(lei);
    eranosTipValueDestroy(tipValue);
    eranosTipRuleDestroy(tip);
    eranosTipValueDestroy(tenPercent);
    eranosTipValueDestroy(fixed);
    eranosMoneyDestroy(three);
    eranosSplitDestroy(readSplit);
    eranosExpenseItemListDestroy(readItems);
    eranosExpenseSplitDestroy(whole);
    eranosExpenseSplitDestroy(itemised);
    eranosExpenseItemListDestroy(items);
    eranosSplitDestroy(itemSplit);
    eranosMoneyDestroy(eleven);
    eranosSplitDestroy(ana);
    eranosExpenseItemDestroy(item);
    eranosSplitDestroy(both);
    eranosMoneyDestroy(twelve);
    eranosTextDestroy(text);
}

/// An expense whose fields did not read back as set would change what an app shows after it edits one.
void anExpenseReadsBackEveryFieldItWasGiven(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosExpense *const expense = expenseOf("Dinner", "ana", "ana", "bob");

    eranosExpenseId(expense, text);
    checkThat(check, eranosTextLength(text) == strlen("0199a000-0000-7000-8000-000000000001"), "a new expense has a generated identifier");
    checkThat(check, isUncategorised(expense) && isNoTip(eranosExpenseTip(expense)), "in the built-in category, with the no-tip rule");
    checkThat(check, !eranosExpenseNote(expense, text), "and no note");

    EranosTimeOfDay time = {.hour = 0, .minute = 0};
    checkThat(check, !eranosExpenseTime(expense, &time), "nor time");
    checkSucceeded(check, eranosExpenseSetId(expense, "0199a000-0000-7000-8000-000000000001"), "an identifier is set");
    checkSucceeded(check, eranosExpenseSetName(expense, "Lunch"), "a name");
    checkSucceeded(check, eranosExpenseSetCategory(expense, "0199a000-0000-7000-8000-000000000002"), "a category");
    checkSucceeded(check, eranosExpenseSetNote(expense, "By the sea"), "a note");

    constexpr EranosTimeOfDay NOON = {.hour = 12, .minute = 15};
    eranosExpenseSetTime(expense, NOON);

    constexpr EranosCalendarDate NEXT = {.year = 2026, .month = 9, .day = 24};
    eranosExpenseSetDate(expense, NEXT);

    EranosMoney *const forty = euros(4'000);
    EranosCost *const cost = eranosCostCreateLocal(forty);

    eranosExpenseSetCost(expense, cost);
    EranosSplit *const bob = equally("bob", nullptr);
    eranosExpenseSetPayers(expense, bob);

    EranosExpenseSplit *const split = eranosExpenseSplitCreateWhole(bob);
    eranosExpenseSetSplit(expense, split);

    EranosTipValue *const tenPercent = eranosTipValueCreatePercentage(1'000);
    EranosTipRule *const tip = eranosTipRuleCreate(tenPercent);

    eranosTipRuleSetDistribution(tip, ERANOS_TIP_DISTRIBUTION_EQUAL);
    eranosExpenseSetTip(expense, tip);
    eranosExpenseId(expense, text);
    checkThat(check, isText(text, "0199a000-0000-7000-8000-000000000001"), "the identifier as set");

    eranosExpenseName(expense, text);
    checkThat(check, isText(text, "Lunch"), "the name");

    eranosExpenseCategory(expense, text);
    checkThat(check, isText(text, "0199a000-0000-7000-8000-000000000002"), "the category");
    checkThat(check, eranosExpenseNote(expense, text) && isText(text, "By the sea"), "the note");
    checkThat(check, eranosExpenseTime(expense, &time) && 12 == time.hour && 15 == time.minute, "the time");

    EranosCalendarDate const date = eranosExpenseDate(expense);
    checkThat(check, 2026 == date.year && 9 == date.month && 24 == date.day, "the date");

    EranosCost *const readCost = eranosExpenseCost(expense);
    EranosSplit *const readPayers = eranosExpensePayers(expense);
    EranosExpenseSplit *const readSplit = eranosExpenseSplit(expense);
    EranosTipRule *const readTip = eranosExpenseTip(expense);

    checkThat(check,
              isAmount(eranosCostAmount(readCost), 4'000, "EUR") && listsMembers(eranosSplitEqualMembers(readPayers), "bob", nullptr) &&
                  ERANOS_EXPENSE_SPLIT_KIND_WHOLE == eranosExpenseSplitKind(readSplit) &&
                  ERANOS_TIP_DISTRIBUTION_EQUAL == eranosTipRuleDistribution(readTip),
              "the cost, payers, split, and tip");

    EranosMoney *amount = nullptr;
    checkSucceeded(check, eranosExpenseTipAmount(expense, &amount), "the tip's amount");
    checkThat(check, isAmount(amount, 400, "EUR"), "10 % of 40.00 EUR");
    checkSucceeded(check, eranosExpenseTotal(expense, &amount), "the total");
    checkThat(check, isAmount(amount, 4'400, "EUR"), "the amount with its tip");

    EranosExpense *const unreadable = expenseOf("Taxi", "a\tb", "ana", nullptr);
    EranosTextList *participants = nullptr;
    checkThat(check, isFailure(eranosExpenseMembers(unreadable, &participants), ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_CONTROL_CHARACTER),
              "an expense's members are identifiers");
    eranosExpenseDestroy(unreadable);

    EranosMoney *const lei = amountOf(100, "RON");
    EranosTipValue *const fixedLei = eranosTipValueCreateFixed(lei);
    EranosTipRule *const foreignTip = eranosTipRuleCreate(fixedLei);

    eranosTipRuleSetDistribution(foreignTip, ERANOS_TIP_DISTRIBUTION_EQUAL);
    eranosExpenseSetTip(expense, foreignTip);
    checkThat(check,
              isFailure(eranosExpenseTipAmount(expense, &amount), ERANOS_ERROR_KIND_EXPENSE, ERANOS_FAILURE_EXPENSE_CURRENCY_MISMATCH) &&
                  nullptr == amount,
              "a fixed tip in another currency than the expense's");
    checkThat(check, isFailure(eranosExpenseTotal(expense, &amount), ERANOS_ERROR_KIND_EXPENSE, ERANOS_FAILURE_EXPENSE_CURRENCY_MISMATCH),
              "its total");
    checkThat(check,
              isKind(eranosExpenseSetId(expense, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosExpenseSetName(expense, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosExpenseSetCategory(expense, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosExpenseSetNote(expense, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT),
              "every text field is text");

    eranosExpenseClearNote(expense);
    eranosExpenseClearTime(expense);
    checkThat(check, !eranosExpenseNote(expense, text) && !eranosExpenseTime(expense, &time), "every optional field clears");

    EranosTipRule *const none = eranosTipRuleNone();
    eranosExpenseSetTip(expense, none);
    eranosIdentifierUncategorised(text);
    checkSucceeded(check, eranosExpenseSetCategory(expense, eranosTextData(text)), "the built-in category is set back");
    checkThat(check, isUncategorised(expense) && isNoTip(eranosExpenseTip(expense)), "and so is the no-tip rule, as any other value");

    EranosExpense *receipt = nullptr;
    checkSucceeded(check, eranosExpenseCreateWithId("receipt-17", "Receipt", cost, bob, split, NEXT, &receipt),
                   "an expense under the app's identifier");

    eranosExpenseId(receipt, text);
    checkThat(check, isText(text, "receipt-17"), "keeps it");

    EranosExpense *noExpense = nullptr;
    constexpr EranosCalendarDate NEVER = {.year = 2026, .month = 2, .day = 30};

    checkThat(check, isKind(eranosExpenseCreate("\xff", cost, bob, split, NEVER, &noExpense), ERANOS_ERROR_KIND_INVALID_TEXT), "a name is text");
    checkThat(check,
              isKind(eranosExpenseCreateWithId("\xff", "Receipt", cost, bob, split, NEXT, &noExpense), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  nullptr == noExpense,
              "an identifier is text");

    eranosTipRuleDestroy(foreignTip);
    eranosTipValueDestroy(fixedLei);
    eranosMoneyDestroy(lei);
    eranosTipRuleDestroy(none);
    eranosTipRuleDestroy(readTip);
    eranosExpenseSplitDestroy(readSplit);
    eranosSplitDestroy(readPayers);
    eranosCostDestroy(readCost);
    eranosTipRuleDestroy(tip);
    eranosTipValueDestroy(tenPercent);
    eranosExpenseSplitDestroy(split);
    eranosSplitDestroy(bob);
    eranosCostDestroy(cost);
    eranosMoneyDestroy(forty);
    eranosExpenseDestroy(receipt);
    eranosExpenseDestroy(expense);
    eranosTextDestroy(text);
}

/// A transfer whose fields did not read back as set would move money between the wrong members.
void aTransferReadsBackEveryFieldItWasGiven(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosTransfer *const transfer = transferOf("bob", "ana", 1'000);
    EranosTimeOfDay time = {.hour = 0, .minute = 0};

    eranosTransferId(transfer, text);
    checkThat(check, eranosTextLength(text) == strlen("0199a000-0000-7000-8000-000000000001"), "a new transfer has a generated identifier");
    checkThat(check, !eranosTransferNote(transfer, text) && !eranosTransferTime(transfer, &time), "and no note or time");
    checkSucceeded(check, eranosTransferSetId(transfer, "0199a000-0000-7000-8000-000000000003"), "an identifier is set");
    checkSucceeded(check, eranosTransferSetSender(transfer, "ana"), "who paid");
    checkSucceeded(check, eranosTransferSetReceiver(transfer, "bob"), "who was paid");
    checkSucceeded(check, eranosTransferSetNote(transfer, "Cash"), "a note");

    constexpr EranosTimeOfDay MORNING = {.hour = 9, .minute = 5};
    eranosTransferSetTime(transfer, MORNING);

    constexpr EranosCalendarDate NEXT = {.year = 2026, .month = 9, .day = 24};
    eranosTransferSetDate(transfer, NEXT);

    EranosMoney *const five = euros(500);
    EranosCost *const cost = eranosCostCreateLocal(five);

    eranosTransferSetCost(transfer, cost);
    eranosTransferId(transfer, text);
    checkThat(check, isText(text, "0199a000-0000-7000-8000-000000000003"), "the identifier");

    eranosTransferSender(transfer, text);
    checkThat(check, isText(text, "ana"), "who paid");

    eranosTransferReceiver(transfer, text);
    checkThat(check, isText(text, "bob"), "who was paid");
    checkThat(check, eranosTransferNote(transfer, text) && isText(text, "Cash") && eranosTransferTime(transfer, &time) && 9 == time.hour,
              "the note and time");

    EranosCalendarDate const date = eranosTransferDate(transfer);
    EranosCost *const readCost = eranosTransferCost(transfer);

    checkThat(check, 24 == date.day && isAmount(eranosCostAmount(readCost), 500, "EUR"), "the date and the cost");
    checkThat(check,
              isKind(eranosTransferSetId(transfer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosTransferSetSender(transfer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosTransferSetReceiver(transfer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosTransferSetNote(transfer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT),
              "every text field is text");

    eranosTransferClearNote(transfer);
    eranosTransferClearTime(transfer);
    checkThat(check, !eranosTransferNote(transfer, text) && !eranosTransferTime(transfer, &time), "and clears");

    EranosTransfer *cash = nullptr;
    checkSucceeded(check, eranosTransferCreateWithId("payment-3", "ana", "bob", cost, DAY, &cash), "a transfer under the app's identifier");

    eranosTransferId(cash, text);
    checkThat(check, isText(text, "payment-3"), "keeps it");

    EranosTransfer *none = nullptr;
    checkThat(check, isKind(eranosTransferCreate("\xff", "ana", cost, DAY, &none), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == none,
              "who paid is text");
    checkThat(check, isKind(eranosTransferCreate("ana", "\xff", cost, DAY, &none), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == none,
              "and so is who received it");
    checkThat(check, isKind(eranosTransferCreateWithId("\xff", "ana", "bob", cost, DAY, &none), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == none,
              "an identifier is text");

    eranosTransferDestroy(cash);
    eranosCostDestroy(readCost);
    eranosCostDestroy(cost);
    eranosMoneyDestroy(five);
    eranosTransferDestroy(transfer);
    eranosTextDestroy(text);
}

/// A member or an account whose fields did not read back as set would send a member's money to another's account.
void aMemberAndTheirAccountsReadBackAsTheyWereGiven(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosPaymentAccountDetails *bank = nullptr;
    checkSucceeded(check, eranosPaymentAccountDetailsCreateIban("ro49 aaaa 1b31 0075 9384 0000", &bank), "an account's IBAN");

    EranosPaymentAccountDetails *app = nullptr;
    checkSucceeded(check, eranosPaymentAccountDetailsCreateUsername("ana.pays", &app), "an account's username");
    checkThat(check,
              ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_IBAN == eranosPaymentAccountDetailsKind(bank) && eranosPaymentAccountDetailsIban(bank, text) &&
                  isText(text, "RO49AAAA1B31007593840000") && !eranosPaymentAccountDetailsUsername(bank, text),
              "an IBAN account holds its IBAN, parsed into its electronic form");
    checkThat(check, eranosPaymentAccountDetailsCountryCode(bank, text) && isText(text, "RO"), "and the country code the library derives from it");
    checkThat(check,
              ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_USERNAME == eranosPaymentAccountDetailsKind(app) &&
                  eranosPaymentAccountDetailsUsername(app, text) && isText(text, "ana.pays") && !eranosPaymentAccountDetailsIban(app, text) &&
                  !eranosPaymentAccountDetailsCountryCode(app, text),
              "a username account holds its username, and no IBAN or country code");

    EranosPaymentAccountDetails *none = nullptr;
    EranosError *const checksum = eranosPaymentAccountDetailsCreateIban("RO49AAAA1B31007593840001", &none);

    EranosIbanReason reason = ERANOS_IBAN_REASON_INVALID_FORMAT;
    checkThat(check,
              holdsFailure(checksum, ERANOS_ERROR_KIND_PAYMENT_ACCOUNT, ERANOS_FAILURE_PAYMENT_ACCOUNT_INVALID_IBAN) &&
                  eranosErrorReason(checksum, &reason) && ERANOS_IBAN_REASON_INVALID_CHECKSUM == reason && nullptr == none,
              "an account's IBAN is parsed, and one whose check digits do not match gives no currency");
    eranosErrorDestroy(checksum);
    checkThat(check,
              isKind(eranosPaymentAccountDetailsCreateIban("\xff", &none), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosPaymentAccountDetailsCreateUsername("\xff", &none), ERANOS_ERROR_KIND_INVALID_TEXT),
              "account details are text");

    EranosPaymentAccount *account = nullptr;
    checkSucceeded(check, eranosPaymentAccountCreate("Bank", bank, &account), "an account");

    eranosPaymentAccountSetDetails(account, app);
    checkSucceeded(check, eranosPaymentAccountSetName(account, "App"), "a name is set");

    EranosPaymentAccountDetails *const details = eranosPaymentAccountDetails(account);
    eranosPaymentAccountName(account, text);
    checkThat(check, isText(text, "App") && ERANOS_PAYMENT_ACCOUNT_DETAILS_KIND_USERNAME == eranosPaymentAccountDetailsKind(details),
              "the account as set");
    checkThat(check, isKind(eranosPaymentAccountSetName(account, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a name is text");

    EranosPaymentAccount *noAccount = nullptr;
    checkThat(check, isKind(eranosPaymentAccountCreate("\xff", bank, &noAccount), ERANOS_ERROR_KIND_INVALID_TEXT), "an account's name is text");

    EranosPaymentAccountList *const accounts = eranosPaymentAccountListCreate();
    checkThat(check, eranosPaymentAccountListIsEmpty(accounts), "an empty list of accounts");

    eranosPaymentAccountListPush(accounts, account);
    EranosMember *member = nullptr;
    checkSucceeded(check, eranosMemberCreate("Carla", &member), "a member");

    EranosPaymentAccountList *const noAccounts = eranosMemberAccounts(member);
    eranosMemberId(member, text);
    checkThat(check, eranosTextLength(text) == strlen("0199a000-0000-7000-8000-000000000001"), "a new member has a generated identifier");

    EranosPhoneNumber *const noPhone = eranosMemberPhone(member);
    checkThat(check,
              !eranosMemberEmail(member, text) && !eranosMemberLastName(member, text) && nullptr == noPhone &&
                  eranosPaymentAccountListIsEmpty(noAccounts),
              "and a first name only");
    checkSucceeded(check, eranosMemberSetId(member, "0199a000-0000-7000-8000-000000000004"), "an identifier is set");
    checkSucceeded(check, eranosMemberSetFirstName(member, "Carla Maria"), "a first name");
    checkSucceeded(check, eranosMemberSetEmail(member, "carla@example.com"), "an email");
    checkSucceeded(check, eranosMemberSetLastName(member, "Pop"), "a last name");
    checkSucceeded(check, eranosMemberSetPhone(member, "+40 712 345 678"), "a phone number");

    eranosMemberSetAccounts(member, accounts);
    EranosPaymentAccountList *const readAccounts = eranosMemberAccounts(member);
    EranosPaymentAccount *const firstAccount = eranosPaymentAccountListGet(readAccounts, 0U);

    checkThat(check,
              1U == eranosPaymentAccountListLength(readAccounts) && nullptr != firstAccount &&
                  nullptr == eranosPaymentAccountListGet(readAccounts, 1U),
              "one account");

    eranosMemberFirstName(member, text);
    checkThat(check, isText(text, "Carla Maria"), "the first name");

    eranosMemberId(member, text);
    checkThat(check, isText(text, "0199a000-0000-7000-8000-000000000004"), "the identifier");
    checkThat(check,
              eranosMemberEmail(member, text) && isText(text, "carla@example.com") && eranosMemberLastName(member, text) && isText(text, "Pop"),
              "every detail as set");

    EranosPhoneNumber *const phone = eranosMemberPhone(member);
    checkThat(check, nullptr != phone, "the phone number too");

    eranosPhoneNumberE164(phone, text);
    checkThat(check, isText(text, "+40712345678"), "parsed into its E.164 form");

    eranosPhoneNumberInternational(phone, text);
    checkThat(check, isText(text, "+40 712 345 678"), "with the international form the library derives from it");

    EranosError *const local = eranosMemberSetPhone(member, "0712");
    checkThat(check, isFailure(local, ERANOS_ERROR_KIND_CONTACT, ERANOS_FAILURE_CONTACT_INVALID_PHONE_NUMBER),
              "a phone number set is parsed, and one without a country code refused");

    EranosPhoneNumber *const kept = eranosMemberPhone(member);
    eranosPhoneNumberE164(kept, text);
    checkThat(check, isText(text, "+40712345678"), "and one refused leaves the number as it was");
    checkThat(check,
              isKind(eranosMemberSetId(member, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosMemberSetFirstName(member, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosMemberSetEmail(member, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosMemberSetLastName(member, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosMemberSetPhone(member, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT),
              "every text field is text");

    eranosMemberClearEmail(member);
    eranosMemberClearLastName(member);
    eranosMemberClearPhone(member);

    EranosPhoneNumber *const cleared = eranosMemberPhone(member);
    checkThat(check, !eranosMemberEmail(member, text) && !eranosMemberLastName(member, text) && nullptr == cleared, "and clears");

    EranosMember *carla = nullptr;
    checkSucceeded(check, eranosMemberCreateWithId("carla", "Carla", &carla), "a member under the app's identifier");

    eranosMemberId(carla, text);
    checkThat(check, isText(text, "carla"), "keeps it");

    EranosMember *noMember = nullptr;
    checkThat(check, isKind(eranosMemberCreate("\xff", &noMember), ERANOS_ERROR_KIND_INVALID_TEXT), "a first name is text");
    checkThat(check, isKind(eranosMemberCreateWithId("\xff", "Carla", &noMember), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == noMember,
              "an identifier is text");

    eranosMemberDestroy(carla);
    eranosPhoneNumberDestroy(cleared);
    eranosPhoneNumberDestroy(kept);
    eranosPhoneNumberDestroy(phone);
    eranosPhoneNumberDestroy(noPhone);
    eranosPaymentAccountDestroy(firstAccount);
    eranosPaymentAccountListDestroy(readAccounts);
    eranosPaymentAccountListDestroy(noAccounts);
    eranosMemberDestroy(member);
    eranosPaymentAccountListDestroy(accounts);
    eranosPaymentAccountDetailsDestroy(details);
    eranosPaymentAccountDestroy(account);
    eranosPaymentAccountDetailsDestroy(app);
    eranosPaymentAccountDetailsDestroy(bank);
    eranosTextDestroy(text);
}

/// A category whose fields did not read back as set would file expenses under the wrong name.
void aCategoryReadsBackAsItWasGiven(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosCategory *category = nullptr;
    checkSucceeded(check, eranosCategoryCreate("Food", &category), "a category");

    eranosCategoryId(category, text);
    checkThat(check, eranosTextLength(text) == strlen("0199a000-0000-7000-8000-000000000001"), "a new category has a generated identifier");
    checkSucceeded(check, eranosCategorySetId(category, "0199a000-0000-7000-8000-000000000005"), "an identifier is set");
    checkSucceeded(check, eranosCategorySetName(category, "Meals"), "a name");

    eranosCategoryName(category, text);
    checkThat(check, isText(text, "Meals"), "the name as set");

    eranosCategoryId(category, text);
    checkThat(check, isText(text, "0199a000-0000-7000-8000-000000000005"), "the identifier as set");
    checkThat(check,
              isKind(eranosCategorySetId(category, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosCategorySetName(category, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT),
              "its fields are text");

    EranosCategory *lodging = nullptr;
    checkSucceeded(check, eranosCategoryCreateWithId("lodging", "Lodging", &lodging), "a category under the app's identifier");

    eranosCategoryId(lodging, text);
    checkThat(check, isText(text, "lodging"), "keeps it");

    EranosCategory *none = nullptr;
    checkThat(check, isKind(eranosCategoryCreate("\xff", &none), ERANOS_ERROR_KIND_INVALID_TEXT), "a name is text");
    checkThat(check, isKind(eranosCategoryCreateWithId("\xff", "Lodging", &none), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == none,
              "an identifier is text");

    eranosCategoryDestroy(lodging);
    eranosCategoryDestroy(category);
    eranosTextDestroy(text);
}

/// A balance that formatted otherwise than the library writes it would tell a member they owe what they are owed.
void everyBalanceFormatsAsTheLibraryWritesIt(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosMoney *const twelve = euros(1'200);
    EranosBalance *const getsBack = eranosBalanceCreateGetsBack(twelve);
    EranosBalance *const owes = eranosBalanceCreateOwes(twelve);
    EranosBalance *const settled = eranosBalanceCreateSettled();

    eranosBalanceFormat(getsBack, text);
    checkThat(check,
              isText(text, "gets back 12.00 EUR") && ERANOS_BALANCE_KIND_GETS_BACK == eranosBalanceKind(getsBack) &&
                  isAmount(eranosBalanceAmount(getsBack), 1'200, "EUR"),
              "as what the member gets back");

    eranosBalanceFormat(owes, text);
    checkThat(check, isText(text, "owes 12.00 EUR") && ERANOS_BALANCE_KIND_OWES == eranosBalanceKind(owes), "as what the member owes");

    eranosBalanceFormat(settled, text);
    checkThat(check, isText(text, "settled") && ERANOS_BALANCE_KIND_SETTLED == eranosBalanceKind(settled) && nullptr == eranosBalanceAmount(settled),
              "with no amount");

    eranosBalanceDestroy(settled);
    eranosBalanceDestroy(owes);
    eranosBalanceDestroy(getsBack);
    eranosMoneyDestroy(twelve);
    eranosTextDestroy(text);
}

/// A destroy function that did not accept nullptr would crash the cleanup path of a caller that frees what it may not have made,
/// as free() lets it.
void destroyingNullDoesNothing(Check *const check) {
    eranosCategoryDestroy(nullptr);
    eranosCategoryListDestroy(nullptr);
    eranosCurrencyDestroy(nullptr);
    eranosCurrencyListDestroy(nullptr);
    eranosErrorDestroy(nullptr);
    eranosCostDestroy(nullptr);
    eranosExpenseDestroy(nullptr);
    eranosExpenseListDestroy(nullptr);
    eranosExpenseSplitDestroy(nullptr);
    eranosExpenseItemDestroy(nullptr);
    eranosExpenseItemListDestroy(nullptr);
    eranosDiscountDestroy(nullptr);
    eranosDiscountValueDestroy(nullptr);
    eranosTipRuleDestroy(nullptr);
    eranosTipValueDestroy(nullptr);
    eranosCancellationDestroy(nullptr);
    eranosCurrencyRateDestroy(nullptr);
    eranosCurrencyRateListDestroy(nullptr);
    eranosExpenseGroupDestroy(nullptr);
    eranosNewExpenseGroupDestroy(nullptr);
    eranosExpenseGroupReaderDestroy(nullptr);
    eranosExpenseGroupWriterDestroy(nullptr);
    eranosTextListDestroy(nullptr);
    eranosPaymentAccountDestroy(nullptr);
    eranosPaymentAccountDetailsDestroy(nullptr);
    eranosPaymentAccountListDestroy(nullptr);
    eranosPhoneNumberDestroy(nullptr);
    eranosIbanDestroy(nullptr);
    eranosMemberDestroy(nullptr);
    eranosMemberListDestroy(nullptr);
    eranosMoneyDestroy(nullptr);
    eranosMemberAmountDestroy(nullptr);
    eranosMemberAmountListDestroy(nullptr);
    eranosMemberPartsDestroy(nullptr);
    eranosMemberPartsListDestroy(nullptr);
    eranosMemberPercentageDestroy(nullptr);
    eranosMemberPercentageListDestroy(nullptr);
    eranosSplitDestroy(nullptr);
    eranosTextDestroy(nullptr);
    eranosBalanceDestroy(nullptr);
    eranosCategoryTotalDestroy(nullptr);
    eranosCategoryTotalListDestroy(nullptr);
    eranosExpenseSharesDestroy(nullptr);
    eranosMemberCategoryTotalsDestroy(nullptr);
    eranosMemberCategoryTotalsListDestroy(nullptr);
    eranosMemberShareDestroy(nullptr);
    eranosMemberShareListDestroy(nullptr);
    eranosMemberSummaryDestroy(nullptr);
    eranosMemberSummaryListDestroy(nullptr);
    eranosPaymentDestroy(nullptr);
    eranosPaymentListDestroy(nullptr);
    eranosSettlementPlanDestroy(nullptr);
    eranosSummaryDestroy(nullptr);
    eranosTransferDestroy(nullptr);
    eranosTransferListDestroy(nullptr);
    checkThat(check, true, "every destroy function returned");
}
