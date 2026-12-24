/// @file eranos/expense.hpp
/// Expenses: what was bought, what it cost, who paid, and how it divides, with their costs, items, discounts, and tips.
///
/// A part of eranos.hpp, which includes every part and then the conversions their functions call: include eranos.hpp.

#ifndef ERANOS_EXPENSE_HPP
#define ERANOS_EXPENSE_HPP

// IWYU pragma: private, include "eranos.hpp"

#include "eranos/calendar.hpp"
#include "eranos/detail/declarations.hpp"
#include "eranos/error.hpp"
#include "eranos/identifiers.hpp"
#include "eranos/money.hpp"
#include "eranos/ratios.hpp"
#include "eranos/split.hpp"

#include <cstdint>
#include <expected>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <variant>
#include <vector>

namespace eranos {

namespace detail {

[[nodiscard]] inline Expense fromDetail(EranosExpense const &value) noexcept;

} // namespace detail

/// How a tip is shared among the participants.
enum class TipDistribution : std::uint8_t {
    /// In proportion to each participant's share of the amount.
    PROPORTIONAL,
    /// The same for every participant with a share of the amount above zero.
    EQUAL,
};

/// What a discount is taken off.
enum class DiscountScope : std::uint8_t {
    /// The line total, the unit price times the quantity.
    LINE,
    /// The price of each unit, before it is multiplied by the quantity.
    UNIT,
};

/// A percentage of what the discount reduces, at most 100 %.
struct PercentageDiscountValue final {
  public:
    /// The percentage, in basis points: 1 000 for 10 %.
    Percentage percentage{};

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(PercentageDiscountValue const &left, PercentageDiscountValue const &right) noexcept = default;
};

/// A fixed amount in the item's currency, at most what the discount reduces.
struct FixedDiscountValue final {
  public:
    /// The amount.
    Money amount;

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(FixedDiscountValue const &left, FixedDiscountValue const &right) noexcept = default;
};

/// How a discount is expressed. One of its alternatives: PercentageDiscountValue, FixedDiscountValue.
using DiscountValue = std::variant<PercentageDiscountValue, FixedDiscountValue>;

/// A discount off a line of an itemised bill.
struct Discount final {
  public:
    /// The record of its fields; the scope starts at the line, DiscountScope::LINE, unless it is given another.
    ///
    /// @param value How the discount is expressed.
    /// @param scope What the discount is taken off.
    inline constexpr explicit Discount(DiscountValue value, DiscountScope const scope = DiscountScope::LINE) noexcept
        : value{std::move(value)}, scope{scope} {}

    /// How the discount is expressed.
    DiscountValue value;

    /// What the discount is taken off: the line, DiscountScope::LINE, until it is given another.
    DiscountScope scope{DiscountScope::LINE};

    /// Whether every field of two records is equal.
    ///
    /// @param left A record
    /// @param right Another record
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(Discount const &left, Discount const &right) noexcept = default;
};

/// A line of an itemised bill: `quantity` units of `name` at `unitPrice`, which `split` divides.
struct ExpenseItem final {
  public:
    /// The record of its required fields; the others start absent, empty, or at their default.
    ///
    /// @param name What was bought.
    /// @param unitPrice The price of one unit, in the expense's currency.
    /// @param split How the line's total divides.
    inline constexpr ExpenseItem(std::string name, Money unitPrice, Split split) noexcept
        : name{std::move(name)}, unitPrice{std::move(unitPrice)}, split{std::move(split)} {}

    /// What was bought.
    std::string name;

    /// The price of one unit, in the expense's currency.
    Money unitPrice;

    /// How the line's total divides.
    Split split;

    /// How many units: one, Quantity{}, until it is given another.
    Quantity quantity{};

    /// The discount off the line or off each unit: none, for a line at full price, until it is given one.
    std::optional<Discount> discount{std::nullopt};

