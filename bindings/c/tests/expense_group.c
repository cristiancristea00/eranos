// The tests of the group: its details, its entries and their lookups, its totals and settlements, a change of currency, a
// saved group, and every error a change reports with what it holds.

#include "eranos.h"
#include "support.h"
#include "tests.h"

#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

/// Details that did not reach the group, or a group that did not change as asked, would show an app a name the user replaced.
void aGroupHoldsItsDetailsAndChangesThem(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosNewExpenseGroup *details = nullptr;
    checkSucceeded(check, eranosNewExpenseGroupCreateWithId("flat", "Flat", "EUR", &details), "a new group's details under the app's identifier");

    eranosNewExpenseGroupId(details, text);
    checkThat(check, isText(text, "flat"), "keep it");
    checkThat(check, !eranosNewExpenseGroupNote(details, text) && !eranosNewExpenseGroupLanguage(details, text),
              "and start without note or language");
    checkSucceeded(check, eranosNewExpenseGroupSetId(details, "home"), "an identifier is set");
    checkSucceeded(check, eranosNewExpenseGroupSetCurrency(details, "RON"), "a currency is set");
    checkSucceeded(check, eranosNewExpenseGroupSetName(details, "Home"), "a name");
    checkSucceeded(check, eranosNewExpenseGroupSetNote(details, "Bills"), "a note");
    checkSucceeded(check, eranosNewExpenseGroupSetLanguage(details, "ro-RO"), "a language");

    eranosNewExpenseGroupCurrency(details, text);
    checkThat(check, isText(text, "RON"), "the currency as set");

    eranosNewExpenseGroupName(details, text);
    checkThat(check, isText(text, "Home"), "the name");

    eranosNewExpenseGroupId(details, text);
    checkThat(check, isText(text, "home"), "the identifier");
    checkThat(check,
              eranosNewExpenseGroupNote(details, text) && isText(text, "Bills") && eranosNewExpenseGroupLanguage(details, text) &&
                  isText(text, "ro-RO"),
              "the note and the language");
    checkThat(check,
              isKind(eranosNewExpenseGroupSetId(details, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosNewExpenseGroupSetCurrency(details, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosNewExpenseGroupSetName(details, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosNewExpenseGroupSetNote(details, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosNewExpenseGroupSetLanguage(details, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT),
              "its fields are text");
    checkSucceeded(check, eranosNewExpenseGroupSetLanguage(details, " "), "blank text for the language");

    EranosExpenseGroup *home = nullptr;
    checkSucceeded(check, eranosExpenseGroupCreate(details, &home), "a group under the app's identifier");

    eranosExpenseGroupId(home, text);
    checkThat(check, isText(text, "home"), "the one the app gave");
    checkThat(check, !eranosExpenseGroupLanguage(home, text), "and without a language, which blank text leaves it");
    eranosExpenseGroupDestroy(home);
    eranosErrorDestroy(eranosNewExpenseGroupSetId(details, " x"));

    EranosExpenseGroup *refused = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupCreate(details, &refused), ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE) &&
                  nullptr == refused,
              "an identifier the library refuses");

    eranosNewExpenseGroupClearNote(details);
    eranosNewExpenseGroupClearLanguage(details);
    checkThat(check, !eranosNewExpenseGroupNote(details, text) && !eranosNewExpenseGroupLanguage(details, text), "and clear");

    EranosNewExpenseGroup *noDetails = nullptr;
    checkThat(check, isKind(eranosNewExpenseGroupCreate("Flat", "\xff", &noDetails), ERANOS_ERROR_KIND_INVALID_TEXT), "a currency's code is text");
    checkThat(check, isKind(eranosNewExpenseGroupCreate("\xff", "EUR", &noDetails), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == noDetails,
              "a name is text");
    checkThat(check,
              isKind(eranosNewExpenseGroupCreateWithId("\xff", "Flat", "EUR", &noDetails), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == noDetails,
              "an identifier is text");

    EranosNewExpenseGroup *generated = nullptr;
    checkSucceeded(check, eranosNewExpenseGroupCreate("Flat", "RON", &generated), "a new group's details under a generated identifier");

    EranosText *const id = eranosTextCreate();
    eranosNewExpenseGroupId(generated, id);

    EranosExpenseGroup *group = nullptr;
    checkSucceeded(check, eranosExpenseGroupCreate(generated, &group), "a group");

    eranosExpenseGroupId(group, text);
    checkThat(check, isText(text, eranosTextData(id)) && eranosTextLength(text) == strlen("0199a000-0000-7000-8000-000000000001"),
              "the generated one, a hyphenated UUID");
    checkThat(check, isCurrency(eranosExpenseGroupCurrency(group), "RON"), "the one it started with");
    checkSucceeded(check, eranosExpenseGroupSetName(group, "Trip"), "a name is set");

    eranosExpenseGroupName(group, text);
    checkThat(check, isText(text, "Trip"), "the name as set");
    checkSucceeded(check, eranosExpenseGroupSetNote(group, " Summer "), "a note is set");
    checkThat(check, eranosExpenseGroupNote(group, text) && isText(text, "Summer"), "and read as set, trimmed");

    eranosExpenseGroupClearNote(group);
    checkThat(check, !eranosExpenseGroupNote(group, text) && isText(text, ""), "a note clears and reads as none");
    checkSucceeded(check, eranosExpenseGroupSetNote(group, "Summer"), "a note is set again");
    checkSucceeded(check, eranosExpenseGroupSetNote(group, " "), "blank text clears it");
    checkThat(check, !eranosExpenseGroupNote(group, text) && isText(text, ""), "and it reads as none");
    checkSucceeded(check, eranosExpenseGroupSetLanguage(group, "pt-pt"), "a language is set");
    checkThat(check, eranosExpenseGroupLanguage(group, text) && isText(text, "pt-PT"), "and read, canonical");

    eranosExpenseGroupClearLanguage(group);
    checkThat(check, !eranosExpenseGroupLanguage(group, text) && isText(text, ""), "a language clears and reads as none");
    checkSucceeded(check, eranosExpenseGroupSetLanguage(group, "pt-pt"), "a language is set again");
    checkSucceeded(check, eranosExpenseGroupSetLanguage(group, " "), "blank text clears it");
    checkThat(check, !eranosExpenseGroupLanguage(group, text) && isText(text, ""), "and it reads as none");
    checkThat(check, isFailure(eranosExpenseGroupSetName(group, " "), ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_EMPTY_NAME),
              "a blank name");
    checkThat(check,
              isFailure(eranosExpenseGroupSetLanguage(group, "not a tag"), ERANOS_ERROR_KIND_LANGUAGE, ERANOS_FAILURE_LANGUAGE_INVALID_LANGUAGE),
              "no tag");
    eranosErrorDestroy(eranosNewExpenseGroupSetName(generated, " "));

    EranosExpenseGroup *noGroup = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupCreate(generated, &noGroup), ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_EMPTY_NAME) &&
                  nullptr == noGroup,
              "a group needs a name");

    eranosExpenseGroupDestroy(group);
    eranosTextDestroy(id);
    eranosNewExpenseGroupDestroy(generated);
    eranosNewExpenseGroupDestroy(details);
    eranosTextDestroy(text);
}

/// Entries that did not come and go as asked would let an app show a deleted expense or lose an added one.
void entriesComeAndGoThroughTheGroup(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    EranosExpenseList *const expenses = eranosExpenseGroupExpenses(flat.group);
    EranosExpense *const dinner = eranosExpenseListGet(expenses, 0U);

    checkThat(check,
              1U == eranosExpenseListLength(expenses) && !eranosExpenseListIsEmpty(expenses) && nullptr != dinner &&
                  nullptr == eranosExpenseListGet(expenses, 1U),
              "the dinner, alone");

    eranosExpenseId(dinner, text);
    checkThat(check, isText(text, eranosTextData(flat.dinner)), "under its identifier");
    checkSucceeded(check, eranosExpenseSetName(dinner, "Supper"), "an edit");

    EranosExpense *previous = nullptr;
    checkSucceeded(check, eranosExpenseGroupReplaceExpense(flat.group, dinner, &previous), "replaces the expense");

    eranosExpenseName(previous, text);
    checkThat(check, isText(text, "Dinner") && !eranosExpenseNote(previous, text), "which comes back as it was, without a note");

    EranosExpense *expense = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, eranosTextData(flat.dinner), &expense), "the expense by its identifier");

    eranosExpenseName(expense, text);
    checkThat(check, isText(text, "Supper"), "as replaced");

    EranosExpenseShares *shares = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpenseShares(flat.group, eranosTextData(flat.dinner), &shares), "its shares");
    checkThat(check, nullptr != shares, "which it has");
    eranosExpenseSharesDestroy(shares);

    EranosExpense *removed = nullptr;
    checkSucceeded(check, eranosExpenseGroupRemoveExpense(flat.group, eranosTextData(flat.dinner), &removed), "the expense goes");

    eranosExpenseName(removed, text);
    checkThat(check, isText(text, "Supper"), "and comes back as it was");

    EranosExpense *gone = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, eranosTextData(flat.dinner), &gone), "a look for it");
    checkThat(check, nullptr == gone, "finds none");

    EranosTransferList *const transfers = eranosExpenseGroupTransfers(flat.group);
    EranosTransfer *const repayment = eranosTransferListGet(transfers, 0U);

    checkThat(check,
              1U == eranosTransferListLength(transfers) && !eranosTransferListIsEmpty(transfers) && nullptr == eranosTransferListGet(transfers, 1U),
              "the repayment, alone");
    checkSucceeded(check, eranosTransferSetNote(repayment, "Back"), "an edit");

    EranosTransfer *previousTransfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupReplaceTransfer(flat.group, repayment, &previousTransfer), "replaces the transfer");
    checkThat(check, !eranosTransferNote(previousTransfer, text), "which comes back without its note");

    EranosTransfer *transfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupTransfer(flat.group, eranosTextData(flat.repayment), &transfer), "the transfer by its identifier");
    checkThat(check, eranosTransferNote(transfer, text) && isText(text, "Back"), "as replaced");

    eranosTransferClearNote(transfer);
    EranosTransfer *noted = nullptr;
    checkSucceeded(check, eranosExpenseGroupReplaceTransfer(flat.group, transfer, &noted), "replaces the transfer without its note");

    EranosTransfer *unnoted = nullptr;
    checkSucceeded(check, eranosExpenseGroupTransfer(flat.group, eranosTextData(flat.repayment), &unnoted), "the transfer again");
    checkThat(check, eranosTransferNote(noted, text) && isText(text, "Back") && !eranosTransferNote(unnoted, text), "whose note it clears");
    eranosTransferDestroy(unnoted);
    eranosTransferDestroy(noted);

    EranosMoney *amount = nullptr;
    checkSucceeded(check, eranosExpenseGroupTransferAmount(flat.group, eranosTextData(flat.repayment), &amount), "its amount");
    checkThat(check, isAmount(amount, 1'000, "EUR"), "in the group currency");

    EranosTransfer *removedTransfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupRemoveTransfer(flat.group, eranosTextData(flat.repayment), &removedTransfer), "the transfer goes");
    checkThat(check, nullptr != removedTransfer, "and comes back");

    EranosCategoryList *const categories = eranosExpenseGroupCategories(flat.group);
    EranosCategory *const builtIn = eranosCategoryListGet(categories, 0U);

    checkThat(check,
              2U == eranosCategoryListLength(categories) && !eranosCategoryListIsEmpty(categories) && nullptr != builtIn &&
                  nullptr == eranosCategoryListGet(categories, 2U),
              "the built-in category and the food");

    EranosCategory *food = nullptr;
    checkSucceeded(check, eranosExpenseGroupCategory(flat.group, eranosTextData(flat.food), &food), "the food by its identifier");
    checkSucceeded(check, eranosCategorySetName(food, "Meals"), "an edit");

    EranosCategory *previousCategory = nullptr;
    checkSucceeded(check, eranosExpenseGroupReplaceCategory(flat.group, food, &previousCategory), "replaces the category");

    eranosCategoryName(previousCategory, text);
    checkThat(check, isText(text, "Food"), "which comes back as it was");

    EranosCategory *removedCategory = nullptr;
    checkSucceeded(check, eranosExpenseGroupRemoveCategory(flat.group, eranosTextData(flat.food), &removedCategory), "the category goes");

    eranosCategoryName(removedCategory, text);
    checkThat(check, isText(text, "Meals"), "and comes back as it was");

    EranosMemberList *const members = eranosExpenseGroupMembers(flat.group);
    EranosMember *const ana = eranosMemberListGet(members, 0U);

    checkThat(check, 2U == eranosMemberListLength(members) && !eranosMemberListIsEmpty(members) && nullptr == eranosMemberListGet(members, 2U),
              "Ana and Bob");
    checkSucceeded(check, eranosMemberSetLastName(ana, "Pop"), "an edit");

    EranosMember *previousMember = nullptr;
    checkSucceeded(check, eranosExpenseGroupReplaceMember(flat.group, ana, &previousMember), "replaces the member");
    checkThat(check, !eranosMemberLastName(previousMember, text), "who comes back as they were");

    EranosMember *member = nullptr;
    checkSucceeded(check, eranosExpenseGroupMember(flat.group, eranosTextData(flat.ana), &member), "the member by their identifier");
    checkThat(check, eranosMemberLastName(member, text) && isText(text, "Pop"), "as replaced");

    bool found = false;
    bool archived = false;

    checkSucceeded(check, eranosExpenseGroupArchiveMember(flat.group, eranosTextData(flat.bob)), "Bob is archived");
    checkSucceeded(check, eranosExpenseGroupIsArchived(flat.group, eranosTextData(flat.bob), &found, &archived), "and asked about");
    checkThat(check, found && archived, "and is");

    EranosExpenseGroupReader *const reader = eranosExpenseGroupRead(flat.group);
    found = false;
    archived = false;
    checkSucceeded(check, eranosExpenseGroupReaderIsArchived(reader, eranosTextData(flat.bob), &found, &archived),
                   "and asked about through a read handle");
    checkThat(check, found && archived, "and is there too");
    eranosExpenseGroupReaderDestroy(reader);
    checkSucceeded(check, eranosExpenseGroupUnarchiveMember(flat.group, eranosTextData(flat.bob)), "Bob is back");

    found = false;
    archived = true;
    checkSucceeded(check, eranosExpenseGroupIsArchived(flat.group, eranosTextData(flat.bob), &found, &archived), "and asked about");
    checkThat(check, found && !archived, "and is not");

    EranosMember *removedMember = nullptr;
    checkSucceeded(check, eranosExpenseGroupRemoveMember(flat.group, eranosTextData(flat.bob), &removedMember), "Bob goes, once nothing names him");

    eranosMemberFirstName(removedMember, text);
    checkThat(check, isText(text, "Bob"), "and comes back");

    eranosMemberDestroy(removedMember);
    eranosMemberDestroy(member);
    eranosMemberDestroy(previousMember);
    eranosMemberDestroy(ana);
    eranosMemberListDestroy(members);
    eranosCategoryDestroy(removedCategory);
    eranosCategoryDestroy(previousCategory);
    eranosCategoryDestroy(food);
    eranosCategoryDestroy(builtIn);
    eranosCategoryListDestroy(categories);
    eranosTransferDestroy(removedTransfer);
    eranosTransferDestroy(transfer);
    eranosTransferDestroy(previousTransfer);
    eranosTransferDestroy(repayment);
    eranosTransferListDestroy(transfers);
    eranosExpenseDestroy(removed);
    eranosExpenseDestroy(expense);
    eranosExpenseDestroy(previous);
    eranosExpenseDestroy(dinner);
    eranosExpenseListDestroy(expenses);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// An expense the group returned without the built-in category's identifier or the no-tip rule would leave an app unable to tell which category
/// it is in or what tip it has, and a built-in identifier or a no-tip rule other than the library's would file it under a category the group
/// does not hold or give it a tip.
void anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const uncategorised = eranosTextCreate();

    eranosIdentifierUncategorised(uncategorised);
    checkThat(check, isText(uncategorised, "00000000-0000-0000-0000-000000000000"), "the built-in category's identifier is the nil UUID");

    EranosCategory *builtIn = nullptr;
    checkSucceeded(check, eranosExpenseGroupCategory(flat.group, eranosTextData(uncategorised), &builtIn), "a look for it");
    checkThat(check, nullptr != builtIn, "finds the built-in category");
    checkThat(check, isNoTip(eranosTipRuleNone()), "the no-tip rule is 0 % shared proportionally");

    EranosExpense *const taxi = expenseOf("Taxi", eranosTextData(flat.ana), eranosTextData(flat.ana), eranosTextData(flat.bob));
    EranosText *const id = eranosTextCreate();

    checkSucceeded(check, eranosExpenseGroupAddExpense(flat.group, taxi, id), "an expense given neither");

    EranosExpense *added = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, eranosTextData(id), &added), "is found");
    checkThat(check, isUncategorised(added) && isNoTip(eranosExpenseTip(added)), "in the built-in category, with the no-tip rule");

    EranosTipValue *const nothing = eranosTipValueCreatePercentage(0);
    EranosTipRule *const zero = eranosTipRuleCreate(nothing);

    eranosExpenseSetTip(taxi, zero);
    EranosExpense *previous = nullptr;
    checkSucceeded(check, eranosExpenseGroupReplaceExpense(flat.group, taxi, &previous), "an expense given a 0 % tip shared proportionally");

    EranosExpense *replaced = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, eranosTextData(id), &replaced), "is found");
    checkThat(check, isNoTip(eranosExpenseTip(replaced)), "with the no-tip rule");

    eranosExpenseDestroy(replaced);
    eranosExpenseDestroy(previous);
    eranosTipRuleDestroy(zero);
    eranosTipValueDestroy(nothing);
    eranosExpenseDestroy(added);
    eranosTextDestroy(id);
    eranosExpenseDestroy(taxi);
    eranosCategoryDestroy(builtIn);
    eranosTextDestroy(uncategorised);
    flatDestroy(flat);
}

