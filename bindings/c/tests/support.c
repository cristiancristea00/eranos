// What the tests of several subjects share: the checks that record a claim, the entries and the group they build, and the
// waiter that receives what an asynchronous call reports.

#include "support.h"

#include "eranos.h"

#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

void checkThat(Check *const check, bool const holds, char const *const claim) {
    if (!holds) {
        (void)fprintf(stderr, "%s: %s\n", check->test, claim);
        ++check->failures;
    }
}

void checkSucceeded(Check *const check, EranosError *const error, char const *const claim) {
    if (nullptr != error) {
        EranosText *const message = eranosTextCreate();
        eranosErrorMessage(error, message);
        (void)fprintf(stderr, "%s: %s: %s\n", check->test, claim, eranosTextData(message));
        eranosTextDestroy(message);
        eranosErrorDestroy(error);
        ++check->failures;
    }
}

bool isText(EranosText const *const text, char const *const expected) { return 0 == strcmp(eranosTextData(text), expected); }

bool isKind(EranosError *const error, EranosErrorKind const kind) {
    if (nullptr == error) {
        return false;
    }

    EranosFailure failure = ERANOS_FAILURE_PAYMENT_ACCOUNT_EMPTY_NAME;
    bool const same = eranosErrorKind(error) == kind && !eranosErrorFailure(error, &failure);

    eranosErrorDestroy(error);

    return same;
}

bool isFailure(EranosError *const error, EranosErrorKind const kind, EranosFailure const expected) {
    if (nullptr == error) {
        return false;
    }

    EranosFailure failure = ERANOS_FAILURE_PAYMENT_ACCOUNT_EMPTY_NAME;
    bool const same = eranosErrorKind(error) == kind && eranosErrorFailure(error, &failure) && failure == expected;

    eranosErrorDestroy(error);

    return same;
}

bool holdsFailure(EranosError const *const error, EranosErrorKind const kind, EranosFailure const expected) {
    EranosFailure failure = ERANOS_FAILURE_PAYMENT_ACCOUNT_EMPTY_NAME;

    return nullptr != error && eranosErrorKind(error) == kind && eranosErrorFailure(error, &failure) && failure == expected;
}

EranosCurrency *currencyOf(char const *const code) {
    EranosCurrency *currency = nullptr;
    eranosErrorDestroy(eranosCurrencyOf(code, &currency));

    return currency;
}

EranosMoney *amountOf(int64_t const minorUnits, char const *const code) {
    EranosCurrency *const currency = currencyOf(code);
    EranosMoney *const money = eranosMoneyCreate(minorUnits, currency);

    eranosCurrencyDestroy(currency);

    return money;
}

EranosMoney *euros(int64_t const cents) { return amountOf(cents, "EUR"); }

bool isCurrency(EranosCurrency *const currency, char const *const code) {
    if (nullptr == currency) {
        return false;
    }

    EranosText *const text = eranosTextCreate();
    eranosCurrencyCode(currency, text);

    bool const same = isText(text, code);
    eranosTextDestroy(text);
    eranosCurrencyDestroy(currency);

    return same;
}

bool isAmount(EranosMoney *const money, int64_t const minorUnits, char const *const code) {
    if (nullptr == money) {
        return false;
    }

    bool const same = eranosMoneyMinorUnits(money) == minorUnits && isCurrency(eranosMoneyCurrency(money), code);
    eranosMoneyDestroy(money);

    return same;
}

bool isNoTip(EranosTipRule *const tip) {
    if (nullptr == tip) {
        return false;
    }

    EranosTipValue *const value = eranosTipRuleValue(tip);
    int32_t basisPoints = -1;
    bool const same = ERANOS_TIP_VALUE_KIND_PERCENTAGE == eranosTipValueKind(value) && eranosTipValueBasisPoints(value, &basisPoints) &&
                      0 == basisPoints && ERANOS_TIP_DISTRIBUTION_PROPORTIONAL == eranosTipRuleDistribution(tip);

    eranosTipValueDestroy(value);
    eranosTipRuleDestroy(tip);

    return same;
}

