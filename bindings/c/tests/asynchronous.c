// The tests of the asynchronous calls, the read handle, the write handle, and the cancellation.

#include "eranos.h"
#include "support.h"
#include "tests.h"

#include <stddef.h>
#include <stdint.h>

/// Receives an outcome without a value.
static void receiveUnit(void *const context, EranosError *const error) {
    Waiter *const waiter = context;
    waiter->error = error;
    finish(waiter);
}

/// Receives text.
static void receiveText(void *const context, EranosError *const error, EranosText *const text) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->text = text;
    finish(waiter);
}

/// Receives a list of categories.
static void receiveCategories(void *const context, EranosError *const error, EranosCategoryList *const categories) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = categories;
    finish(waiter);
}

/// Receives a currency.
static void receiveCurrency(void *const context, EranosError *const error, EranosCurrency *const currency) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = currency;
    finish(waiter);
}

/// Receives a list of expenses.
static void receiveExpenses(void *const context, EranosError *const error, EranosExpenseList *const expenses) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = expenses;
    finish(waiter);
}

/// Receives a group.
static void receiveGroup(void *const context, EranosError *const error, EranosExpenseGroup *const group) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = group;
    finish(waiter);
}

/// Receives a read handle.
static void receiveReader(void *const context, EranosError *const error, EranosExpenseGroupReader *const reader) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = reader;
    finish(waiter);
}

/// Receives a write handle.
static void receiveWriter(void *const context, EranosError *const error, EranosExpenseGroupWriter *const writer) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = writer;
    finish(waiter);
}

/// Receives a list of members.
static void receiveMembers(void *const context, EranosError *const error, EranosMemberList *const members) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = members;
    finish(waiter);
}

/// Receives a settlement.
static void receiveSettlement(void *const context, EranosError *const error, EranosSettlementPlan *const settlement) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = settlement;
    finish(waiter);
}

/// Receives a summary.
static void receiveSummary(void *const context, EranosError *const error, EranosSummary *const summary) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = summary;
    finish(waiter);
}

/// Receives a list of transfers.
static void receiveTransfers(void *const context, EranosError *const error, EranosTransferList *const transfers) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = transfers;
    finish(waiter);
}