/// An entry the group kept under another identifier than the app gave it would break the app's link to its own record, and a
/// second entry under one identifier would stand for the first in every lookup.
void anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    EranosText *const named = eranosTextCreate();

    EranosMember *carla = nullptr;
    eranosErrorDestroy(eranosMemberCreateWithId("carla", "Carla", &carla));
    checkSucceeded(check, eranosExpenseGroupAddMember(flat.group, carla, text), "a member under the app's identifier");

    EranosMember *member = nullptr;
    checkSucceeded(check, eranosExpenseGroupMember(flat.group, "carla", &member), "is found by it");
    checkThat(check, isText(text, "carla") && nullptr != member, "and keeps it");

    eranosMemberId(member, named);
    checkThat(check, isText(named, "carla"), "the member holds it");

    EranosError *const memberTwice = eranosExpenseGroupAddMember(flat.group, carla, text);
    checkThat(check,
              holdsFailure(memberTwice, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_DUPLICATE_MEMBER) &&
                  eranosErrorMember(memberTwice, named) && isText(named, "carla"),
              "a second member under it is refused");

    EranosCategory *lodging = nullptr;
    eranosErrorDestroy(eranosCategoryCreateWithId("lodging", "Lodging", &lodging));
    checkSucceeded(check, eranosExpenseGroupAddCategory(flat.group, lodging, text), "a category under the app's identifier");

    EranosCategory *category = nullptr;
    checkSucceeded(check, eranosExpenseGroupCategory(flat.group, "lodging", &category), "is found by it");
    checkThat(check, isText(text, "lodging") && nullptr != category, "and keeps it");

    eranosCategoryId(category, named);
    checkThat(check, isText(named, "lodging"), "the category holds it");
    eranosErrorDestroy(eranosCategorySetName(lodging, "Rooms"));

    EranosError *const categoryTwice = eranosExpenseGroupAddCategory(flat.group, lodging, text);
    checkThat(check,
              holdsFailure(categoryTwice, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_DUPLICATE_CATEGORY) &&
                  eranosErrorCategory(categoryTwice, named) && isText(named, "lodging"),
              "a second category under it is refused, whatever its name");

    EranosExpense *const receipt = expenseOf("Receipt", eranosTextData(flat.ana), eranosTextData(flat.ana), eranosTextData(flat.bob));
    eranosErrorDestroy(eranosExpenseSetId(receipt, "receipt-17"));
    checkSucceeded(check, eranosExpenseGroupAddExpense(flat.group, receipt, text), "an expense under the app's identifier");

    EranosExpense *expense = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, "receipt-17", &expense), "is found by it");
    checkThat(check, isText(text, "receipt-17") && nullptr != expense, "and keeps it");

    eranosExpenseId(expense, named);
    checkThat(check, isText(named, "receipt-17"), "the expense holds it");

    EranosError *const expenseTwice = eranosExpenseGroupAddExpense(flat.group, receipt, text);
    checkThat(check,
              holdsFailure(expenseTwice, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_DUPLICATE_EXPENSE) &&
                  eranosErrorExpense(expenseTwice, named) && isText(named, "receipt-17"),
              "a second expense under it is refused");

    EranosTransfer *const cash = transferOf(eranosTextData(flat.ana), eranosTextData(flat.bob), 500);
    eranosErrorDestroy(eranosTransferSetId(cash, "payment-3"));
    checkSucceeded(check, eranosExpenseGroupAddTransfer(flat.group, cash, text), "a transfer under the app's identifier");

    EranosTransfer *transfer = nullptr;
    checkSucceeded(check, eranosExpenseGroupTransfer(flat.group, "payment-3", &transfer), "is found by it");
    checkThat(check, isText(text, "payment-3") && nullptr != transfer, "and keeps it");

    eranosTransferId(transfer, named);
    checkThat(check, isText(named, "payment-3"), "the transfer holds it");

    EranosError *const transferTwice = eranosExpenseGroupAddTransfer(flat.group, cash, text);
    checkThat(check,
              holdsFailure(transferTwice, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_DUPLICATE_TRANSFER) &&
                  eranosErrorTransfer(transferTwice, named) && isText(named, "payment-3"),
              "a second transfer under it is refused");

    eranosErrorDestroy(transferTwice);
    eranosTransferDestroy(transfer);
    eranosTransferDestroy(cash);
    eranosErrorDestroy(expenseTwice);
    eranosExpenseDestroy(expense);
    eranosExpenseDestroy(receipt);
    eranosErrorDestroy(categoryTwice);
    eranosCategoryDestroy(category);
    eranosCategoryDestroy(lodging);
    eranosErrorDestroy(memberTwice);
    eranosMemberDestroy(member);
    eranosMemberDestroy(carla);
    eranosTextDestroy(named);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// A phone number or an IBAN that lost on its way through the group the text the library derives from it would show an app a
