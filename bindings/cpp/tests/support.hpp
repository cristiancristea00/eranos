// What the tests of several subjects share: the checks that record a claim, the text that is no identifier, and the group
// they build.

#ifndef SUPPORT_HPP
#define SUPPORT_HPP

#include "eranos.hpp"

#include <array>
#include <cstdint>
#include <expected>
#include <optional>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace eranos::tests {

/// The claims of one test that failed.
class Check final {
  public:
    /// Records @p claim as failed unless @p holds.
    ///
    /// @param holds Whether the claim holds
    /// @param claim What the test claims
    inline constexpr void that(bool const holds, std::string_view const claim) noexcept {
        if (!holds) [[unlikely]] {
            failures.emplace_back(claim);
        }
    }

    /// The claims that failed.
    ///
    /// @return The claims
    [[nodiscard]] inline constexpr std::vector<std::string> const &failed() const noexcept { return failures; }

  private:
    std::vector<std::string> failures;
};

/// The error @p result holds, or none when it holds a value.
template <typename Value> [[nodiscard]] inline std::optional<Error> refusal(std::expected<Value, Error> const &result) noexcept {
    if (result) [[unlikely]] {
        return std::nullopt;
    }

    return result.error();
}

/// Whether @p error is of @p kind with @p failure.
[[nodiscard]] inline bool isFailure(std::optional<Error> const &error, ErrorKind const kind, std::optional<Failure> const failure) noexcept {
    return error.has_value() && error->kind() == kind && error->failure() == failure;
}

/// Checks that @p value equals @p same and differs from @p other through both operators: a comparison that left a field out
/// would merge two values an app holds apart, and one whose two operators disagreed would answer a question twice.
template <typename Value>
// NOLINTNEXTLINE(bugprone-easily-swappable-parameters): the value, its twin, and another, in the order the claim reads them.
inline constexpr void checkValue(Check &check, Value const &value, Value const &same, Value const &other, std::string_view const what) noexcept {
    check.that(value == same && !(value != same), what);
    check.that(value != other && !(value == other), what);
}

/// Text that is not an identifier, and the failure the library refuses it with.
struct RefusedText final {
  public:
    Failure failure{Failure::ID_EMPTY};
    std::string text;
};

/// Text that breaks each rule of identifiers, with the failure of the rule.
[[nodiscard]] inline constexpr std::array<RefusedText, 4UZ> refusedTexts() noexcept {
    return {
        RefusedText{.failure = Failure::ID_EMPTY, .text = ""},
        RefusedText{.failure = Failure::ID_TOO_LONG, .text = std::string(65UZ, 'a')},
        RefusedText{.failure = Failure::ID_CONTROL_CHARACTER, .text = "a\tb"},
        RefusedText{.failure = Failure::ID_SURROUNDING_WHITESPACE, .text = " ana"},
    };
}

/// A group of two, Ana and Bob, with a category, an expense, and a transfer, and the identifiers the group gave them.
class Flat final {
  public:
    inline Flat() noexcept
        : euro{CurrencyCode::of("EUR").value()}, day{CalendarDate::of(2026, 9, 23).value()},
          group{ExpenseGroup::create("Flat", euro, ExpenseGroupOptions{.note = "Rent", .language = Language::parse("pt-pt").value()}).value()},
          ana{group.addMember(Member("Ana")).value()}, bob{group.addMember(Member("Bob")).value()}, food{group.addCategory(Category("Food")).value()},
          dinner{group.addExpense(dinnerExpense()).value()}, repayment{group.addTransfer(Transfer(bob, ana, LocalCost{euros(1'000)}, day)).value()} {}

    /// @p minorUnits cents.
    [[nodiscard]] inline Money euros(std::int64_t const minorUnits) const noexcept { return {minorUnits, euro}; }

    /// An expense of 30.00 EUR, called @p name, that @p payer paid and @p members share equally.
    [[nodiscard]] inline Expense expense(std::string name, MemberId const &payer, std::vector<MemberId> members) const noexcept {
        return {std::move(name), LocalCost{euros(3'000)}, EqualSplit{{payer}}, WholeExpenseSplit{EqualSplit{std::move(members)}}, day};
    }

    CurrencyCode euro;
    CalendarDate day;
    ExpenseGroup group;
    MemberId ana;
    MemberId bob;
    CategoryId food;
    ExpenseId dinner;
    TransferId repayment;

  private:
    /// The dinner Ana paid for the two of them, in the food category.
    [[nodiscard]] inline Expense dinnerExpense() const noexcept {
        auto dinnerEntry{expense("Dinner", ana, {ana, bob})};
        dinnerEntry.category = food;

        return dinnerEntry;
    }
};

} // namespace eranos::tests

#endif // SUPPORT_HPP