/// An asynchronous call that reported otherwise than its synchronous form would give an app two answers to one question, and
/// one that swallowed its failure would leave an app waiting for a change that never happened.
void everyAsynchronousCallReportsWhatItsSynchronousFormReturns(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    Waiter waiter;

    EranosTextCallback const textCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupIdAsync(flat.group, nullptr, &textCallback);
    await(&waiter);
    eranosExpenseGroupId(flat.group, text);
    checkThat(check, nullptr == waiter.error && isText(waiter.text, eranosTextData(text)), "the same identifier");
    eranosTextDestroy(waiter.text);

    EranosTextCallback const nameCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupNameAsync(flat.group, nullptr, &nameCallback);
    await(&waiter);
    checkThat(check, isText(waiter.text, "Flat"), "the name");
    eranosTextDestroy(waiter.text);

    EranosCurrencyCallback const currencyCallback = {waiting(&waiter), receiveCurrency};
    eranosExpenseGroupCurrencyAsync(flat.group, nullptr, &currencyCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && isCurrency(waiter.object, "EUR"), "the currency");

    EranosOptionalTextCallback const noteCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupNoteAsync(flat.group, nullptr, &noteCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr != waiter.text && isText(waiter.text, "Rent"), "the note");
    eranosTextDestroy(waiter.text);

    EranosOptionalTextCallback const languageCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupLanguageAsync(flat.group, nullptr, &languageCallback);
    await(&waiter);
    checkThat(check, isText(waiter.text, "pt-PT"), "the language");
    eranosTextDestroy(waiter.text);

    EranosTextCallback const saveCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupSaveAsync(flat.group, nullptr, &saveCallback);
    await(&waiter);
    eranosExpenseGroupSave(flat.group, text);
    checkThat(check, isText(waiter.text, eranosTextData(text)), "the same saved group");

    EranosText *const json = waiter.text;
    EranosExpenseGroupCallback const loadCallback = {waiting(&waiter), receiveGroup};
    eranosExpenseGroupLoadAsync(eranosTextData(json), nullptr, &loadCallback);
    await(&waiter);
    eranosTextDestroy(json);
    checkThat(check, nullptr == waiter.error && nullptr != waiter.object, "a group loaded on a thread of its own");
    eranosExpenseGroupDestroy(waiter.object);

    EranosCategoryListCallback const categoriesCallback = {waiting(&waiter), receiveCategories};
    eranosExpenseGroupCategoriesAsync(flat.group, nullptr, &categoriesCallback);
    await(&waiter);
    checkThat(check, 2U == eranosCategoryListLength(waiter.object), "the categories");
    eranosCategoryListDestroy(waiter.object);

    EranosFoundCategoryCallback const categoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupCategoryAsync(flat.group, eranosTextData(flat.food), nullptr, &categoryCallback);
    await(&waiter);
    checkThat(check, nullptr != waiter.object, "a category");

    EranosCategory *const food = waiter.object;
    checkSucceeded(check, eranosCategorySetName(food, "Meals"), "an edit");

    EranosCategoryCallback const replaceCategoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupReplaceCategoryAsync(flat.group, food, nullptr, &replaceCategoryCallback);
    await(&waiter);
    eranosCategoryName(waiter.object, text);
    checkThat(check, isText(text, "Food"), "a replaced category as it was");
    eranosCategoryDestroy(waiter.object);
    eranosCategoryDestroy(food);

    EranosCategory *drinks = nullptr;
    eranosErrorDestroy(eranosCategoryCreate("Drinks", &drinks));

    EranosTextCallback const addCategoryCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupAddCategoryAsync(flat.group, drinks, nullptr, &addCategoryCallback);
    await(&waiter);
    eranosCategoryDestroy(drinks);

    EranosText *const addedCategory = waiter.text;
    EranosCategoryCallback const removeCategoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupRemoveCategoryAsync(flat.group, eranosTextData(addedCategory), nullptr, &removeCategoryCallback);
    await(&waiter);
    eranosTextDestroy(addedCategory);
    eranosCategoryName(waiter.object, text);
    checkThat(check, isText(text, "Drinks"), "an added category, removed");
    eranosCategoryDestroy(waiter.object);

    EranosExpenseListCallback const expensesCallback = {waiting(&waiter), receiveExpenses};
    eranosExpenseGroupExpensesAsync(flat.group, nullptr, &expensesCallback);
    await(&waiter);
    checkThat(check, 1U == eranosExpenseListLength(waiter.object), "the expenses");
    eranosExpenseListDestroy(waiter.object);

    EranosFoundExpenseCallback const expenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupExpenseAsync(flat.group, eranosTextData(flat.dinner), nullptr, &expenseCallback);
    await(&waiter);

    EranosExpense *const dinner = waiter.object;
    checkThat(check, nullptr != dinner, "an expense");

    EranosFoundExpenseSharesCallback const sharesCallback = {waiting(&waiter), receiveExpenseShares};
    eranosExpenseGroupExpenseSharesAsync(flat.group, eranosTextData(flat.dinner), nullptr, &sharesCallback);
    await(&waiter);
    checkThat(check, nullptr != waiter.object, "an expense's shares");
    eranosExpenseSharesDestroy(waiter.object);
    checkSucceeded(check, eranosExpenseSetName(dinner, "Supper"), "an edit");

    EranosExpenseCallback const replaceExpenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupReplaceExpenseAsync(flat.group, dinner, nullptr, &replaceExpenseCallback);
    await(&waiter);
    eranosExpenseName(waiter.object, text);
    checkThat(check, isText(text, "Dinner"), "a replaced expense as it was");
    eranosExpenseDestroy(waiter.object);
    eranosExpenseDestroy(dinner);

    EranosExpense *const lunch = expenseOf("Lunch", eranosTextData(flat.bob), eranosTextData(flat.ana), nullptr);
    EranosTextCallback const addExpenseCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupAddExpenseAsync(flat.group, lunch, nullptr, &addExpenseCallback);
    await(&waiter);
    eranosExpenseDestroy(lunch);

    EranosText *const addedExpense = waiter.text;
    EranosExpenseCallback const removeExpenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupRemoveExpenseAsync(flat.group, eranosTextData(addedExpense), nullptr, &removeExpenseCallback);
    await(&waiter);
    eranosTextDestroy(addedExpense);
    eranosExpenseName(waiter.object, text);
    checkThat(check, isText(text, "Lunch"), "an added expense, removed");
    eranosExpenseDestroy(waiter.object);

    EranosSummaryCallback const summaryCallback = {waiting(&waiter), receiveSummary};
    eranosExpenseGroupSummaryAsync(flat.group, nullptr, &summaryCallback);
    await(&waiter);
    checkThat(check, isAmount(eranosSummaryTotalSpent(waiter.object), 3'000, "EUR"), "the summary");
    eranosSummaryDestroy(waiter.object);

    EranosSettlementPlanCallback const settlementCallback = {waiting(&waiter), receiveSettlement};
    eranosExpenseGroupSettlementAsync(flat.group, ERANOS_SETTLEMENT_STRATEGY_GREEDY, nullptr, &settlementCallback);
    await(&waiter);
    checkThat(check, ERANOS_SETTLEMENT_STRATEGY_GREEDY == eranosSettlementPlanStrategy(waiter.object), "a settlement");
    eranosSettlementPlanDestroy(waiter.object);

    EranosMemberListCallback const membersCallback = {waiting(&waiter), receiveMembers};
    eranosExpenseGroupMembersAsync(flat.group, nullptr, &membersCallback);
    await(&waiter);
    checkThat(check, 2U == eranosMemberListLength(waiter.object), "the members");
    eranosMemberListDestroy(waiter.object);

    EranosFoundMemberCallback const memberCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupMemberAsync(flat.group, eranosTextData(flat.ana), nullptr, &memberCallback);
    await(&waiter);

    EranosMember *const ana = waiter.object;
    checkThat(check, nullptr != ana, "a member");
    checkSucceeded(check, eranosMemberSetLastName(ana, "Pop"), "an edit");

    EranosMemberCallback const replaceMemberCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupReplaceMemberAsync(flat.group, ana, nullptr, &replaceMemberCallback);
    await(&waiter);
    checkThat(check, !eranosMemberLastName(waiter.object, text), "a replaced member as they were");
    eranosMemberDestroy(waiter.object);
    eranosMemberDestroy(ana);

    EranosMember *carla = nullptr;
    eranosErrorDestroy(eranosMemberCreate("Carla", &carla));

    EranosTextCallback const addMemberCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupAddMemberAsync(flat.group, carla, nullptr, &addMemberCallback);
    await(&waiter);
    eranosMemberDestroy(carla);

    EranosText *const carlaId = waiter.text;
    EranosUnitCallback const archiveCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupArchiveMemberAsync(flat.group, eranosTextData(carlaId), nullptr, &archiveCallback);
    await(&waiter);

    EranosFoundFlagCallback const archivedCallback = {waiting(&waiter), receiveFlag};
    eranosExpenseGroupIsArchivedAsync(flat.group, eranosTextData(carlaId), nullptr, &archivedCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && waiter.answered && waiter.flag, "an archived member is archived");

    EranosUnitCallback const unarchiveCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupUnarchiveMemberAsync(flat.group, eranosTextData(carlaId), nullptr, &unarchiveCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error, "and comes back");

    EranosFoundFlagCallback const activeCallback = {waiting(&waiter), receiveFlag};
    eranosExpenseGroupIsArchivedAsync(flat.group, eranosTextData(carlaId), nullptr, &activeCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && waiter.answered && !waiter.flag, "an active member is not archived");

    EranosMemberCallback const removeMemberCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupRemoveMemberAsync(flat.group, eranosTextData(carlaId), nullptr, &removeMemberCallback);
    await(&waiter);
    eranosMemberFirstName(waiter.object, text);
    checkThat(check, isText(text, "Carla"), "an added member, removed");
    eranosMemberDestroy(waiter.object);
    eranosTextDestroy(carlaId);

    EranosTransferListCallback const transfersCallback = {waiting(&waiter), receiveTransfers};
    eranosExpenseGroupTransfersAsync(flat.group, nullptr, &transfersCallback);
    await(&waiter);
    checkThat(check, 1U == eranosTransferListLength(waiter.object), "the transfers");
    eranosTransferListDestroy(waiter.object);

    EranosFoundTransferCallback const transferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupTransferAsync(flat.group, eranosTextData(flat.repayment), nullptr, &transferCallback);
    await(&waiter);

    EranosTransfer *const repayment = waiter.object;
    EranosFoundMoneyCallback const amountCallback = {waiting(&waiter), receiveMoney};
    eranosExpenseGroupTransferAmountAsync(flat.group, eranosTextData(flat.repayment), nullptr, &amountCallback);
    await(&waiter);
    checkThat(check, isAmount(waiter.object, 1'000, "EUR"), "a transfer's amount");
    checkSucceeded(check, eranosTransferSetNote(repayment, "Back"), "an edit");

    EranosTransferCallback const replaceTransferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupReplaceTransferAsync(flat.group, repayment, nullptr, &replaceTransferCallback);
    await(&waiter);
    checkThat(check, !eranosTransferNote(waiter.object, text), "a replaced transfer as it was");
    eranosTransferDestroy(waiter.object);
    eranosTransferDestroy(repayment);

    EranosTransfer *const cash = transferOf(eranosTextData(flat.ana), eranosTextData(flat.bob), 100);
    EranosTextCallback const addTransferCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupAddTransferAsync(flat.group, cash, nullptr, &addTransferCallback);
    await(&waiter);
    eranosTransferDestroy(cash);

    EranosText *const addedTransfer = waiter.text;
    EranosTransferCallback const removeTransferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupRemoveTransferAsync(flat.group, eranosTextData(addedTransfer), nullptr, &removeTransferCallback);
    await(&waiter);
    eranosTextDestroy(addedTransfer);
    checkThat(check, nullptr != waiter.object, "an added transfer, removed");
    eranosTransferDestroy(waiter.object);

    EranosUnitCallback const setNameCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupSetNameAsync(flat.group, "Home", nullptr, &setNameCallback);
    await(&waiter);

    EranosUnitCallback const setNoteCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupSetNoteAsync(flat.group, "Bills", nullptr, &setNoteCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && eranosExpenseGroupNote(flat.group, text) && isText(text, "Bills"), "a note is set");

    EranosUnitCallback const clearNoteCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupClearNoteAsync(flat.group, nullptr, &clearNoteCallback);
    await(&waiter);

    EranosOptionalTextCallback const clearedCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupNoteAsync(flat.group, nullptr, &clearedCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.text, "a cleared note is none");

    EranosUnitCallback const setLanguageCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupSetLanguageAsync(flat.group, "ro-RO", nullptr, &setLanguageCallback);
    await(&waiter);

    EranosUnitCallback const clearLanguageCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupClearLanguageAsync(flat.group, nullptr, &clearLanguageCallback);
    await(&waiter);
    eranosExpenseGroupName(flat.group, text);
    checkThat(check, isText(text, "Home"), "as set");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    EranosCurrencyRate *rate = nullptr;
    eranosErrorDestroy(eranosCurrencyRateCreate("EUR", "5", &rate));
    eranosCurrencyRateListPush(rates, rate);

    EranosUnitCallback const changeCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupChangeCurrencyAsync(flat.group, "RON", rates, nullptr, &changeCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && isCurrency(eranosExpenseGroupCurrency(flat.group), "RON"), "changed");
    eranosCurrencyRateDestroy(rate);
    eranosCurrencyRateListDestroy(rates);

    EranosMemberCallback const failingCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupRemoveMemberAsync(flat.group, "0199a000-0000-7000-8000-00000000ffff", nullptr, &failingCallback);
    await(&waiter);
    checkThat(check,
              isFailure(waiter.error, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_MEMBER) && nullptr == waiter.object,
              "a call that fails reports its error and no value");

    EranosCategoryCallback const failingCategoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupRemoveCategoryAsync(flat.group, "0199a000-0000-7000-8000-00000000ffff", nullptr, &failingCategoryCallback);
    await(&waiter);
    checkThat(check,
              isFailure(waiter.error, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_CATEGORY) && nullptr == waiter.object,
              "a category's removal that fails reports no category");

    EranosExpenseCallback const failingExpenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupRemoveExpenseAsync(flat.group, "0199a000-0000-7000-8000-00000000ffff", nullptr, &failingExpenseCallback);
    await(&waiter);
    checkThat(check,
              isFailure(waiter.error, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_EXPENSE) && nullptr == waiter.object,
              "an expense's removal that fails reports no expense");

    EranosTransferCallback const failingTransferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupRemoveTransferAsync(flat.group, "0199a000-0000-7000-8000-00000000ffff", nullptr, &failingTransferCallback);
    await(&waiter);
    checkThat(check,
              isFailure(waiter.error, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_TRANSFER) && nullptr == waiter.object,
              "a transfer's removal that fails reports no transfer");

    EranosUnitCallback const failingUnitCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupSetNameAsync(flat.group, " ", nullptr, &failingUnitCallback);
    await(&waiter);
    checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_EMPTY_NAME),
              "a change that fails reports its error");

    EranosMember *dan = nullptr;
    eranosErrorDestroy(eranosMemberCreateWithId(" x", "Dan", &dan));

    EranosTextCallback const failingTextCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupAddMemberAsync(flat.group, dan, nullptr, &failingTextCallback);
    await(&waiter);
    checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE) && nullptr == waiter.text,
              "a call that returns text reports no text");
    eranosMemberDestroy(dan);

    EranosFoundFlagCallback const failingFlagCallback = {waiting(&waiter), receiveFlag};
    eranosExpenseGroupIsArchivedAsync(flat.group, " x", nullptr, &failingFlagCallback);
    await(&waiter);
    checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE) && !waiter.answered,
              "a call that answers reports no answer");

    EranosExpenseGroupCallback const brokenCallback = {waiting(&waiter), receiveGroup};
    eranosExpenseGroupLoadAsync("{", nullptr, &brokenCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_JSON) && nullptr == waiter.object, "a load that fails");

    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// An asynchronous change that takes one text and reports no value, and the claim about it.