    /// Whether every field of two records is equal.
    ///
    /// @param left A record
    /// @param right Another record
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(ExpenseItem const &left, ExpenseItem const &right) noexcept = default;
};

/// A percentage of the expense's amount.
struct PercentageTipValue final {
  public:
    /// The tip's share of the amount, in basis points.
    Percentage percentage{};

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(PercentageTipValue const &left, PercentageTipValue const &right) noexcept = default;
};

/// A fixed amount in the expense's currency.
struct FixedTipValue final {
  public:
    /// The tip.
    Money amount;

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(FixedTipValue const &left, FixedTipValue const &right) noexcept = default;
};

/// How a tip is expressed. One of its alternatives: PercentageTipValue, FixedTipValue.
using TipValue = std::variant<PercentageTipValue, FixedTipValue>;

/// A tip on top of an expense's amount.
struct TipRule final {
  public:
    /// The record of its fields; the distribution starts in proportion to each share, TipDistribution::PROPORTIONAL, unless it is given another.
    ///
    /// @param value How the tip is expressed.
    /// @param distribution How the tip is shared among the participants.
    inline constexpr explicit TipRule(TipValue value, TipDistribution const distribution = TipDistribution::PROPORTIONAL) noexcept
        : value{std::move(value)}, distribution{distribution} {}

    /// The no-tip rule, which an expense without a tip has: 0 % of the amount, shared proportionally.
    ///
    /// @return The rule
    [[nodiscard]] static inline constexpr TipRule none() noexcept {
        // The library's rule, written out so that the function is constexpr; a test holds the two equal.
        return TipRule(PercentageTipValue{Percentage{0}}, TipDistribution::PROPORTIONAL);
    }

    /// How the tip is expressed.
    TipValue value;

    /// How the tip is shared among the participants.
    TipDistribution distribution{TipDistribution::PROPORTIONAL};

    /// Whether every field of two records is equal.
    ///
    /// @param left A record
    /// @param right Another record
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(TipRule const &left, TipRule const &right) noexcept = default;
};

/// An amount in the group currency.
struct LocalCost final {
  public:
    /// The amount.
    Money amount;

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(LocalCost const &left, LocalCost const &right) noexcept = default;
};

/// An amount in another currency than the group's, converted at `rate`.
struct ConvertedCost final {
  public:
    /// The amount, in its own currency.
    Money amount;
    /// The rate into the group currency, as a decimal.
    ExchangeRate rate;

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(ConvertedCost const &left, ConvertedCost const &right) noexcept = default;
};

/// What an entry cost: an amount in the group currency, or one in another, converted at a rate. One of its alternatives: LocalCost, ConvertedCost.
using Cost = std::variant<LocalCost, ConvertedCost>;

/// The whole amount is divided by one split.
struct WholeExpenseSplit final {
  public:
    /// How the amount divides.
    Split split;

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(WholeExpenseSplit const &left, WholeExpenseSplit const &right) noexcept = default;
};

/// Every line is divided by its own split; the lines add up to the amount.
struct ItemisedExpenseSplit final {
  public:
    /// The lines of the bill.
    std::vector<ExpenseItem> items;

    /// Whether every field of two alternatives is equal.
    ///
    /// @param left An alternative
    /// @param right Another alternative
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(ItemisedExpenseSplit const &left, ItemisedExpenseSplit const &right) noexcept = default;
};

/// How an expense's amount is shared. One of its alternatives: WholeExpenseSplit, ItemisedExpenseSplit.
using ExpenseSplit = std::variant<WholeExpenseSplit, ItemisedExpenseSplit>;

/// An expense: what was bought, what it cost, who paid, and how it divides.
struct Expense final {
  public:
    /// The record of its required fields under the identifier @p id, such as the key an app's own store gives it; the others start absent, empty,
    /// or at their default: the tip at TipRule::none() and the category at CategoryId::uncategorised().
    /// Expense(std::string, Cost, Split, ExpenseSplit, CalendarDate) generates the identifier instead.
    ///
    /// @param id The identifier, which the app gives: its own, or one ExpenseId::generate() makes.
    /// @param name What was bought.
    /// @param cost What it cost.
    /// @param payers Who paid the total, amount and tip, and how much each.
    /// @param split How the amount is shared.
    /// @param date The day it was bought.
    inline constexpr Expense(ExpenseId id, std::string name, Cost cost, Split payers, ExpenseSplit split, CalendarDate const date) noexcept
        : id{std::move(id)}, name{std::move(name)}, cost{std::move(cost)}, payers{std::move(payers)}, split{std::move(split)}, date{date} {}