bool isUncategorised(EranosExpense const *const expense) {
    EranosText *const category = eranosTextCreate();
    EranosText *const uncategorised = eranosTextCreate();

    eranosExpenseCategory(expense, category);
    eranosIdentifierUncategorised(uncategorised);

    bool const same = isText(category, eranosTextData(uncategorised));
    eranosTextDestroy(uncategorised);
    eranosTextDestroy(category);

    return same;
}

/// The list of @p first and, unless nullptr, @p second.
[[nodiscard]] static EranosTextList *membersOf(char const *const first, char const *const second) {
    EranosTextList *const members = eranosTextListCreate();
    eranosErrorDestroy(eranosTextListPush(members, first));

    if (nullptr != second) {
        eranosErrorDestroy(eranosTextListPush(members, second));
    }

    return members;
}

EranosSplit *equally(char const *const first, char const *const second) {
    EranosTextList *const members = membersOf(first, second);
    EranosSplit *const split = eranosSplitCreateEqual(members);

    eranosTextListDestroy(members);

    return split;
}

bool listsMembers(EranosTextList *const list, char const *const first, char const *const second) {
    if (nullptr == list) {
        return false;
    }

    EranosText *const text = eranosTextCreate();
    bool same = eranosTextListLength(list) == (nullptr == second ? 1U : 2U) && eranosTextListGet(list, 0U, text) && isText(text, first);

    if (nullptr != second) {
        same = same && eranosTextListGet(list, 1U, text) && isText(text, second);
    }

    same = same && !eranosTextListGet(list, 2U, text);
    eranosTextDestroy(text);
    eranosTextListDestroy(list);

    return same;
}