typedef struct TextChange {
    /// The change.
    void (*call)(EranosExpenseGroup *group, char const *text, EranosCancellation const *cancellation, EranosUnitCallback const *callback);
    /// The claim.
    char const *claim;
} TextChange;

/// An asynchronous call that dropped bytes that are not UTF-8 would leave an app waiting for a callback that never comes, and one that passed
/// them on would give the group text it cannot hold; each call that takes text reports its refusal to the callback, with no object and no
/// answer, and leaves the group as it was.
void everyAsynchronousCallRefusesTextThatIsNotUtf8(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const before = eranosTextCreate();
    EranosText *const after = eranosTextCreate();
    Waiter waiter;
    eranosExpenseGroupSave(flat.group, before);

    EranosExpenseGroupCallback const loadCallback = {waiting(&waiter), receiveGroup};
    eranosExpenseGroupLoadAsync("\xff", nullptr, &loadCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a saved group");

    EranosFoundCategoryCallback const categoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupCategoryAsync(flat.group, "\xff", nullptr, &categoryCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a category");

    EranosCategoryCallback const removeCategoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupRemoveCategoryAsync(flat.group, "\xff", nullptr, &removeCategoryCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a category's removal");

    EranosFoundExpenseCallback const expenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupExpenseAsync(flat.group, "\xff", nullptr, &expenseCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "an expense");

    EranosFoundExpenseSharesCallback const sharesCallback = {waiting(&waiter), receiveExpenseShares};
    eranosExpenseGroupExpenseSharesAsync(flat.group, "\xff", nullptr, &sharesCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "an expense's shares");

    EranosExpenseCallback const removeExpenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupRemoveExpenseAsync(flat.group, "\xff", nullptr, &removeExpenseCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "an expense's removal");

    EranosFoundMemberCallback const memberCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupMemberAsync(flat.group, "\xff", nullptr, &memberCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a member");

    EranosFoundFlagCallback const archivedCallback = {waiting(&waiter), receiveFlag};
    eranosExpenseGroupIsArchivedAsync(flat.group, "\xff", nullptr, &archivedCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && !waiter.answered, "whether a member is archived");

    EranosMemberCallback const removeMemberCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupRemoveMemberAsync(flat.group, "\xff", nullptr, &removeMemberCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a member's removal");

    EranosFoundTransferCallback const transferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupTransferAsync(flat.group, "\xff", nullptr, &transferCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a transfer");

    EranosFoundMoneyCallback const amountCallback = {waiting(&waiter), receiveMoney};
    eranosExpenseGroupTransferAmountAsync(flat.group, "\xff", nullptr, &amountCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a transfer's amount");

    EranosTransferCallback const removeTransferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupRemoveTransferAsync(flat.group, "\xff", nullptr, &removeTransferCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == waiter.object, "a transfer's removal");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    EranosUnitCallback const currencyCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupChangeCurrencyAsync(flat.group, "\xff", rates, nullptr, &currencyCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT), "a change of currency");
    eranosCurrencyRateListDestroy(rates);

    TextChange const changes[] = {
        {.call = eranosExpenseGroupSetNameAsync, .claim = "a name"},
        {.call = eranosExpenseGroupSetNoteAsync, .claim = "a note"},
        {.call = eranosExpenseGroupSetLanguageAsync, .claim = "a language"},
        {.call = eranosExpenseGroupArchiveMemberAsync, .claim = "a member's archiving"},
        {.call = eranosExpenseGroupUnarchiveMemberAsync, .claim = "a member's unarchiving"},
    };

    for (size_t index = 0U; sizeof changes / sizeof changes[0] > index; ++index) {
        EranosUnitCallback const changeCallback = {waiting(&waiter), receiveUnit};
        changes[index].call(flat.group, "\xff", nullptr, &changeCallback);
        await(&waiter);
        checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_INVALID_TEXT), changes[index].claim);
    }

    eranosExpenseGroupSave(flat.group, after);
    checkThat(check, isText(after, eranosTextData(before)), "the group is as it was");

    eranosTextDestroy(after);
    eranosTextDestroy(before);
    flatDestroy(flat);
}

/// A read handle that let a change in, or read after its release, would show a report two states of one group.
void aReaderReadsTheGroupUntilItIsReleased(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    Waiter waiter;

    EranosExpenseGroupReaderCallback const readerCallback = {waiting(&waiter), receiveReader};
    eranosExpenseGroupReadAsync(flat.group, nullptr, &readerCallback);
    await(&waiter);

    EranosExpenseGroupReader *const reader = waiter.object;
    checkThat(check, nullptr == waiter.error && nullptr != reader, "a read handle from an asynchronous call");
    checkSucceeded(check, eranosExpenseGroupReaderName(reader, text), "the name");
    checkThat(check, isText(text, "Flat"), "the group's");
    checkSucceeded(check, eranosExpenseGroupReaderId(reader, text), "the identifier");

    EranosCurrency *currency = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderCurrency(reader, &currency), "the currency");
    checkThat(check, isCurrency(currency, "EUR"), "the euro");
    checkSucceeded(check, eranosExpenseGroupReaderNote(reader, text), "the note");
    checkThat(check, isText(text, "Rent"), "as given");
    checkSucceeded(check, eranosExpenseGroupReaderLanguage(reader, text), "the language");
    checkThat(check, isText(text, "pt-PT"), "as given");
    checkSucceeded(check, eranosExpenseGroupReaderSave(reader, text), "the saved group");

    EranosCategoryList *categories = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderCategories(reader, &categories), "the categories");

    EranosCategory *category = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderCategory(reader, eranosTextData(flat.food), &category), "a category");

    EranosExpenseList *expenses = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderExpenses(reader, &expenses), "the expenses");

    EranosExpense *expense = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderExpense(reader, eranosTextData(flat.dinner), &expense), "an expense");

    EranosExpenseShares *shares = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderExpenseShares(reader, eranosTextData(flat.dinner), &shares), "its shares");

    EranosSummary *summary = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderSummary(reader, &summary), "the summary");

    EranosMemberList *members = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderMembers(reader, &members), "the members");

    EranosMember *member = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderMember(reader, eranosTextData(flat.ana), &member), "a member");

    bool found = false;
    bool archived = true;
    checkSucceeded(check, eranosExpenseGroupReaderIsArchived(reader, eranosTextData(flat.ana), &found, &archived), "whether a member is archived");

    EranosSettlementPlan *settlement = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderSettlement(reader, ERANOS_SETTLEMENT_STRATEGY_DIRECT, &settlement), "a settlement");

    EranosTransferList *transfers = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderTransfers(reader, &transfers), "the transfers");

    EranosTransfer *transfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderTransfer(reader, eranosTextData(flat.repayment), &transfer), "a transfer");

    EranosMoney *amount = nullptr;
    checkSucceeded(check, eranosExpenseGroupReaderTransferAmount(reader, eranosTextData(flat.repayment), &amount), "its amount");
    checkThat(check,
              2U == eranosCategoryListLength(categories) && nullptr != category && 1U == eranosExpenseListLength(expenses) && nullptr != expense &&
                  nullptr != shares && nullptr != summary && 2U == eranosMemberListLength(members) && nullptr != member && found && !archived &&
                  nullptr != settlement && 1U == eranosTransferListLength(transfers) && nullptr != transfer && isAmount(amount, 1'000, "EUR"),
              "every read sees the group");

    eranosExpenseGroupReaderRelease(reader);
    EranosError *const released = eranosExpenseGroupReaderName(reader, text);
    checkThat(check, isKind(released, ERANOS_ERROR_KIND_RELEASED), "a read after the release");

    EranosExpenseGroupReader *const synchronous = eranosExpenseGroupRead(flat.group);
    checkThat(check, nullptr != synchronous, "a read handle from a synchronous call");

    eranosExpenseGroupReaderDestroy(synchronous);
    eranosTransferDestroy(transfer);
    eranosTransferListDestroy(transfers);
    eranosSettlementPlanDestroy(settlement);
    eranosMemberDestroy(member);
    eranosMemberListDestroy(members);
    eranosSummaryDestroy(summary);
    eranosExpenseSharesDestroy(shares);
    eranosExpenseDestroy(expense);
    eranosExpenseListDestroy(expenses);
    eranosCategoryDestroy(category);
    eranosCategoryListDestroy(categories);
    eranosExpenseGroupReaderDestroy(reader);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// A read handle whose reads went on after its release would read a group whose later changes it no longer waits for; every
/// read fails once the handle is released, and gives no object, no text, and no answer.
void everyReadOfAReleasedReaderFails(Check *const check) {
    Flat const flat = flatOf();
    EranosExpenseGroupReader *const reader = eranosExpenseGroupRead(flat.group);

    eranosExpenseGroupReaderRelease(reader);
    char const *const food = eranosTextData(flat.food);
    char const *const dinner = eranosTextData(flat.dinner);
    char const *const repayment = eranosTextData(flat.repayment);
    EranosText *const text = eranosTextCreate();

    checkThat(check,
              isKind(eranosExpenseGroupReaderId(reader, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupReaderNote(reader, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupReaderLanguage(reader, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupReaderSave(reader, text), ERANOS_ERROR_KIND_RELEASED) && 0U == eranosTextLength(text),
              "every read of text, which writes none");
    eranosTextDestroy(text);

    EranosCategoryList *categories = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderCategories(reader, &categories), ERANOS_ERROR_KIND_RELEASED) && nullptr == categories,
              "the categories");

    EranosCategory *category = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderCategory(reader, food, &category), ERANOS_ERROR_KIND_RELEASED) && nullptr == category,
              "a category");

    EranosCurrency *currency = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderCurrency(reader, &currency), ERANOS_ERROR_KIND_RELEASED) && nullptr == currency, "the currency");

    EranosExpenseList *expenses = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderExpenses(reader, &expenses), ERANOS_ERROR_KIND_RELEASED) && nullptr == expenses, "the expenses");

    EranosExpense *expense = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderExpense(reader, dinner, &expense), ERANOS_ERROR_KIND_RELEASED) && nullptr == expense,
              "an expense");

    EranosExpenseShares *shares = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderExpenseShares(reader, dinner, &shares), ERANOS_ERROR_KIND_RELEASED) && nullptr == shares,
              "an expense's shares");

    EranosSummary *summary = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderSummary(reader, &summary), ERANOS_ERROR_KIND_RELEASED) && nullptr == summary, "the summary");

    EranosMemberList *members = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderMembers(reader, &members), ERANOS_ERROR_KIND_RELEASED) && nullptr == members, "the members");

    EranosMember *member = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupReaderMember(reader, eranosTextData(flat.ana), &member), ERANOS_ERROR_KIND_RELEASED) && nullptr == member,
              "a member");

    bool found = true;
    bool archived = true;
    checkThat(check,
              isKind(eranosExpenseGroupReaderIsArchived(reader, eranosTextData(flat.ana), &found, &archived), ERANOS_ERROR_KIND_RELEASED) && !found &&
                  archived,
              "whether a member is archived, which gives no answer");

    EranosSettlementPlan *settlement = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupReaderSettlement(reader, ERANOS_SETTLEMENT_STRATEGY_DIRECT, &settlement), ERANOS_ERROR_KIND_RELEASED) &&
                  nullptr == settlement,
              "a settlement");

    EranosTransferList *transfers = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderTransfers(reader, &transfers), ERANOS_ERROR_KIND_RELEASED) && nullptr == transfers,
              "the transfers");

    EranosTransfer *transfer = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderTransfer(reader, repayment, &transfer), ERANOS_ERROR_KIND_RELEASED) && nullptr == transfer,
              "a transfer");

    EranosMoney *amount = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderTransferAmount(reader, repayment, &amount), ERANOS_ERROR_KIND_RELEASED) && nullptr == amount,
              "a transfer's amount");

    eranosExpenseGroupReaderDestroy(reader);
    flatDestroy(flat);
}