/// number it could not group for reading, or an account without its country.
void aPhoneNumberAndAnIbanComeBackFromTheGroupWithTheTextTheLibraryDerives(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();

    EranosMember *carla = nullptr;
    eranosErrorDestroy(eranosMemberCreate("Carla", &carla));
    checkSucceeded(check, eranosMemberSetPhone(carla, "+351912345678"), "a phone number");

    EranosPaymentAccountDetails *details = nullptr;
    checkSucceeded(check, eranosPaymentAccountDetailsCreateIban("GB82WEST12345698765432", &details), "an IBAN");

    EranosPaymentAccount *bank = nullptr;
    eranosErrorDestroy(eranosPaymentAccountCreate("Bank", details, &bank));

    EranosPaymentAccountList *const accounts = eranosPaymentAccountListCreate();
    eranosPaymentAccountListPush(accounts, bank);
    eranosMemberSetAccounts(carla, accounts);
    checkSucceeded(check, eranosExpenseGroupAddMember(flat.group, carla, text), "join the group with a member");

    EranosMember *member = nullptr;
    checkSucceeded(check, eranosExpenseGroupMember(flat.group, eranosTextData(text), &member), "who is found");

    EranosPhoneNumber *const phone = eranosMemberPhone(member);
    checkThat(check, nullptr != phone, "with the phone number");

    eranosPhoneNumberE164(phone, text);
    checkThat(check, isText(text, "+351912345678"), "in E.164 form");

    eranosPhoneNumberInternational(phone, text);
    checkThat(check, isText(text, "+351 912 345 678"), "and in the international form the library derives from it");

    EranosPaymentAccountList *const readAccounts = eranosMemberAccounts(member);
    EranosPaymentAccount *const account = eranosPaymentAccountListGet(readAccounts, 0U);
    EranosPaymentAccountDetails *const readDetails = eranosPaymentAccountDetails(account);

    checkThat(check, eranosPaymentAccountDetailsIban(readDetails, text) && isText(text, "GB82WEST12345698765432"), "and the IBAN");
    checkThat(check, eranosPaymentAccountDetailsCountryCode(readDetails, text) && isText(text, "GB"), "with the country code it derives");

    eranosPaymentAccountDetailsDestroy(readDetails);
    eranosPaymentAccountDestroy(account);
    eranosPaymentAccountListDestroy(readAccounts);
    eranosPhoneNumberDestroy(phone);
    eranosMemberDestroy(member);
    eranosPaymentAccountListDestroy(accounts);
    eranosPaymentAccountDestroy(bank);
    eranosPaymentAccountDetailsDestroy(details);
    eranosMemberDestroy(carla);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// An identifier that is not one would reach the library as no entry's, or as another's; each of the group's lookups refuses
/// it, in both forms, with the failure of the rule it breaks, and gives no object and no answer.
void anIdentifierThatIsNotOneIsRefusedByEveryLookup(Check *const check) {
    Flat const flat = flatOf();
    char letters[66] = {};

    memset(letters, 'a', sizeof letters - 1U);
    RefusedText const refused[] = {
        {.failure = ERANOS_FAILURE_ID_EMPTY, .text = ""},
        {.failure = ERANOS_FAILURE_ID_TOO_LONG, .text = letters},
        {.failure = ERANOS_FAILURE_ID_CONTROL_CHARACTER, .text = "a\tb"},
        {.failure = ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE, .text = " ana"},
    };

    for (size_t index = 0U; sizeof refused / sizeof refused[0] > index; ++index) {
        char const *const nobody = refused[index].text;
        EranosFailure const failure = refused[index].failure;

        EranosCategory *category = nullptr;
        checkThat(check, isFailure(eranosExpenseGroupCategory(flat.group, nobody, &category), ERANOS_ERROR_KIND_ID, failure) && nullptr == category,
                  "a category");

        EranosExpense *expense = nullptr;
        checkThat(check, isFailure(eranosExpenseGroupExpense(flat.group, nobody, &expense), ERANOS_ERROR_KIND_ID, failure) && nullptr == expense,
                  "an expense");

        EranosExpenseShares *shares = nullptr;
        checkThat(check, isFailure(eranosExpenseGroupExpenseShares(flat.group, nobody, &shares), ERANOS_ERROR_KIND_ID, failure) && nullptr == shares,
                  "an expense's shares");

        EranosMember *member = nullptr;
        checkThat(check, isFailure(eranosExpenseGroupMember(flat.group, nobody, &member), ERANOS_ERROR_KIND_ID, failure) && nullptr == member,
                  "a member");

        bool found = true;
        bool archived = true;
        checkThat(check,
                  isFailure(eranosExpenseGroupIsArchived(flat.group, nobody, &found, &archived), ERANOS_ERROR_KIND_ID, failure) && !found && archived,
                  "whether a member is archived, which gives no answer");

        EranosTransfer *transfer = nullptr;
        checkThat(check, isFailure(eranosExpenseGroupTransfer(flat.group, nobody, &transfer), ERANOS_ERROR_KIND_ID, failure) && nullptr == transfer,
                  "a transfer");

        EranosMoney *amount = nullptr;
        checkThat(check, isFailure(eranosExpenseGroupTransferAmount(flat.group, nobody, &amount), ERANOS_ERROR_KIND_ID, failure) && nullptr == amount,
                  "a transfer's amount");

        Waiter waiter;
        EranosFoundCategoryCallback const categoryCallback = {waiting(&waiter), receiveCategory};
        eranosExpenseGroupCategoryAsync(flat.group, nobody, nullptr, &categoryCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && nullptr == waiter.object, "a category, asynchronously");

        EranosFoundExpenseCallback const expenseCallback = {waiting(&waiter), receiveExpense};
        eranosExpenseGroupExpenseAsync(flat.group, nobody, nullptr, &expenseCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && nullptr == waiter.object, "an expense, asynchronously");

        EranosFoundExpenseSharesCallback const sharesCallback = {waiting(&waiter), receiveExpenseShares};
        eranosExpenseGroupExpenseSharesAsync(flat.group, nobody, nullptr, &sharesCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && nullptr == waiter.object, "an expense's shares, asynchronously");

        EranosFoundMemberCallback const memberCallback = {waiting(&waiter), receiveMember};
        eranosExpenseGroupMemberAsync(flat.group, nobody, nullptr, &memberCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && nullptr == waiter.object, "a member, asynchronously");

        EranosFoundFlagCallback const archivedCallback = {waiting(&waiter), receiveFlag};
        eranosExpenseGroupIsArchivedAsync(flat.group, nobody, nullptr, &archivedCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && !waiter.answered, "whether a member is archived, asynchronously");

        EranosFoundTransferCallback const transferCallback = {waiting(&waiter), receiveTransfer};
        eranosExpenseGroupTransferAsync(flat.group, nobody, nullptr, &transferCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && nullptr == waiter.object, "a transfer, asynchronously");

        EranosFoundMoneyCallback const amountCallback = {waiting(&waiter), receiveMoney};
        eranosExpenseGroupTransferAmountAsync(flat.group, nobody, nullptr, &amountCallback);
        await(&waiter);
        checkThat(check, isFailure(waiter.error, ERANOS_ERROR_KIND_ID, failure) && nullptr == waiter.object, "a transfer's amount, asynchronously");
    }

    flatDestroy(flat);
}

/// Bytes that are not UTF-8, passed on, would reach the group as text it cannot hold, and a call that changed the group before it refused
/// them would keep half of what the app asked for; each call that takes text refuses them, gives no object and no answer, and leaves the
/// group as it was.
void everyCallOfTheGroupRefusesTextThatIsNotUtf8(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const before = eranosTextCreate();
    EranosText *const after = eranosTextCreate();
    eranosExpenseGroupSave(flat.group, before);

    EranosExpenseGroup *loaded = nullptr;
    checkThat(check, isKind(eranosExpenseGroupLoad("\xff", &loaded), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == loaded, "a saved group");

    EranosCategory *category = nullptr;
    checkThat(check, isKind(eranosExpenseGroupCategory(flat.group, "\xff", &category), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == category,
              "a category");
    checkThat(check, isKind(eranosExpenseGroupRemoveCategory(flat.group, "\xff", &category), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == category,
              "a category's removal");

    EranosExpense *expense = nullptr;
    checkThat(check, isKind(eranosExpenseGroupExpense(flat.group, "\xff", &expense), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == expense,
              "an expense");
    checkThat(check, isKind(eranosExpenseGroupRemoveExpense(flat.group, "\xff", &expense), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == expense,
              "an expense's removal");

    EranosExpenseShares *shares = nullptr;
    checkThat(check, isKind(eranosExpenseGroupExpenseShares(flat.group, "\xff", &shares), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == shares,
              "an expense's shares");

    EranosMember *member = nullptr;
    checkThat(check, isKind(eranosExpenseGroupMember(flat.group, "\xff", &member), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == member, "a member");
    checkThat(check, isKind(eranosExpenseGroupRemoveMember(flat.group, "\xff", &member), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == member,
              "a member's removal");

    bool found = true;
    bool archived = true;
    checkThat(check,
              isKind(eranosExpenseGroupIsArchived(flat.group, "\xff", &found, &archived), ERANOS_ERROR_KIND_INVALID_TEXT) && !found && archived,
              "whether a member is archived, which gives no answer");

    EranosTransfer *transfer = nullptr;
    checkThat(check, isKind(eranosExpenseGroupTransfer(flat.group, "\xff", &transfer), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == transfer,
              "a transfer");
    checkThat(check, isKind(eranosExpenseGroupRemoveTransfer(flat.group, "\xff", &transfer), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == transfer,
              "a transfer's removal");

    EranosMoney *amount = nullptr;
    checkThat(check, isKind(eranosExpenseGroupTransferAmount(flat.group, "\xff", &amount), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == amount,
              "a transfer's amount");

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    checkThat(check, isKind(eranosExpenseGroupChangeCurrency(flat.group, "\xff", rates), ERANOS_ERROR_KIND_INVALID_TEXT), "a change of currency");
    eranosCurrencyRateListDestroy(rates);

    checkThat(check, isKind(eranosExpenseGroupSetName(flat.group, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a name");
    checkThat(check, isKind(eranosExpenseGroupSetNote(flat.group, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a note");
    checkThat(check, isKind(eranosExpenseGroupSetLanguage(flat.group, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a language");
    checkThat(check, isKind(eranosExpenseGroupArchiveMember(flat.group, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member's archiving");
    checkThat(check, isKind(eranosExpenseGroupUnarchiveMember(flat.group, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT), "a member's unarchiving");

    eranosExpenseGroupSave(flat.group, after);
    checkThat(check, isText(after, eranosTextData(before)), "the group is as it was");

    eranosTextDestroy(after);
    eranosTextDestroy(before);
    flatDestroy(flat);
}

/// A lookup that reported an error for an identifier nothing has, or gave an object or an answer for it, would make an app treat a deleted
/// entry as a failure, or show one that is gone, or a member who left as active; each lookup, in every form, reports no error and gives no
/// object and no answer.
void aLookupOfAnIdentifierNothingHasReportsNoErrorAndNoObject(Check *const check) {
    Flat const flat = flatOf();
    char const *const unknown = "0199a000-0000-7000-8000-00000000ffff";
    EranosCategory *category = nullptr;
    EranosExpense *expense = nullptr;
    EranosExpenseShares *shares = nullptr;
    EranosMember *member = nullptr;
    EranosTransfer *transfer = nullptr;
    EranosMoney *amount = nullptr;

    checkSucceeded(check, eranosExpenseGroupCategory(flat.group, unknown, &category), "a category");
    checkSucceeded(check, eranosExpenseGroupExpense(flat.group, unknown, &expense), "an expense");
    checkSucceeded(check, eranosExpenseGroupExpenseShares(flat.group, unknown, &shares), "an expense's shares");
    checkSucceeded(check, eranosExpenseGroupMember(flat.group, unknown, &member), "a member");
    checkSucceeded(check, eranosExpenseGroupTransfer(flat.group, unknown, &transfer), "a transfer");
    checkSucceeded(check, eranosExpenseGroupTransferAmount(flat.group, unknown, &amount), "a transfer's amount");
    checkThat(check, nullptr == category && nullptr == expense && nullptr == shares && nullptr == member && nullptr == transfer && nullptr == amount,
              "the group's lookups find none");

    bool found = true;
    bool archived = true;
    checkSucceeded(check, eranosExpenseGroupIsArchived(flat.group, unknown, &found, &archived), "whether a member is archived");
    checkThat(check, !found && archived, "which gives no answer");

    EranosExpenseGroupReader *const reader = eranosExpenseGroupRead(flat.group);
    checkSucceeded(check, eranosExpenseGroupReaderCategory(reader, unknown, &category), "a category, through a read handle");
    checkSucceeded(check, eranosExpenseGroupReaderExpense(reader, unknown, &expense), "an expense, through a read handle");
    checkSucceeded(check, eranosExpenseGroupReaderExpenseShares(reader, unknown, &shares), "an expense's shares, through a read handle");
    checkSucceeded(check, eranosExpenseGroupReaderMember(reader, unknown, &member), "a member, through a read handle");
    checkSucceeded(check, eranosExpenseGroupReaderTransfer(reader, unknown, &transfer), "a transfer, through a read handle");
    checkSucceeded(check, eranosExpenseGroupReaderTransferAmount(reader, unknown, &amount), "a transfer's amount, through a read handle");
    checkThat(check, nullptr == category && nullptr == expense && nullptr == shares && nullptr == member && nullptr == transfer && nullptr == amount,
              "the read handle's lookups find none");

    found = true;
    checkSucceeded(check, eranosExpenseGroupReaderIsArchived(reader, unknown, &found, &archived),
                   "whether a member is archived, through a read handle");
    checkThat(check, !found && archived, "which gives no answer there either");
    eranosExpenseGroupReaderDestroy(reader);

    EranosExpenseGroupWriter *const writer = eranosExpenseGroupWrite(flat.group);
    checkSucceeded(check, eranosExpenseGroupWriterCategory(writer, unknown, &category), "a category, through a write handle");
    checkSucceeded(check, eranosExpenseGroupWriterExpense(writer, unknown, &expense), "an expense, through a write handle");
    checkSucceeded(check, eranosExpenseGroupWriterExpenseShares(writer, unknown, &shares), "an expense's shares, through a write handle");
    checkSucceeded(check, eranosExpenseGroupWriterMember(writer, unknown, &member), "a member, through a write handle");
    checkSucceeded(check, eranosExpenseGroupWriterTransfer(writer, unknown, &transfer), "a transfer, through a write handle");
    checkSucceeded(check, eranosExpenseGroupWriterTransferAmount(writer, unknown, &amount), "a transfer's amount, through a write handle");
    checkThat(check, nullptr == category && nullptr == expense && nullptr == shares && nullptr == member && nullptr == transfer && nullptr == amount,
              "the write handle's lookups find none");

    found = true;
    checkSucceeded(check, eranosExpenseGroupWriterIsArchived(writer, unknown, &found, &archived),
                   "whether a member is archived, through a write handle");
    checkThat(check, !found && archived, "which gives no answer through it either");
    eranosExpenseGroupWriterDestroy(writer);

    Waiter waiter;
    EranosFoundCategoryCallback const categoryCallback = {waiting(&waiter), receiveCategory};
    eranosExpenseGroupCategoryAsync(flat.group, unknown, nullptr, &categoryCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.object, "a category, asynchronously");

    EranosFoundExpenseCallback const expenseCallback = {waiting(&waiter), receiveExpense};
    eranosExpenseGroupExpenseAsync(flat.group, unknown, nullptr, &expenseCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.object, "an expense, asynchronously");

    EranosFoundExpenseSharesCallback const sharesCallback = {waiting(&waiter), receiveExpenseShares};
    eranosExpenseGroupExpenseSharesAsync(flat.group, unknown, nullptr, &sharesCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.object, "an expense's shares, asynchronously");

    EranosFoundMemberCallback const memberCallback = {waiting(&waiter), receiveMember};
    eranosExpenseGroupMemberAsync(flat.group, unknown, nullptr, &memberCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.object, "a member, asynchronously");

    EranosFoundFlagCallback const archivedCallback = {waiting(&waiter), receiveFlag};
    eranosExpenseGroupIsArchivedAsync(flat.group, unknown, nullptr, &archivedCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && !waiter.answered, "whether a member is archived, asynchronously");

    EranosFoundTransferCallback const transferCallback = {waiting(&waiter), receiveTransfer};
    eranosExpenseGroupTransferAsync(flat.group, unknown, nullptr, &transferCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.object, "a transfer, asynchronously");

    EranosFoundMoneyCallback const amountCallback = {waiting(&waiter), receiveMoney};
    eranosExpenseGroupTransferAmountAsync(flat.group, unknown, nullptr, &amountCallback);
    await(&waiter);
    checkThat(check, nullptr == waiter.error && nullptr == waiter.object, "a transfer's amount, asynchronously");

    flatDestroy(flat);
}

/// A split or an expense that named other participants than its members would show an app who shares a cost wrongly; a split
/// lists its members in its own order, and an expense every member it names, each once, in the order of their identifiers.
void theParticipantsOfASplitAndOfAnExpenseAreTheirMembers(Check *const check) {
    Flat const flat = flatOf();
    char const *const ana = eranosTextData(flat.ana);
    char const *const bob = eranosTextData(flat.bob);
    EranosSplit *const split = equally(bob, ana);

    EranosTextList *participants = nullptr;
    checkSucceeded(check, eranosSplitMembers(split, &participants), "a split's participants");
    checkThat(check, listsMembers(participants, bob, ana), "in the split's order");

    EranosExpense *const expense = expenseOf("Taxi", bob, ana, bob);
    checkSucceeded(check, eranosExpenseMembers(expense, &participants), "an expense's participants");
    checkThat(check, listsMembers(participants, ana, bob), "each once, in the order of their identifiers");

    eranosExpenseDestroy(expense);
    eranosSplitDestroy(split);
    flatDestroy(flat);
}

/// A replacement or a removal of an entry the group does not hold would change another entry, or report a change it never
/// made; each is refused, and gives no entry back.
void anEntryTheGroupDoesNotHoldIsNeitherReplacedNorRemoved(Check *const check) {
    Flat const flat = flatOf();
    char const *const unknown = "0199a000-0000-7000-8000-00000000ffff";
    char const *const ana = eranosTextData(flat.ana);
    char const *const bob = eranosTextData(flat.bob);

    EranosCategory *category = nullptr;
    checkSucceeded(check, eranosCategoryCreateWithId(unknown, "Travel", &category), "a category the group does not hold");

    EranosCategory *previousCategory = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupReplaceCategory(flat.group, category, &previousCategory), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_CATEGORY) &&
                  nullptr == previousCategory,
              "a category is not replaced");
    checkThat(check,
              isFailure(eranosExpenseGroupRemoveCategory(flat.group, unknown, &previousCategory), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_CATEGORY) &&
                  nullptr == previousCategory,
              "nor removed");

    EranosExpense *const expense = expenseOf("Taxi", ana, ana, bob);
    checkSucceeded(check, eranosExpenseSetId(expense, unknown), "an expense's identifier");

    EranosExpense *previousExpense = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupReplaceExpense(flat.group, expense, &previousExpense), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_EXPENSE) &&
                  nullptr == previousExpense,
              "an expense is not replaced");
    checkThat(check,
              isFailure(eranosExpenseGroupRemoveExpense(flat.group, unknown, &previousExpense), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_EXPENSE) &&
                  nullptr == previousExpense,
              "nor removed");

    EranosMember *member = nullptr;
    checkSucceeded(check, eranosMemberCreateWithId(unknown, "Carol", &member), "a member the group does not hold");

    EranosMember *previousMember = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupReplaceMember(flat.group, member, &previousMember), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_MEMBER) &&
                  nullptr == previousMember,
              "a member is not replaced");
    checkThat(check,
              isFailure(eranosExpenseGroupRemoveMember(flat.group, unknown, &previousMember), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_MEMBER) &&
                  nullptr == previousMember,
              "nor removed");

    EranosTransfer *const transfer = transferOf(ana, bob, 500);
    checkSucceeded(check, eranosTransferSetId(transfer, unknown), "a transfer's identifier");

    EranosTransfer *previousTransfer = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupReplaceTransfer(flat.group, transfer, &previousTransfer), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_TRANSFER) &&
                  nullptr == previousTransfer,
              "a transfer is not replaced");
    checkThat(check,
              isFailure(eranosExpenseGroupRemoveTransfer(flat.group, unknown, &previousTransfer), ERANOS_ERROR_KIND_EXPENSE_GROUP,
                        ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_TRANSFER) &&
                  nullptr == previousTransfer,
              "nor removed");

    eranosTransferDestroy(transfer);
    eranosMemberDestroy(member);
    eranosExpenseDestroy(expense);
    eranosCategoryDestroy(category);
    flatDestroy(flat);
}

/// Totals that did not add up, or lost a member, would tell a member they owe what they do not.
void theSummaryAndTheSharesAddUp(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    EranosSummary *const summary = eranosExpenseGroupSummary(flat.group);

    checkThat(check, isAmount(eranosSummaryTotalSpent(summary), 3'000, "EUR"), "the dinner is all that was spent");

    EranosCategoryTotalList *const categoryTotals = eranosSummaryCategoryTotals(summary);
    EranosCategoryTotal *const food = eranosCategoryTotalListGet(categoryTotals, 0U);

    eranosCategoryTotalCategory(food, text);
    checkThat(check,
              1U == eranosCategoryTotalListLength(categoryTotals) && !eranosCategoryTotalListIsEmpty(categoryTotals) &&
                  nullptr == eranosCategoryTotalListGet(categoryTotals, 1U) && isText(text, eranosTextData(flat.food)) &&
                  isAmount(eranosCategoryTotalTotal(food), 3'000, "EUR"),
              "all of it on food");

    EranosMemberCategoryTotalsList *const memberTotals = eranosSummaryMemberCategoryTotals(summary);
    EranosMemberCategoryTotals *const anaTotals = eranosMemberCategoryTotalsListGet(memberTotals, 0U);

    eranosMemberCategoryTotalsMember(anaTotals, text);
    EranosCategoryTotalList *const anaFood = eranosMemberCategoryTotalsTotals(anaTotals);
    checkThat(check,
              2U == eranosMemberCategoryTotalsListLength(memberTotals) && !eranosMemberCategoryTotalsListIsEmpty(memberTotals) &&
                  nullptr == eranosMemberCategoryTotalsListGet(memberTotals, 2U) && isText(text, eranosTextData(flat.ana)) &&
                  1U == eranosCategoryTotalListLength(anaFood),
              "each member's share of the food");

    EranosMemberSummaryList *const members = eranosSummaryMembers(summary);
    EranosMemberSummary *const ana = eranosMemberSummaryListGet(members, 0U);

    eranosMemberSummaryMember(ana, text);
    EranosBalance *const balance = eranosMemberSummaryBalance(ana);
    checkThat(check,
              2U == eranosMemberSummaryListLength(members) && !eranosMemberSummaryListIsEmpty(members) &&
                  nullptr == eranosMemberSummaryListGet(members, 2U) && isText(text, eranosTextData(flat.ana)) &&
                  ERANOS_BALANCE_KIND_GETS_BACK == eranosBalanceKind(balance),
              "Ana is owed");
    checkThat(check,
              isAmount(eranosMemberSummaryPaid(ana), 3'000, "EUR") && isAmount(eranosMemberSummaryShare(ana), 1'500, "EUR") &&
                  isAmount(eranosMemberSummaryReceived(ana), 1'000, "EUR") && isAmount(eranosMemberSummarySent(ana), 0, "EUR") &&
                  isAmount(eranosMemberSummaryNet(ana), 500, "EUR"),
              "Ana paid 30.00, consumed 15.00, and got 10.00 back, so she is owed 5.00");

    EranosMemberSummary *found = nullptr;
    checkSucceeded(check, eranosSummaryMember(summary, eranosTextData(flat.ana), &found), "Ana's totals, looked up");
    checkThat(check, isAmount(eranosMemberSummaryPaid(found), 3'000, "EUR"), "are hers");
    eranosMemberSummaryDestroy(found);

    EranosMemberSummary *absent = nullptr;
    checkSucceeded(check, eranosSummaryMember(summary, "nobody", &absent), "the totals of a member without entries");

    EranosBalance *const settled = eranosMemberSummaryBalance(absent);
    eranosMemberSummaryMember(absent, text);
    checkThat(check,
              isText(text, "nobody") && isAmount(eranosMemberSummaryPaid(absent), 0, "EUR") &&
                  ERANOS_BALANCE_KIND_SETTLED == eranosBalanceKind(settled),
              "are zero and settled");
    eranosBalanceDestroy(settled);
    eranosMemberSummaryDestroy(absent);

    EranosMoney *spent = nullptr;
    checkSucceeded(check, eranosSummaryCategoryTotal(summary, eranosTextData(flat.food), &spent), "the food's total, looked up");
    checkThat(check, isAmount(spent, 3'000, "EUR"), "is the dinner");
    checkSucceeded(check, eranosSummaryCategoryTotal(summary, "nothing", &spent), "the total of a category without expenses");
    checkThat(check, isAmount(spent, 0, "EUR"), "is zero");
    checkSucceeded(check, eranosSummaryMemberCategoryTotal(summary, eranosTextData(flat.ana), eranosTextData(flat.food), &spent), "Ana's food");
    checkThat(check, isAmount(spent, 1'500, "EUR"), "is half the dinner");
    checkSucceeded(check, eranosSummaryMemberCategoryTotal(summary, "nobody", eranosTextData(flat.food), &spent), "a stranger's food");
    checkThat(check, isAmount(spent, 0, "EUR"), "is zero");
    checkThat(check,
              isKind(eranosSummaryMember(summary, "\xff", &absent), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == absent &&
                  isKind(eranosSummaryCategoryTotal(summary, "\xff", &spent), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == spent &&
                  isKind(eranosSummaryMemberCategoryTotal(summary, "\xff", "\xff", &spent), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == spent &&
                  isKind(eranosSummaryMemberCategoryTotal(summary, eranosTextData(flat.ana), "\xff", &spent), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  nullptr == spent,
              "a lookup's identifiers are text");

    EranosExpenseShares *shares = nullptr;
    checkSucceeded(check, eranosExpenseGroupExpenseShares(flat.group, eranosTextData(flat.dinner), &shares), "the dinner's shares");

    EranosMemberShareList *const memberShares = eranosExpenseSharesMembers(shares);
    EranosMemberShare *const anaShare = eranosMemberShareListGet(memberShares, 0U);

    eranosMemberShareMember(anaShare, text);
    checkThat(check,
              isAmount(eranosExpenseSharesTotal(shares), 3'000, "EUR") && isAmount(eranosExpenseSharesTip(shares), 0, "EUR") &&
                  2U == eranosMemberShareListLength(memberShares) && !eranosMemberShareListIsEmpty(memberShares) &&
                  nullptr == eranosMemberShareListGet(memberShares, 2U),
              "30.00 EUR, no tip, two shares");
    checkThat(check,
              isText(text, eranosTextData(flat.ana)) && isAmount(eranosMemberSharePaid(anaShare), 3'000, "EUR") &&
                  isAmount(eranosMemberShareShare(anaShare), 1'500, "EUR"),
              "Ana paid it and has half");

    eranosMemberShareDestroy(anaShare);
    eranosMemberShareListDestroy(memberShares);
    eranosExpenseSharesDestroy(shares);
    eranosBalanceDestroy(balance);
    eranosMemberSummaryDestroy(ana);
    eranosMemberSummaryListDestroy(members);
    eranosCategoryTotalListDestroy(anaFood);
    eranosMemberCategoryTotalsDestroy(anaTotals);
    eranosMemberCategoryTotalsListDestroy(memberTotals);
    eranosCategoryTotalDestroy(food);
    eranosCategoryTotalListDestroy(categoryTotals);
    eranosSummaryDestroy(summary);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// A strategy that settled otherwise than the library would ask a member to pay twice.
void eachStrategySettlesEveryBalance(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    constexpr EranosSettlementStrategy STRATEGIES[] = {
        ERANOS_SETTLEMENT_STRATEGY_ADAPTIVE,
        ERANOS_SETTLEMENT_STRATEGY_MINIMUM_TRANSFERS,
        ERANOS_SETTLEMENT_STRATEGY_GREEDY,
        ERANOS_SETTLEMENT_STRATEGY_DIRECT,
    };

    for (size_t index = 0U; sizeof STRATEGIES / sizeof STRATEGIES[0] > index; ++index) {
        // The fixture's two balances are well within the adaptive strategy's limit, so it settles them exactly.
        EranosSettlementStrategy const computedBy =
            ERANOS_SETTLEMENT_STRATEGY_ADAPTIVE == STRATEGIES[index] ? ERANOS_SETTLEMENT_STRATEGY_MINIMUM_TRANSFERS : STRATEGIES[index];
        EranosSettlementPlan *settlement = nullptr;
        checkSucceeded(check, eranosExpenseGroupSettlement(flat.group, STRATEGIES[index], &settlement), "a settlement");

        EranosPaymentList *const payments = eranosSettlementPlanPayments(settlement);
        EranosPayment *const payment = eranosPaymentListGet(payments, 0U);

        checkThat(check,
                  eranosSettlementPlanStrategy(settlement) == computedBy && 1U == eranosPaymentListLength(payments) &&
                      !eranosPaymentListIsEmpty(payments) && nullptr == eranosPaymentListGet(payments, 1U),
                  "one payment, by the strategy whose plan it is");

        eranosPaymentSender(payment, text);
        checkThat(check, isText(text, eranosTextData(flat.bob)), "from Bob");

        eranosPaymentReceiver(payment, text);
        checkThat(check, isText(text, eranosTextData(flat.ana)) && isAmount(eranosPaymentAmount(payment), 500, "EUR"), "to Ana, of 5.00 EUR");

        eranosPaymentDestroy(payment);
        eranosPaymentListDestroy(payments);
        eranosSettlementPlanDestroy(settlement);
    }

    EranosSettlementPlan *plan = nullptr;
    checkSucceeded(check, eranosExpenseGroupSettlement(flat.group, ERANOS_SETTLEMENT_STRATEGY_GREEDY, &plan), "the greedy plan");

    EranosPaymentList *const planned = eranosSettlementPlanPayments(plan);
    EranosPayment *const payment = eranosPaymentListGet(planned, 0U);
    EranosTransfer *const repayment = eranosTransferCreateFromPayment(payment, DAY);

    eranosTransferSender(repayment, text);
    checkThat(check, isText(text, eranosTextData(flat.bob)), "a transfer from the payment's sender");

    eranosTransferReceiver(repayment, text);
    EranosCost *const cost = eranosTransferCost(repayment);
    EranosCalendarDate const paid = eranosTransferDate(repayment);

    checkThat(check,
              isText(text, eranosTextData(flat.ana)) && ERANOS_COST_KIND_LOCAL == eranosCostKind(cost) &&
                  isAmount(eranosCostAmount(cost), 500, "EUR") && DAY.year == paid.year && DAY.month == paid.month && DAY.day == paid.day,
              "to its receiver, of its amount, on the day given");

    eranosTransferId(repayment, text);
    EranosTransfer *named = nullptr;
    checkSucceeded(check, eranosTransferCreateFromPaymentWithId(eranosTextData(text), payment, DAY, &named), "the transfer under an identifier");

    EranosText *const id = eranosTextCreate();
    eranosTransferId(named, id);
    checkThat(check, isText(id, eranosTextData(text)), "keeps it");

    EranosTransfer *refused = nullptr;
    checkThat(check,
              isKind(eranosTransferCreateFromPaymentWithId("\xff", payment, DAY, &refused), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == refused,
              "a transfer's identifier is text");

    eranosTextDestroy(id);
    eranosTransferDestroy(named);
    eranosCostDestroy(cost);
    eranosTransferDestroy(repayment);
    eranosPaymentDestroy(payment);
    eranosPaymentListDestroy(planned);
    eranosSettlementPlanDestroy(plan);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// How many neighbours share the street party, each with a balance of their own: two to that power does not fit a 64-bit size,
/// so the exact solver refuses the plan before it asks for memory.
static constexpr size_t NEIGHBOURS = 64U;

/// A plan whose exact solver's table did not fit in memory would end the program or stall it; the exact strategy refuses it,
/// naming how many balances it holds, and the other strategies settle the same balances.
void anExactPlanTooLargeToComputeIsRefused(Check *const check) {
    EranosNewExpenseGroup *details = nullptr;
    checkSucceeded(check, eranosNewExpenseGroupCreate("Street party", "EUR", &details), "the group's details");

    EranosExpenseGroup *group = nullptr;
    checkSucceeded(check, eranosExpenseGroupCreate(details, &group), "the group");

    EranosText *neighbours[NEIGHBOURS] = {};
    EranosTextList *const everyone = eranosTextListCreate();

    for (size_t index = 0U; NEIGHBOURS > index; ++index) {
        char name[32] = {};
        (void)snprintf(name, sizeof name, "Neighbour %zu", index + 1U);
        neighbours[index] = memberIn(group, name);
        checkSucceeded(check, eranosTextListPush(everyone, eranosTextData(neighbours[index])), "a neighbour");
    }

    EranosMoney *const amount = euros((int64_t)NEIGHBOURS * 100);
    EranosCost *const cost = eranosCostCreateLocal(amount);
    EranosSplit *const payers = equally(eranosTextData(neighbours[0]), nullptr);
    EranosSplit *const shares = eranosSplitCreateEqual(everyone);
    EranosExpenseSplit *const split = eranosExpenseSplitCreateWhole(shares);

    EranosExpense *expense = nullptr;
    checkSucceeded(check, eranosExpenseCreate("Food", cost, payers, split, DAY, &expense), "the food, which the first neighbour paid");

    EranosText *const id = eranosTextCreate();
    checkSucceeded(check, eranosExpenseGroupAddExpense(group, expense, id), "shared by every neighbour");

    EranosSettlementPlan *settlement = nullptr;
    EranosError *const refused = eranosExpenseGroupSettlement(group, ERANOS_SETTLEMENT_STRATEGY_MINIMUM_TRANSFERS, &settlement);

    int64_t balances = 0;
    checkThat(check,
              holdsFailure(refused, ERANOS_ERROR_KIND_SETTLEMENT, ERANOS_FAILURE_SETTLEMENT_OUT_OF_MEMORY) &&
                  eranosErrorBalances(refused, &balances) && NEIGHBOURS == balances && nullptr == settlement,
              "the exact plan is refused, naming its balances");
    eranosErrorDestroy(refused);
    checkSucceeded(check, eranosExpenseGroupSettlement(group, ERANOS_SETTLEMENT_STRATEGY_GREEDY, &settlement), "a greedy plan");

    EranosPaymentList *const payments = nullptr == settlement ? nullptr : eranosSettlementPlanPayments(settlement);
    checkThat(check, nullptr != payments && NEIGHBOURS - 1U == eranosPaymentListLength(payments), "one payment from each neighbour who owes");
    eranosPaymentListDestroy(payments);
    eranosSettlementPlanDestroy(settlement);
    eranosTextDestroy(id);
    eranosExpenseDestroy(expense);
    eranosExpenseSplitDestroy(split);
    eranosSplitDestroy(shares);
    eranosSplitDestroy(payers);
    eranosCostDestroy(cost);
    eranosMoneyDestroy(amount);
    eranosTextListDestroy(everyone);

    for (size_t index = 0U; NEIGHBOURS > index; ++index) {
        eranosTextDestroy(neighbours[index]);
    }

    eranosExpenseGroupDestroy(group);
    eranosNewExpenseGroupDestroy(details);
}

/// A change of currency that left an entry unconverted, or took a rate it was not given, would mix currencies in the totals.
void aChangeOfCurrencyConvertsEveryEntry(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();

    EranosCurrencyRate *rate = nullptr;
    checkSucceeded(check, eranosCurrencyRateCreate("USD", "4", &rate), "a rate into the new currency");
    checkSucceeded(check, eranosCurrencyRateSetCurrency(rate, "EUR"), "its currency is set");
    checkSucceeded(check, eranosCurrencyRateSetRate(rate, "5"), "and its rate");

    eranosCurrencyRateCurrency(rate, text);
    checkThat(check, isText(text, "EUR"), "the currency as set");

    eranosCurrencyRateRate(rate, text);
    checkThat(check, isText(text, "5"), "the rate as set");
    checkThat(check,
              isKind(eranosCurrencyRateSetCurrency(rate, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) &&
                  isKind(eranosCurrencyRateSetRate(rate, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT),
              "its fields are text");

    EranosCurrencyRate *none = nullptr;
    checkThat(check, isKind(eranosCurrencyRateCreate("\xff", "5", &none), ERANOS_ERROR_KIND_INVALID_TEXT), "a currency's code is text");
    checkThat(check, isKind(eranosCurrencyRateCreate("EUR", "\xff", &none), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == none, "and so is its rate");

    EranosCurrencyRateList *const empty = eranosCurrencyRateListCreate();
    EranosError *const missing = eranosExpenseGroupChangeCurrency(flat.group, "RON", empty);

    checkThat(check,
              holdsFailure(missing, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_MISSING_EXCHANGE_RATE) &&
                  isCurrency(eranosErrorCurrency(missing), "EUR"),
              "the euro needs a rate");
    eranosErrorDestroy(missing);

    EranosCurrencyRateList *const rates = eranosCurrencyRateListCreate();
    checkThat(check, eranosCurrencyRateListIsEmpty(rates), "an empty list of rates");

    eranosCurrencyRateListPush(rates, rate);
    EranosCurrencyRate *const first = eranosCurrencyRateListGet(rates, 0U);
    checkThat(check, 1U == eranosCurrencyRateListLength(rates) && nullptr != first && nullptr == eranosCurrencyRateListGet(rates, 1U), "one rate");
    checkSucceeded(check, eranosExpenseGroupChangeCurrency(flat.group, "RON", rates), "the change");
    checkThat(check, isCurrency(eranosExpenseGroupCurrency(flat.group), "RON"), "is the new one");

    eranosCurrencyRateDestroy(first);
    eranosCurrencyRateListDestroy(rates);
    eranosCurrencyRateListDestroy(empty);
    eranosCurrencyRateDestroy(rate);
    eranosTextDestroy(text);
    flatDestroy(flat);
}

/// A saved group that loaded otherwise than it was saved would lose entries between two runs of an app.
void aSavedGroupLoadsAsItWasSaved(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const json = eranosTextCreate();
    EranosText *const again = eranosTextCreate();

    eranosExpenseGroupSave(flat.group, json);
    EranosExpenseGroup *loaded = nullptr;
    checkSucceeded(check, eranosExpenseGroupLoad(eranosTextData(json), &loaded), "and loads");

    eranosExpenseGroupSave(loaded, again);
    checkThat(check, isText(again, eranosTextData(json)), "to the same text");

    EranosExpenseGroup *broken = nullptr;
    EranosError *const error = eranosExpenseGroupLoad("{", &broken);
    int64_t line = 0;
    int64_t column = 0;

    checkThat(check, isKind(eranosExpenseGroupLoad("{", &broken), ERANOS_ERROR_KIND_INVALID_JSON) && nullptr == broken,
              "text that is not a saved group");
    checkThat(check, eranosErrorLine(error, &line) && 1 == line && eranosErrorColumn(error, &column) && 1 == column, "where it stops being one");

    eranosErrorDestroy(error);
    eranosExpenseGroupDestroy(loaded);
    eranosTextDestroy(again);
    eranosTextDestroy(json);
    flatDestroy(flat);
}

/// An error that lost what it holds would leave an app unable to say which entry, amount, or category the library refused.
void everyErrorHoldsWhatItsFailureHolds(Check *const check) {
    Flat const flat = flatOf();
    EranosText *const text = eranosTextCreate();
    EranosMember *removed = nullptr;
    EranosError *const inUse = eranosExpenseGroupRemoveMember(flat.group, eranosTextData(flat.ana), &removed);

    checkThat(check, holdsFailure(inUse, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_MEMBER_IN_USE) && nullptr == removed,
              "Ana paid and was paid");
    checkThat(check, eranosErrorMember(inUse, text) && isText(text, eranosTextData(flat.ana)), "the error names her");
    checkThat(check, listsMembers(eranosErrorExpenses(inUse), eranosTextData(flat.dinner), nullptr), "the expense that names her");
    checkThat(check, listsMembers(eranosErrorTransfers(inUse), eranosTextData(flat.repayment), nullptr), "the transfer that names her");

    int64_t number = 0;
    EranosIbanReason reason = ERANOS_IBAN_REASON_INVALID_FORMAT;
    checkThat(check,
              nullptr == eranosErrorActual(inUse) && nullptr == eranosErrorExpectedAmount(inUse) && !eranosErrorAllowed(inUse, &number) &&
                  !eranosErrorBalances(inUse, &number) && !eranosErrorCategory(inUse, text) && !eranosErrorColumn(inUse, &number) &&
                  nullptr == eranosErrorCurrency(inUse) && !eranosErrorExisting(inUse, text) && nullptr == eranosErrorExpectedCurrency(inUse) &&
                  !eranosErrorExpectedLength(inUse, &number) && !eranosErrorExpense(inUse, text) && !eranosErrorFormat(inUse, &number) &&
                  nullptr == eranosErrorFoundCurrency(inUse) && !eranosErrorFoundLength(inUse, &number) && nullptr == eranosErrorLeft(inUse) &&
                  !eranosErrorLine(inUse, &number) && !eranosErrorReason(inUse, &reason) && nullptr == eranosErrorRight(inUse) &&
                  !eranosErrorTotalBasisPoints(inUse, &number) && !eranosErrorTransfer(inUse, text),
              "and holds nothing else");
    eranosErrorDestroy(inUse);

    EranosMoney *const thirty = euros(3'000);
    EranosCost *const cost = eranosCostCreateLocal(thirty);
    EranosSplit *const payers = equally(eranosTextData(flat.ana), nullptr);
    EranosMoney *const ten = euros(1'000);

    EranosMemberAmount *amount = nullptr;
    eranosErrorDestroy(eranosMemberAmountCreate(eranosTextData(flat.ana), ten, &amount));

    EranosMemberAmountList *const amounts = eranosMemberAmountListCreate();
    eranosMemberAmountListPush(amounts, amount);

    EranosSplit *const uneven = eranosSplitCreateAmounts(amounts);
    EranosExpenseSplit *const split = eranosExpenseSplitCreateWhole(uneven);

    EranosExpense *expense = nullptr;
    eranosErrorDestroy(eranosExpenseCreate("Uneven", cost, payers, split, DAY, &expense));

    EranosError *const unbalanced = eranosExpenseGroupAddExpense(flat.group, expense, text);
    checkThat(check,
              holdsFailure(unbalanced, ERANOS_ERROR_KIND_EXPENSE, ERANOS_FAILURE_EXPENSE_AMOUNTS_DO_NOT_ADD_UP) &&
                  isAmount(eranosErrorActual(unbalanced), 1'000, "EUR") && isAmount(eranosErrorExpectedAmount(unbalanced), 3'000, "EUR"),
              "the amounts and what they should add up to");
    eranosErrorDestroy(unbalanced);

    EranosMoney *const lei = amountOf(3'000, "RON");
    eranosMemberAmountSetAmount(amount, lei);

    EranosMemberAmountList *const foreignAmounts = eranosMemberAmountListCreate();
    eranosMemberAmountListPush(foreignAmounts, amount);

    EranosSplit *const foreign = eranosSplitCreateAmounts(foreignAmounts);
    EranosExpenseSplit *const foreignSplit = eranosExpenseSplitCreateWhole(foreign);

    eranosExpenseSetSplit(expense, foreignSplit);
    EranosError *const currencies = eranosExpenseGroupAddExpense(flat.group, expense, text);
    checkThat(check,
              holdsFailure(currencies, ERANOS_ERROR_KIND_EXPENSE, ERANOS_FAILURE_EXPENSE_CURRENCY_MISMATCH) &&
                  isCurrency(eranosErrorExpectedCurrency(currencies), "EUR") && isCurrency(eranosErrorFoundCurrency(currencies), "RON"),
              "the expense's currency and the share's");
    eranosErrorDestroy(currencies);

    EranosMemberPercentage *half = nullptr;
    eranosErrorDestroy(eranosMemberPercentageCreate(eranosTextData(flat.ana), 5'000, &half));

    EranosMemberPercentageList *const halves = eranosMemberPercentageListCreate();
    eranosMemberPercentageListPush(halves, half);

    EranosSplit *const byHalves = eranosSplitCreatePercentages(halves);
    EranosExpenseSplit *const halvesSplit = eranosExpenseSplitCreateWhole(byHalves);

    eranosExpenseSetSplit(expense, halvesSplit);
    EranosError *const percentages = eranosExpenseGroupAddExpense(flat.group, expense, text);
    checkThat(check,
              holdsFailure(percentages, ERANOS_ERROR_KIND_EXPENSE, ERANOS_FAILURE_EXPENSE_PERCENTAGES_DO_NOT_ADD_UP) &&
                  eranosErrorTotalBasisPoints(percentages, &number) && 5'000 == number,
              "what the percentages add up to");
    eranosErrorDestroy(percentages);

    EranosCategory *duplicate = nullptr;
    eranosErrorDestroy(eranosCategoryCreate("food", &duplicate));

    EranosError *const name = eranosExpenseGroupAddCategory(flat.group, duplicate, text);
    checkThat(check,
              holdsFailure(name, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_DUPLICATE_CATEGORY_NAME) &&
                  eranosErrorExisting(name, text) && isText(text, eranosTextData(flat.food)),
              "the category that has the name");
    eranosErrorDestroy(name);

    EranosExpense *const taxi = expenseOf("Taxi", eranosTextData(flat.ana), eranosTextData(flat.ana), nullptr);
    eranosErrorDestroy(eranosExpenseSetCategory(taxi, "0199a000-0000-7000-8000-00000000ffff"));

    EranosError *const category = eranosExpenseGroupAddExpense(flat.group, taxi, text);
    checkThat(check,
              holdsFailure(category, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_CATEGORY) &&
                  eranosErrorCategory(category, text) && isText(text, "0199a000-0000-7000-8000-00000000ffff"),
              "the unknown category");
    eranosErrorDestroy(category);

    EranosExpense *noExpense = nullptr;
    EranosError *const unknownExpense = eranosExpenseGroupRemoveExpense(flat.group, "0199a000-0000-7000-8000-00000000ffff", &noExpense);

    checkThat(check,
              holdsFailure(unknownExpense, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_EXPENSE) &&
                  eranosErrorExpense(unknownExpense, text),
              "the unknown expense");
    eranosErrorDestroy(unknownExpense);

    EranosTransfer *noTransfer = nullptr;
    EranosError *const unknownTransfer = eranosExpenseGroupRemoveTransfer(flat.group, "0199a000-0000-7000-8000-00000000ffff", &noTransfer);

    checkThat(check,
              holdsFailure(unknownTransfer, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNKNOWN_TRANSFER) &&
                  eranosErrorTransfer(unknownTransfer, text),
              "the unknown transfer");
    eranosErrorDestroy(unknownTransfer);

    EranosText *const json = eranosTextCreate();
    eranosExpenseGroupSave(flat.group, json);

    char tampered[8192] = {};
    char const *const format = strstr(eranosTextData(json), "\"format\": 4");
    int const before = nullptr == format ? 0 : (int)(format - eranosTextData(json)) + (int)strlen("\"format\": ");

    (void)snprintf(tampered, sizeof tampered, "%.*s5%s", before, eranosTextData(json), eranosTextData(json) + before + 1);
    EranosExpenseGroup *newer = nullptr;
    EranosError *const unsupported = eranosExpenseGroupLoad(tampered, &newer);

    checkThat(check,
              holdsFailure(unsupported, ERANOS_ERROR_KIND_EXPENSE_GROUP, ERANOS_FAILURE_EXPENSE_GROUP_UNSUPPORTED_FORMAT) &&
                  eranosErrorFormat(unsupported, &number) && 5 == number,
              "a format this release cannot read");

    eranosErrorMessage(unsupported, text);
    checkThat(check, isText(text, "unsupported group format 5: this version reads format 4"), "the format it reads");
    eranosErrorDestroy(unsupported);
    eranosTextDestroy(json);

    EranosCategory *noCategory = nullptr;
    checkThat(check,
              isFailure(eranosExpenseGroupCategory(flat.group, "a\tb", &noCategory), ERANOS_ERROR_KIND_ID, ERANOS_FAILURE_ID_CONTROL_CHARACTER),
              "text that is no identifier");

    eranosExpenseDestroy(taxi);
    eranosCategoryDestroy(duplicate);
    eranosExpenseSplitDestroy(halvesSplit);
    eranosSplitDestroy(byHalves);
    eranosMemberPercentageListDestroy(halves);
    eranosMemberPercentageDestroy(half);
    eranosExpenseSplitDestroy(foreignSplit);
    eranosSplitDestroy(foreign);
    eranosMemberAmountListDestroy(foreignAmounts);
    eranosMoneyDestroy(lei);
    eranosExpenseDestroy(expense);
    eranosExpenseSplitDestroy(split);
    eranosSplitDestroy(uneven);
    eranosMemberAmountListDestroy(amounts);
    eranosMemberAmountDestroy(amount);
    eranosMoneyDestroy(ten);
    eranosSplitDestroy(payers);
    eranosCostDestroy(cost);
    eranosMoneyDestroy(thirty);
    eranosTextDestroy(text);
    flatDestroy(flat);
}