// NOLINTNEXTLINE(bugprone-easily-swappable-parameters): the name, the payer, and the members, in the order the expense reads them.
EranosExpense *expenseOf(char const *const name, char const *const payer, char const *const first, char const *const second) {
    EranosMoney *const thirty = euros(3'000);
    EranosCost *const cost = eranosCostCreateLocal(thirty);
    EranosSplit *const payers = equally(payer, nullptr);
    EranosSplit *const shares = equally(first, second);
    EranosExpenseSplit *const split = eranosExpenseSplitCreateWhole(shares);

    EranosExpense *expense = nullptr;
    eranosErrorDestroy(eranosExpenseCreate(name, cost, payers, split, DAY, &expense));
    eranosExpenseSplitDestroy(split);
    eranosSplitDestroy(shares);
    eranosSplitDestroy(payers);
    eranosCostDestroy(cost);
    eranosMoneyDestroy(thirty);

    return expense;
}

EranosTransfer *transferOf(char const *const sender, char const *const receiver, int64_t const cents) {
    EranosMoney *const amount = euros(cents);
    EranosCost *const cost = eranosCostCreateLocal(amount);

    EranosTransfer *transfer = nullptr;
    eranosErrorDestroy(eranosTransferCreate(sender, receiver, cost, DAY, &transfer));
    eranosCostDestroy(cost);
    eranosMoneyDestroy(amount);

    return transfer;
}

EranosText *memberIn(EranosExpenseGroup *const group, char const *const firstName) {
    EranosMember *member = nullptr;
    eranosErrorDestroy(eranosMemberCreate(firstName, &member));

    EranosText *const id = eranosTextCreate();
    eranosErrorDestroy(eranosExpenseGroupAddMember(group, member, id));
    eranosMemberDestroy(member);

    return id;
}

Flat flatOf(void) {
    EranosNewExpenseGroup *details = nullptr;
    eranosErrorDestroy(eranosNewExpenseGroupCreate("Flat", "EUR", &details));
    eranosErrorDestroy(eranosNewExpenseGroupSetNote(details, "Rent"));
    eranosErrorDestroy(eranosNewExpenseGroupSetLanguage(details, "pt-pt"));

    Flat flat = {.group = nullptr};
    eranosErrorDestroy(eranosExpenseGroupCreate(details, &flat.group));
    eranosNewExpenseGroupDestroy(details);
    flat.ana = memberIn(flat.group, "Ana");
    flat.bob = memberIn(flat.group, "Bob");

    EranosCategory *food = nullptr;
    eranosErrorDestroy(eranosCategoryCreate("Food", &food));
    flat.food = eranosTextCreate();
    eranosErrorDestroy(eranosExpenseGroupAddCategory(flat.group, food, flat.food));
    eranosCategoryDestroy(food);

    EranosExpense *const dinner = expenseOf("Dinner", eranosTextData(flat.ana), eranosTextData(flat.ana), eranosTextData(flat.bob));
    eranosErrorDestroy(eranosExpenseSetCategory(dinner, eranosTextData(flat.food)));
    flat.dinner = eranosTextCreate();
    eranosErrorDestroy(eranosExpenseGroupAddExpense(flat.group, dinner, flat.dinner));
    eranosExpenseDestroy(dinner);

    EranosTransfer *const repayment = transferOf(eranosTextData(flat.bob), eranosTextData(flat.ana), 1'000);
    flat.repayment = eranosTextCreate();
    eranosErrorDestroy(eranosExpenseGroupAddTransfer(flat.group, repayment, flat.repayment));
    eranosTransferDestroy(repayment);

    return flat;
}

void flatDestroy(Flat const flat) {
    eranosTextDestroy(flat.repayment);
    eranosTextDestroy(flat.dinner);
    eranosTextDestroy(flat.food);
    eranosTextDestroy(flat.bob);
    eranosTextDestroy(flat.ana);
    eranosExpenseGroupDestroy(flat.group);
}

Waiter *waiting(Waiter *const waiter) {
    (void)pthread_cond_init(&waiter->condition, nullptr);
    waiter->done = false;
    (void)pthread_mutex_init(&waiter->mutex, nullptr);
    waiter->answered = false;
    waiter->error = nullptr;
    waiter->flag = false;
    waiter->object = nullptr;
    waiter->text = nullptr;

    return waiter;
}

void finish(Waiter *const waiter) {
    (void)pthread_mutex_lock(&waiter->mutex);
    waiter->done = true;
    (void)pthread_cond_signal(&waiter->condition);
    (void)pthread_mutex_unlock(&waiter->mutex);
}

void await(Waiter *const waiter) {
    (void)pthread_mutex_lock(&waiter->mutex);

    while (!waiter->done) {
        (void)pthread_cond_wait(&waiter->condition, &waiter->mutex);
    }

    (void)pthread_mutex_unlock(&waiter->mutex);
    (void)pthread_cond_destroy(&waiter->condition);
    (void)pthread_mutex_destroy(&waiter->mutex);
}

void receiveFlag(void *const context, EranosError *const error, bool const *const archived) {
    Waiter *const waiter = context;
    waiter->answered = nullptr != archived;
    waiter->error = error;

    if (nullptr != archived) {
        waiter->flag = *archived;
    }

    finish(waiter);
}

void receiveCategory(void *const context, EranosError *const error, EranosCategory *const category) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = category;
    finish(waiter);
}

void receiveExpense(void *const context, EranosError *const error, EranosExpense *const expense) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = expense;
    finish(waiter);
}

void receiveExpenseShares(void *const context, EranosError *const error, EranosExpenseShares *const expenseShares) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = expenseShares;
    finish(waiter);
}

void receiveMember(void *const context, EranosError *const error, EranosMember *const member) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = member;
    finish(waiter);
}

void receiveMoney(void *const context, EranosError *const error, EranosMoney *const money) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = money;
    finish(waiter);
}

void receiveTransfer(void *const context, EranosError *const error, EranosTransfer *const transfer) {
    Waiter *const waiter = context;
    waiter->error = error;
    waiter->object = transfer;
    finish(waiter);
}