/// Bytes that are not UTF-8, passed on by a read handle, would look up text no entry can have, and an app would take the entry for deleted;
/// each lookup refuses them, and gives no object and no answer.
void everyLookupOfAReaderRefusesTextThatIsNotUtf8(Check *const check) {
    Flat const flat = flatOf();
    EranosExpenseGroupReader *const reader = eranosExpenseGroupRead(flat.group);

    EranosCategory *category = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderCategory(reader, "\xff", &category), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == category,
              "a category");

    EranosExpense *expense = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderExpense(reader, "\xff", &expense), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == expense,
              "an expense");

    EranosExpenseShares *shares = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderExpenseShares(reader, "\xff", &shares), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == shares,
              "an expense's shares");

    EranosMember *member = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderMember(reader, "\xff", &member), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == member,
              "a member");

    bool found = true;
    bool archived = true;
    checkThat(check,
              isKind(eranosExpenseGroupReaderIsArchived(reader, "\xff", &found, &archived), ERANOS_ERROR_KIND_INVALID_TEXT) && !found && archived,
              "whether a member is archived, which gives no answer");

    EranosTransfer *transfer = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderTransfer(reader, "\xff", &transfer), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == transfer,
              "a transfer");

    EranosMoney *amount = nullptr;
    checkThat(check, isKind(eranosExpenseGroupReaderTransferAmount(reader, "\xff", &amount), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == amount,
              "a transfer's amount");

    eranosExpenseGroupReaderDestroy(reader);
    flatDestroy(flat);
}

