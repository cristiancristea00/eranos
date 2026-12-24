// What the tests of several subjects share: the checks that record a claim, the entries and the group they build, and the
// waiter that receives what an asynchronous call reports.

#ifndef SUPPORT_H
#define SUPPORT_H

#include "eranos.h"

#include <pthread.h>
#include <stddef.h>
#include <stdint.h>

/// The claims of one test that failed.
typedef struct Check {
    /// The test's name.
    char const *test;
    /// How many of its claims failed.
    size_t failures;
} Check;

/// Records @p claim as failed unless @p holds.
void checkThat(Check *check, bool holds, char const *claim);

/// Records @p claim as failed when @p error is an error, which it destroys, printing its message.
void checkSucceeded(Check *check, EranosError *error, char const *claim);

/// Whether @p text holds @p expected.
[[nodiscard]] bool isText(EranosText const *text, char const *expected);

/// Whether @p error is of @p kind, and holds no failure within a module; destroys it.
[[nodiscard]] bool isKind(EranosError *error, EranosErrorKind kind);

/// Whether @p error is of @p kind with @p expected; destroys it.
[[nodiscard]] bool isFailure(EranosError *error, EranosErrorKind kind, EranosFailure expected);

/// Whether @p error is of @p kind with @p failure, without destroying it, so that a test reads what it holds.
[[nodiscard]] bool holdsFailure(EranosError const *error, EranosErrorKind kind, EranosFailure expected);

/// The currency of the ISO 4217 code @p code, which the library lists.
[[nodiscard]] EranosCurrency *currencyOf(char const *code);

/// The amount of @p minorUnits minor units of the currency of the ISO 4217 code @p code, which the library lists.
[[nodiscard]] EranosMoney *amountOf(int64_t minorUnits, char const *code);

/// @p cents euro cents.
[[nodiscard]] EranosMoney *euros(int64_t cents);

/// Whether @p currency is the currency of the ISO 4217 code @p code; destroys it.
[[nodiscard]] bool isCurrency(EranosCurrency *currency, char const *code);

/// Whether @p money is @p minorUnits minor units of the currency of the ISO 4217 code @p code; destroys it.
[[nodiscard]] bool isAmount(EranosMoney *money, int64_t minorUnits, char const *code);

/// Whether @p tip is the no-tip rule, 0 % of the amount shared proportionally; destroys it.
[[nodiscard]] bool isNoTip(EranosTipRule *tip);

/// Whether @p expense is in the built-in category, by the identifier eranosIdentifierUncategorised() writes.
[[nodiscard]] bool isUncategorised(EranosExpense const *expense);

/// The split that divides equally among @p first and, unless nullptr, @p second.
[[nodiscard]] EranosSplit *equally(char const *first, char const *second);

/// Whether @p list holds @p first and then, unless nullptr, @p second; destroys it.
[[nodiscard]] bool listsMembers(EranosTextList *list, char const *first, char const *second);

/// Text that is not an identifier, and the failure the library refuses it with.
typedef struct RefusedText {
    /// The failure.
    EranosFailure failure;
    /// The text, as UTF-8 ended by a NUL.
    char const *text;
} RefusedText;

/// The day the tests' entries happen on.
static constexpr EranosCalendarDate DAY = {.year = 2026, .month = 9, .day = 23};

/// An expense of 30.00 EUR, called @p name, that @p payer paid and @p first and @p second share equally.
[[nodiscard]] EranosExpense *expenseOf(char const *name, char const *payer, char const *first, char const *second);

/// A transfer from @p sender to @p receiver of @p cents euro cents.
[[nodiscard]] EranosTransfer *transferOf(char const *sender, char const *receiver, int64_t cents);

/// A group of two, Ana and Bob, with a category, an expense, and a transfer, and the identifiers the group gave them.
typedef struct Flat {
    /// The group.
    EranosExpenseGroup *group;
    /// Ana's identifier.
    EranosText *ana;
    /// Bob's identifier.
    EranosText *bob;
    /// The food category's identifier.
    EranosText *food;
    /// The dinner Ana paid for the two of them, in the food category.
    EranosText *dinner;
    /// The 10.00 EUR Bob paid Ana back.
    EranosText *repayment;
} Flat;

/// Adds a member called @p firstName to @p group, and returns their identifier.
[[nodiscard]] EranosText *memberIn(EranosExpenseGroup *group, char const *firstName);

/// The flat.
[[nodiscard]] Flat flatOf(void);

/// Destroys @p flat.
void flatDestroy(Flat flat);

/// What an asynchronous call reported, and whether it has: its callback runs on another thread, which signals the waiting one.
typedef struct Waiter {
    /// Signalled once the callback ran.
    pthread_cond_t condition;
    /// Whether the callback ran.
    bool done;
    /// Guards every other field.
    pthread_mutex_t mutex;
    /// Whether the call reported an answer.
    bool answered;
    /// The error the call reported, or nullptr.
    EranosError *error;
    /// The answer the call reported, if it reported one.
    bool flag;
    /// The object the call reported, or nullptr.
    void *object;
    /// The text the call reported, or nullptr.
    EranosText *text;
} Waiter;

/// @p waiter, ready for a call.
[[nodiscard]] Waiter *waiting(Waiter *waiter);

/// Marks @p waiter done and wakes its thread.
void finish(Waiter *waiter);

/// Waits for the callback of @p waiter.
void await(Waiter *waiter);

/// Receives whether a member is archived, which @p archived points to until the function returns, or none, when the call failed or found
/// no member.
void receiveFlag(void *context, EranosError *error, bool const *archived);

/// Receives a category.
void receiveCategory(void *context, EranosError *error, EranosCategory *category);

/// Receives an expense.
void receiveExpense(void *context, EranosError *error, EranosExpense *expense);

/// Receives an expense's shares.
void receiveExpenseShares(void *context, EranosError *error, EranosExpenseShares *expenseShares);

/// Receives a member.
void receiveMember(void *context, EranosError *error, EranosMember *member);

/// Receives an amount.
void receiveMoney(void *context, EranosError *error, EranosMoney *money);

/// Receives a transfer.
void receiveTransfer(void *context, EranosError *error, EranosTransfer *transfer);

#endif // SUPPORT_H