    /// The record of its required fields under an identifier generated when it is called, which
    /// Expense(ExpenseId, std::string, Cost, Split, ExpenseSplit, CalendarDate) takes instead; the others start absent, empty, or at their default:
    /// the tip at TipRule::none() and the category at CategoryId::uncategorised().
    ///
    /// @param name What was bought.
    /// @param cost What it cost.
    /// @param payers Who paid the total, amount and tip, and how much each.
    /// @param split How the amount is shared.
    /// @param date The day it was bought.
    inline Expense(std::string name, Cost cost, Split payers, ExpenseSplit split, CalendarDate const date) noexcept
        : Expense(ExpenseId::generate(), std::move(name), std::move(cost), std::move(payers), std::move(split), date) {}

    /// The identifier, which the app gives: its own, or one ExpenseId::generate() makes.
    ExpenseId id;

    /// What was bought.
    std::string name;

    /// What it cost.
    Cost cost;

    /// Who paid the total, amount and tip, and how much each.
    Split payers;

    /// How the amount is shared.
    ExpenseSplit split;

    /// The day it was bought.
    CalendarDate date;

    /// The tip on top of the amount: TipRule::none() for an expense without one.
    TipRule tip{TipRule::none()};

    /// The time of day it was bought.
    std::optional<TimeOfDay> time{std::nullopt};

    /// The category's identifier: the built-in one's, CategoryId::uncategorised(), until it is given another.
    CategoryId category{CategoryId::uncategorised()};

    /// A note on it.
    std::optional<std::string> note{std::nullopt};

    /// Whether every field of two records is equal.
    ///
    /// @param left A record
    /// @param right Another record
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(Expense const &left, Expense const &right) noexcept = default;

  private:
    friend Expense detail::fromDetail(detail::EranosExpense const &value) noexcept;