/// A write handle that let another call in, or ran after its release, would show a report and a change two states of one group;
/// one that answered another way than the group would show an app entries the group does not hold.
void aWriterReadsAndChangesTheGroupUntilItIsReleased(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    EranosText *const id = eranosTextCreate();
    Waiter waiter;

    EranosExpenseGroupWriterCallback const writerCallback = {waiting(&waiter), receiveWriter};
    eranosExpenseGroupWriteAsync(flat.group, nullptr, &writerCallback);
    await(&waiter);

    EranosExpenseGroupWriter *const writer = waiter.object;
    checkThat(check, nullptr == waiter.error && nullptr != writer, "a write handle from an asynchronous call");
    checkSucceeded(check, eranosExpenseGroupWriterName(writer, text), "the name");
    checkThat(check, isText(text, "Flat"), "the group's");
    checkSucceeded(check, eranosExpenseGroupWriterId(writer, text), "the identifier");

    EranosCurrency *currency = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterCurrency(writer, &currency), "the currency");
    checkThat(check, isCurrency(currency, "EUR"), "the euro");
    checkSucceeded(check, eranosExpenseGroupWriterNote(writer, text), "the note");
    checkThat(check, isText(text, "Rent"), "as given");
    checkSucceeded(check, eranosExpenseGroupWriterLanguage(writer, text), "the language");
    checkThat(check, isText(text, "pt-PT"), "as given");
    checkSucceeded(check, eranosExpenseGroupWriterSave(writer, text), "the saved group");

    EranosCategoryList *categories = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterCategories(writer, &categories), "the categories");

    EranosCategory *category = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterCategory(writer, eranosTextData(flat.food), &category), "a category");

    EranosExpenseList *expenses = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterExpenses(writer, &expenses), "the expenses");

    EranosExpense *expense = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterExpense(writer, eranosTextData(flat.dinner), &expense), "an expense");

    EranosExpenseShares *shares = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterExpenseShares(writer, eranosTextData(flat.dinner), &shares), "its shares");

    EranosSummary *summary = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterSummary(writer, &summary), "the summary");

    EranosMemberList *members = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterMembers(writer, &members), "the members");

    EranosMember *member = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterMember(writer, eranosTextData(flat.ana), &member), "a member");

    bool found = false;
    bool archived = true;
    checkSucceeded(check, eranosExpenseGroupWriterIsArchived(writer, eranosTextData(flat.ana), &found, &archived), "whether a member is archived");

    EranosSettlementPlan *settlement = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterSettlement(writer, ERANOS_SETTLEMENT_STRATEGY_DIRECT, &settlement), "a settlement");

    EranosTransferList *transfers = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterTransfers(writer, &transfers), "the transfers");

    EranosTransfer *transfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterTransfer(writer, eranosTextData(flat.repayment), &transfer), "a transfer");

    EranosMoney *amount = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterTransferAmount(writer, eranosTextData(flat.repayment), &amount), "its amount");
    checkThat(check,
              2U == eranosCategoryListLength(categories) && nullptr != category && 1U == eranosExpenseListLength(expenses) && nullptr != expense &&
                  nullptr != shares && nullptr != summary && 2U == eranosMemberListLength(members) && nullptr != member && found && !archived &&
                  nullptr != settlement && 1U == eranosTransferListLength(transfers) && nullptr != transfer && isAmount(amount, 1'000, "EUR"),
              "every read sees the group");
    checkSucceeded(check, eranosExpenseGroupWriterSetName(writer, "Home"), "a rename");
    checkSucceeded(check, eranosExpenseGroupWriterSetNote(writer, "Lease"), "a new note");
    checkSucceeded(check, eranosExpenseGroupWriterClearNote(writer), "and its clearing");
    checkSucceeded(check, eranosExpenseGroupWriterSetLanguage(writer, "ro"), "a new language");
    checkSucceeded(check, eranosExpenseGroupWriterClearLanguage(writer), "and its clearing");
    checkSucceeded(check, eranosExpenseGroupWriterName(writer, text), "the name after the rename");
    checkThat(check, isText(text, "Home"), "is the new one");
    checkSucceeded(check, eranosExpenseGroupWriterNote(writer, text), "the note after the clearing");
    checkThat(check, 0U == eranosTextLength(text), "is none");
    checkSucceeded(check, eranosExpenseGroupWriterLanguage(writer, text), "the language after the clearing");
    checkThat(check, 0U == eranosTextLength(text), "is none");

    EranosCategory *previousCategory = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterReplaceCategory(writer, category, &previousCategory), "a category's replacement");

    EranosExpense *previousExpense = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterReplaceExpense(writer, expense, &previousExpense), "an expense's replacement");

    EranosExpense *removedExpense = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterRemoveExpense(writer, eranosTextData(flat.dinner), &removedExpense), "its removal");
    checkSucceeded(check, eranosExpenseGroupWriterAddExpense(writer, expense, id), "and its return");
    checkThat(check, isText(id, eranosTextData(flat.dinner)), "under its identifier");

    EranosTransfer *previousTransfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterReplaceTransfer(writer, transfer, &previousTransfer), "a transfer's replacement");

    EranosTransfer *removedTransfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterRemoveTransfer(writer, eranosTextData(flat.repayment), &removedTransfer), "its removal");
    checkSucceeded(check, eranosExpenseGroupWriterAddTransfer(writer, transfer, id), "and its return");
    checkThat(check, isText(id, eranosTextData(flat.repayment)), "under its identifier");

    EranosMember *carol = nullptr;
    checkSucceeded(check, eranosMemberCreate("Carol", &carol), "a member");
    checkSucceeded(check, eranosExpenseGroupWriterAddMember(writer, carol, id), "joins");

    EranosMember *stored = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterMember(writer, eranosTextData(id), &stored), "and reads back");

    EranosMember *previousMember = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterReplaceMember(writer, stored, &previousMember), "a member's replacement");
    checkSucceeded(check, eranosExpenseGroupWriterArchiveMember(writer, eranosTextData(id)), "their archiving");
    checkSucceeded(check, eranosExpenseGroupWriterUnarchiveMember(writer, eranosTextData(id)), "and unarchiving");

    EranosMember *removedMember = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterRemoveMember(writer, eranosTextData(id), &removedMember), "and removal");

    EranosCategory *removedCategory = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterRemoveCategory(writer, eranosTextData(flat.food), &removedCategory), "a category's removal");
    checkSucceeded(check, eranosExpenseGroupWriterAddCategory(writer, category, id), "and its return");
    checkThat(check, isText(id, eranosTextData(flat.food)), "under its identifier");

    EranosCurrencyRate *rate = nullptr;
    checkSucceeded(check, eranosCurrencyRateCreate("EUR", "5", &rate), "a rate");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    eranosCurrencyRateListPush(rates, rate);
    checkSucceeded(check, eranosExpenseGroupWriterChangeCurrency(writer, "RON", rates), "a change of currency");

    EranosCurrency *lei = nullptr;
    checkSucceeded(check, eranosExpenseGroupWriterCurrency(writer, &lei), "the currency after it");
    checkThat(check, isCurrency(lei, "RON"), "is the new one");
    checkThat(check,
              nullptr != previousCategory && nullptr != previousExpense && nullptr != removedExpense && nullptr != previousTransfer &&
                  nullptr != removedTransfer && nullptr != stored && nullptr != previousMember && nullptr != removedMember &&
                  nullptr != removedCategory,
              "every change answers");

    eranosExpenseGroupWriterRelease(writer);
    EranosError *const released = eranosExpenseGroupWriterName(writer, text);
    checkThat(check, isKind(released, ERANOS_ERROR_KIND_RELEASED), "a read after the release");

    EranosExpenseGroupWriter *const synchronous = eranosExpenseGroupWrite(flat.group);
    checkThat(check, nullptr != synchronous, "a write handle from a synchronous call");

    eranosExpenseGroupWriterDestroy(synchronous);
    eranosCurrencyRateListDestroy(rates);
    eranosCurrencyRateDestroy(rate);
    eranosCategoryDestroy(removedCategory);
    eranosMemberDestroy(removedMember);
    eranosMemberDestroy(previousMember);
    eranosMemberDestroy(stored);
    eranosMemberDestroy(carol);
    eranosTransferDestroy(removedTransfer);
    eranosTransferDestroy(previousTransfer);
    eranosExpenseDestroy(removedExpense);
    eranosExpenseDestroy(previousExpense);
    eranosCategoryDestroy(previousCategory);
    eranosTransferDestroy(transfer);
    eranosTransferListDestroy(transfers);
    eranosSettlementPlanDestroy(settlement);
    eranosMemberDestroy(member);
    eranosMemberListDestroy(members);
    eranosSummaryDestroy(summary);
    eranosExpenseSharesDestroy(shares);
    eranosExpenseDestroy(expense);
    eranosExpenseListDestroy(expenses);
    eranosCategoryDestroy(category);
    eranosCategoryListDestroy(categories);
    eranosExpenseGroupWriterDestroy(writer);
    eranosTextDestroy(id);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// A write handle whose calls went on after its release would read and change a group whose lock it no longer holds; every
/// call fails once the handle is released, and gives no object, no text, and no answer.
void everyCallOfAReleasedWriterFails(Check *const check) {
    Flat const flat = flatOf();
    EranosExpenseGroupWriter *const writer = eranosExpenseGroupWrite(flat.group);

    eranosExpenseGroupWriterRelease(writer);
    char const *const food = eranosTextData(flat.food);
    char const *const dinner = eranosTextData(flat.dinner);
    char const *const repayment = eranosTextData(flat.repayment);
    EranosText *const text = eranosTextCreate();

    checkThat(check,
              isKind(eranosExpenseGroupWriterId(writer, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterName(writer, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterNote(writer, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterLanguage(writer, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterSave(writer, text), ERANOS_ERROR_KIND_RELEASED) && 0U == eranosTextLength(text),
              "every read of text, which writes none");

    EranosCategoryList *categories = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterCategories(writer, &categories), ERANOS_ERROR_KIND_RELEASED) && nullptr == categories,
              "the categories");

    EranosCategory *category = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterCategory(writer, food, &category), ERANOS_ERROR_KIND_RELEASED) && nullptr == category,
              "a category");

    EranosCurrency *currency = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterCurrency(writer, &currency), ERANOS_ERROR_KIND_RELEASED) && nullptr == currency, "the currency");

    EranosExpenseList *expenses = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterExpenses(writer, &expenses), ERANOS_ERROR_KIND_RELEASED) && nullptr == expenses, "the expenses");

    EranosExpense *expense = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterExpense(writer, dinner, &expense), ERANOS_ERROR_KIND_RELEASED) && nullptr == expense,
              "an expense");

    EranosExpenseShares *shares = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterExpenseShares(writer, dinner, &shares), ERANOS_ERROR_KIND_RELEASED) && nullptr == shares,
              "an expense's shares");

    EranosSummary *summary = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterSummary(writer, &summary), ERANOS_ERROR_KIND_RELEASED) && nullptr == summary, "the summary");

    EranosMemberList *members = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterMembers(writer, &members), ERANOS_ERROR_KIND_RELEASED) && nullptr == members, "the members");

    EranosMember *member = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupWriterMember(writer, eranosTextData(flat.ana), &member), ERANOS_ERROR_KIND_RELEASED) && nullptr == member,
              "a member");

    bool found = true;
    bool archived = true;
    checkThat(check,
              isKind(eranosExpenseGroupWriterIsArchived(writer, eranosTextData(flat.ana), &found, &archived), ERANOS_ERROR_KIND_RELEASED) && !found &&
                  archived,
              "whether a member is archived, which gives no answer");

    EranosSettlementPlan *settlement = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupWriterSettlement(writer, ERANOS_SETTLEMENT_STRATEGY_DIRECT, &settlement), ERANOS_ERROR_KIND_RELEASED) &&
                  nullptr == settlement,
              "a settlement");

    EranosTransferList *transfers = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterTransfers(writer, &transfers), ERANOS_ERROR_KIND_RELEASED) && nullptr == transfers,
              "the transfers");

    EranosTransfer *transfer = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterTransfer(writer, repayment, &transfer), ERANOS_ERROR_KIND_RELEASED) && nullptr == transfer,
              "a transfer");

    EranosMoney *amount = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterTransferAmount(writer, repayment, &amount), ERANOS_ERROR_KIND_RELEASED) && nullptr == amount,
              "a transfer's amount");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    checkThat(check,
              isKind(eranosExpenseGroupWriterSetName(writer, "Home"), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterChangeCurrency(writer, "RON", rates), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterSetNote(writer, "Lease"), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterClearNote(writer), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterSetLanguage(writer, "ro"), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterClearLanguage(writer), ERANOS_ERROR_KIND_RELEASED),
              "every change of the details");
    eranosCurrencyRateListDestroy(rates);

    EranosMember *carol = nullptr;
    checkSucceeded(check, eranosMemberCreate("Carol", &carol), "a member");

    EranosMember *previousMember = nullptr;
    EranosMember *removedMember = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupWriterAddMember(writer, carol, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterReplaceMember(writer, carol, &previousMember), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterArchiveMember(writer, eranosTextData(flat.ana)), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterUnarchiveMember(writer, eranosTextData(flat.ana)), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterRemoveMember(writer, eranosTextData(flat.ana), &removedMember), ERANOS_ERROR_KIND_RELEASED) &&
                  0U == eranosTextLength(text) && nullptr == previousMember && nullptr == removedMember,
              "every change of a member");
    eranosMemberDestroy(carol);

    EranosCategory *travel = nullptr;
    checkSucceeded(check, eranosCategoryCreate("Travel", &travel), "a category");

    EranosCategory *previousCategory = nullptr;
    EranosCategory *removedCategory = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupWriterAddCategory(writer, travel, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterReplaceCategory(writer, travel, &previousCategory), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterRemoveCategory(writer, food, &removedCategory), ERANOS_ERROR_KIND_RELEASED) &&
                  0U == eranosTextLength(text) && nullptr == previousCategory && nullptr == removedCategory,
              "every change of a category");
    eranosCategoryDestroy(travel);

    EranosExpense *stored = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, dinner, &stored), "an expense of the group");

    EranosExpense *previousExpense = nullptr;
    EranosExpense *removedExpense = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupWriterAddExpense(writer, stored, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterReplaceExpense(writer, stored, &previousExpense), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterRemoveExpense(writer, dinner, &removedExpense), ERANOS_ERROR_KIND_RELEASED) &&
                  0U == eranosTextLength(text) && nullptr == previousExpense && nullptr == removedExpense,
              "every change of an expense");
    eranosExpenseDestroy(stored);

    EranosTransfer *kept = nullptr;
    checkSucceeded(check, eranosExpenseGroupTransfer(flat.group, repayment, &kept), "a transfer of the group");

    EranosTransfer *previousTransfer = nullptr;
    EranosTransfer *removedTransfer = nullptr;
    checkThat(check,
              isKind(eranosExpenseGroupWriterAddTransfer(writer, kept, text), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterReplaceTransfer(writer, kept, &previousTransfer), ERANOS_ERROR_KIND_RELEASED) &&
                  isKind(eranosExpenseGroupWriterRemoveTransfer(writer, repayment, &removedTransfer), ERANOS_ERROR_KIND_RELEASED) &&
                  0U == eranosTextLength(text) && nullptr == previousTransfer && nullptr == removedTransfer,
              "every change of a transfer");

    eranosTransferDestroy(kept);
    eranosTextDestroy(text);
    eranosExpenseGroupWriterDestroy(writer);
    flatDestroy(flat);
}