    /// The record of its required fields with its tip and its category, for the conversion from the library's record, which holds both. Without it,
    /// each expense read would allocate the text of the built-in category's identifier, which is too long for a string to hold in place, only to
    /// replace it.
    inline constexpr Expense(ExpenseId id, std::string name, Cost cost, Split payers, ExpenseSplit split, CalendarDate const date, TipRule tip,
                             CategoryId category) noexcept
        : id{std::move(id)}, name{std::move(name)}, cost{std::move(cost)}, payers{std::move(payers)}, split{std::move(split)}, date{date},
          tip{std::move(tip)}, category{std::move(category)} {}
};

/// The line total of an item before its discount: its unit price times its quantity, rounded half away from zero to the currency's minor unit, as
/// the library computes it; zero when the product is below half a minor unit.
///
/// @param item The item
/// @return The line total before the discount, or an error as for lineTotal()
[[nodiscard]] std::expected<Money, Error> lineTotalBeforeDiscount(ExpenseItem const &item) noexcept;

/// What the discount of an item takes off its line, as the library computes it: the line total before the discount minus the line total, zero
/// without a discount.
///
/// @param item The item
/// @return The discount's amount, or an error as for lineTotal()
[[nodiscard]] std::expected<Money, Error> discountAmount(ExpenseItem const &item) noexcept;

/// The line total of an item: its unit price times its quantity, rounded half away from zero to the currency's minor unit, less its discount, as
/// the library computes it; zero for a free line, whose product is below half a minor unit or whose discount takes the whole price.
///
/// @param item The item
/// @return The line total, or an error of the kind ErrorKind::MONEY for a quantity that is not positive or a percentage discount below zero, of the
///   kind ErrorKind::EXPENSE for an item the library refuses, a discount the line cannot take, a split that does not divide the line total, or a line
///   total out of range among them, and of the kind ErrorKind::ID for an identifier that is not one
[[nodiscard]] std::expected<Money, Error> lineTotal(ExpenseItem const &item) noexcept;

/// The tip of an expense in its currency, zero without one.
///
/// @param expense The expense
/// @return The tip, or an error of the kind ErrorKind::EXPENSE for a tip the expense cannot have
[[nodiscard]] std::expected<Money, Error> tipAmount(Expense const &expense) noexcept;

/// The amount of an expense with its tip, what its payers paid.
///
/// @param expense The expense
/// @return The total, or an error of the kind ErrorKind::EXPENSE for a tip the expense cannot have
[[nodiscard]] std::expected<Money, Error> total(Expense const &expense) noexcept;

/// Every member an expense names, payers and participants, each once and in the order of their identifiers.
///
/// @param expense The expense
/// @return The members, or an error of the kind ErrorKind::ID for an identifier that is not one
[[nodiscard]] std::expected<std::vector<MemberId>, Error> members(Expense const &expense) noexcept;

/// Every member who shares the cost of a split, each once and in the order of their identifiers.
///
/// @param split The split
/// @return The members, or an error of the kind ErrorKind::ID for an identifier that is not one, and the library's refusal of an item that does
///   not build
[[nodiscard]] std::expected<std::vector<MemberId>, Error> participants(ExpenseSplit const &split) noexcept;

namespace detail {

[[nodiscard]] inline ExpenseItem fromDetail(EranosExpenseItem const &value) noexcept;
[[nodiscard]] inline std::expected<std::unique_ptr<EranosExpenseItem>, Error> toDetail(ExpenseItem const &value) noexcept;
[[nodiscard]] inline Discount fromDetail(EranosDiscount const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosDiscount> toDetail(Discount const &value) noexcept;
[[nodiscard]] inline DiscountValue fromDetail(EranosDiscountValue const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosDiscountValue> toDetail(PercentageDiscountValue const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosDiscountValue> toDetail(FixedDiscountValue const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosDiscountValue> toDetail(DiscountValue const &value) noexcept;
[[nodiscard]] inline TipValue fromDetail(EranosTipValue const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosTipValue> toDetail(PercentageTipValue const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosTipValue> toDetail(FixedTipValue const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosTipValue> toDetail(TipValue const &value) noexcept;
[[nodiscard]] inline TipRule fromDetail(EranosTipRule const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosTipRule> toDetail(TipRule const &value) noexcept;
[[nodiscard]] inline Cost fromDetail(EranosCost const &value) noexcept;
[[nodiscard]] inline constexpr CurrencyCode const &currencyOf(Cost const &cost) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosCost> toDetail(LocalCost const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosCost> toDetail(ConvertedCost const &value) noexcept;
[[nodiscard]] inline std::unique_ptr<EranosCost> toDetail(Cost const &value) noexcept;
[[nodiscard]] inline ExpenseSplit fromDetail(EranosExpenseSplit const &value) noexcept;
[[nodiscard]] inline std::expected<std::unique_ptr<EranosExpenseSplit>, Error> toDetail(WholeExpenseSplit const &value) noexcept;
[[nodiscard]] inline std::expected<std::unique_ptr<EranosExpenseSplit>, Error> toDetail(ItemisedExpenseSplit const &value) noexcept;
[[nodiscard]] inline std::expected<std::unique_ptr<EranosExpenseSplit>, Error> toDetail(ExpenseSplit const &value) noexcept;
[[nodiscard]] inline std::expected<std::unique_ptr<EranosExpense>, Error> toDetail(Expense const &value) noexcept;
[[nodiscard]] inline std::vector<Expense> fromDetail(EranosExpenseList const &list) noexcept;
[[nodiscard]] inline std::vector<ExpenseItem> fromDetail(EranosExpenseItemList const &list) noexcept;
[[nodiscard]] inline constexpr TipDistribution fromDetail(EranosTipDistribution const value) noexcept;
[[nodiscard]] inline constexpr EranosTipDistribution toDetail(TipDistribution const value) noexcept;
[[nodiscard]] inline constexpr DiscountScope fromDetail(EranosDiscountScope const value) noexcept;
[[nodiscard]] inline constexpr EranosDiscountScope toDetail(DiscountScope const value) noexcept;

} // namespace detail

inline std::expected<Money, Error> lineTotalBeforeDiscount(ExpenseItem const &item) noexcept {
    return detail::toDetail(item)
        .and_then([](std::unique_ptr<detail::EranosExpenseItem> const &converted) noexcept {
            return detail::expectedOf(converted->line_total_before_discount());
        })
        .transform(
            [&item](std::unique_ptr<detail::EranosMoney> const &amount) noexcept { return detail::amountIn(item.unitPrice.currency, *amount); });
}

inline std::expected<Money, Error> discountAmount(ExpenseItem const &item) noexcept {
    return detail::toDetail(item)
        .and_then(
            [](std::unique_ptr<detail::EranosExpenseItem> const &converted) noexcept { return detail::expectedOf(converted->discount_amount()); })
        .transform(
            [&item](std::unique_ptr<detail::EranosMoney> const &amount) noexcept { return detail::amountIn(item.unitPrice.currency, *amount); });
}

inline std::expected<Money, Error> lineTotal(ExpenseItem const &item) noexcept {
    return detail::toDetail(item)
        .and_then([](std::unique_ptr<detail::EranosExpenseItem> const &converted) noexcept { return detail::expectedOf(converted->line_total()); })
        .transform(
            [&item](std::unique_ptr<detail::EranosMoney> const &amount) noexcept { return detail::amountIn(item.unitPrice.currency, *amount); });
}

inline std::expected<Money, Error> tipAmount(Expense const &expense) noexcept {
    return detail::toDetail(expense)
        .and_then([](std::unique_ptr<detail::EranosExpense> const &converted) noexcept { return detail::expectedOf(converted->tip_amount()); })
        .transform([&expense](std::unique_ptr<detail::EranosMoney> const &amount) noexcept {
            return detail::amountIn(detail::currencyOf(expense.cost), *amount);
        });
}

inline std::expected<Money, Error> total(Expense const &expense) noexcept {
    return detail::toDetail(expense)
        .and_then([](std::unique_ptr<detail::EranosExpense> const &converted) noexcept { return detail::expectedOf(converted->total()); })
        .transform([&expense](std::unique_ptr<detail::EranosMoney> const &amount) noexcept {
            return detail::amountIn(detail::currencyOf(expense.cost), *amount);
        });
}

inline std::expected<std::vector<MemberId>, Error> members(Expense const &expense) noexcept {
    return detail::toDetail(expense)
        .and_then([](std::unique_ptr<detail::EranosExpense> const &converted) noexcept { return detail::expectedOf(converted->participants()); })
        .transform([](std::unique_ptr<detail::EranosTextList> const &members) noexcept { return detail::identifiers<MemberId>(*members); });
}

inline std::expected<std::vector<MemberId>, Error> participants(ExpenseSplit const &split) noexcept {
    return detail::toDetail(split)
        .and_then([](std::unique_ptr<detail::EranosExpenseSplit> const &converted) noexcept { return detail::expectedOf(converted->participants()); })
        .transform([](std::unique_ptr<detail::EranosTextList> const &members) noexcept { return detail::identifiers<MemberId>(*members); });
}

} // namespace eranos

#endif // ERANOS_EXPENSE_HPP