/// Bytes that are not UTF-8, passed on by a write handle, would reach the group as text it cannot hold; each call that takes text refuses
/// them, gives no object and no answer, and leaves the group as it was and the handle in use.
void everyCallOfAWriterRefusesTextThatIsNotUtf8(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const before = eranosTextCreate();
    EranosText *const after = eranosTextCreate();
    EranosExpenseGroupWriter *const writer = eranosExpenseGroupWrite(flat.group);
    checkSucceeded(check, eranosExpenseGroupWriterSave(writer, before), "the group before the calls");

    EranosCategory *category = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterCategory(writer, "\xff", &category), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == category,
              "a category");
    checkThat(check, isKind(eranosExpenseGroupWriterRemoveCategory(writer, "\xff", &category), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == category,
              "a category's removal");

    EranosExpense *expense = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterExpense(writer, "\xff", &expense), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == expense,
              "an expense");
    checkThat(check, isKind(eranosExpenseGroupWriterRemoveExpense(writer, "\xff", &expense), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == expense,
              "an expense's removal");

    EranosExpenseShares *shares = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterExpenseShares(writer, "\xff", &shares), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == shares,
              "an expense's shares");

    EranosMember *member = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterMember(writer, "\xff", &member), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == member,
              "a member");
    checkThat(check, isKind(eranosExpenseGroupWriterRemoveMember(writer, "\xff", &member), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == member,
              "a member's removal");

    bool found = true;
    bool archived = true;
    checkThat(check,
              isKind(eranosExpenseGroupWriterIsArchived(writer, "\xff", &found, &archived), ERANOS_ERROR_KIND_INVALID_TEXT) && !found && archived,
              "whether a member is archived, which gives no answer");

    EranosTransfer *transfer = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterTransfer(writer, "\xff", &transfer), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == transfer,
              "a transfer");
    checkThat(check, isKind(eranosExpenseGroupWriterRemoveTransfer(writer, "\xff", &transfer), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == transfer,
              "a transfer's removal");

    EranosMoney *amount = nullptr;
    checkThat(check, isKind(eranosExpenseGroupWriterTransferAmount(writer, "\xff", &amount), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == amount,
              "a transfer's amount");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    checkThat(check, isKind(eranosExpenseGroupWriterChangeCurrency(writer, "\xff", rates), ERANOS_ERROR_KIND_INVALID_TEXT), "a change of currency");
    eranosCurrencyRateListDestroy(rates);

    checkThat(check, isKind(eranosExpenseGroupWriterSetName(writer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a name");
    checkThat(check, isKind(eranosExpenseGroupWriterSetNote(writer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a note");
    checkThat(check, isKind(eranosExpenseGroupWriterSetLanguage(writer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a language");
    checkThat(check, isKind(eranosExpenseGroupWriterArchiveMember(writer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member's archiving");
    checkThat(check, isKind(eranosExpenseGroupWriterUnarchiveMember(writer, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member's unarchiving");

    checkSucceeded(check, eranosExpenseGroupWriterSave(writer, after), "the group after the calls");
    checkThat(check, isText(after, eranosTextData(before)), "is as it was");

    eranosExpenseGroupWriterDestroy(writer);
    eranosTextDestroy(after);
    eranosTextDestroy(before);
    flatDestroy(flat);
}

/// A cancelled change that still ran would change the group after the app gave the change up; one that kept waiting would
/// hold the worker thread for a lock it no longer needs.
void aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    EranosExpenseGroupReader *const reader = eranosExpenseGroupRead(flat.group);
    EranosCancellation *const cancellation = eranosCancellationCreate();

    checkThat(check, !eranosCancellationIsCancelled(cancellation), "a cancellation starts uncancelled");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    Waiter waiter;

    EranosUnitCallback const changeCallback = {waiting(&waiter), receiveUnit};
    eranosExpenseGroupChangeCurrencyAsync(flat.group, "RON", rates, cancellation, &changeCallback);
    eranosCancellationCancel(cancellation);
    checkThat(check, eranosCancellationIsCancelled(cancellation), "and is cancelled once cancelled");

    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_CANCELLED), "the change reports its cancellation");

    eranosExpenseGroupReaderRelease(reader);
    checkThat(check, isCurrency(eranosExpenseGroupCurrency(flat.group), "EUR"), "is still the euro");

    EranosTextCallback const lateCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupNameAsync(flat.group, cancellation, &lateCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_CANCELLED) && nullptr == waiter.text,
              "a call given a cancelled cancellation does not run");

    EranosOptionalTextCallback const lateNoteCallback = {waiting(&waiter), receiveText};
    eranosExpenseGroupNoteAsync(flat.group, cancellation, &lateNoteCallback);
    await(&waiter);
    checkThat(check, isKind(waiter.error, ERANOS_ERROR_KIND_CANCELLED) && nullptr == waiter.text, "nor one that returns optional text");

    eranosCurrencyRateListDestroy(rates);
    eranosCancellationDestroy(cancellation);
    eranosExpenseGroupReaderDestroy(reader);
    eranosTextDestroy(text);
    flatDestroy(flat);
}
