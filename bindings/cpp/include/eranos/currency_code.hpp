/// @file eranos/currency_code.hpp
/// The currencies of the ISO 4217 list, with what the library knows of each.
///
/// A part of eranos.hpp, which includes every part and then the conversions their functions call: include eranos.hpp.

#ifndef ERANOS_CURRENCY_CODE_HPP
#define ERANOS_CURRENCY_CODE_HPP

// IWYU pragma: private, include "eranos.hpp"

#include "eranos/detail/declarations.hpp"
#include "eranos/error.hpp"

#include <compare>
#include <cstdint>
#include <expected>
#include <memory>
#include <string>
#include <string_view>
#include <vector>

namespace eranos {

namespace detail {

class CurrencyTable;
[[nodiscard]] inline CurrencyCode fromDetail(EranosCurrency const &value) noexcept;
[[nodiscard]] inline constexpr EranosCurrency const &toDetail(CurrencyCode const value) noexcept;

} // namespace detail

/// A currency of the ISO 4217 list: only the library makes one. It is a pointer to what the library knows of the currency, which the program holds
/// once, so an amount and a copy of it carry no text.
class CurrencyCode final {
  public:
    /// The currency of the ISO 4217 code @p code: "EUR".
    ///
    /// @param code The ISO 4217 code
    /// @return The currency, or an error of the kind ErrorKind::MONEY for a code the library does not list, and ErrorKind::INVALID_TEXT for text that
    ///   is not UTF-8
    [[nodiscard]] static std::expected<CurrencyCode, Error> of(std::string_view const code) noexcept;

    /// Every currency the library lists, by code.
    ///
    /// @return The currencies
    [[nodiscard]] static std::vector<CurrencyCode> all() noexcept;

    /// The ISO 4217 code: "EUR".
    ///
    /// @return The code
    [[nodiscard]] inline constexpr std::string const &code() const noexcept { return listed->code; }

    /// The English name: "Euro".
    ///
    /// @return The name
    [[nodiscard]] inline constexpr std::string const &name() const noexcept { return listed->name; }

    /// The ISO 4217 numeric code: 978 for the euro.
    ///
    /// @return The numeric code
    [[nodiscard]] inline constexpr std::int32_t numericCode() const noexcept { return listed->numericCode; }

    /// The number of decimal places of its amounts: 2 for the euro, 0 for the yen.
    ///
    /// @return The decimal places
    [[nodiscard]] inline constexpr std::uint8_t decimalPlaces() const noexcept { return listed->decimalPlaces; }

    /// Whether two currencies have one code.
    ///
    /// @param left A currency
    /// @param right Another currency
    /// @return Whether they are the same currency
    [[nodiscard]] friend inline constexpr bool operator==(CurrencyCode const left, CurrencyCode const right) noexcept {
        return left.listed->numericCode == right.listed->numericCode;
    }

    /// How two currencies order, by code.
    ///
    /// @param left A currency
    /// @param right Another currency
    /// @return Their order
    [[nodiscard]] friend inline constexpr std::strong_ordering operator<=>(CurrencyCode const left, CurrencyCode const right) noexcept {
        return left.listed->code <=> right.listed->code;
    }

  private:
    friend class detail::CurrencyTable;
    friend constexpr detail::EranosCurrency const &detail::toDetail(CurrencyCode const value) noexcept;

    /// What the library knows of a currency it lists.
    struct Listed final {
      public:
        std::string code;
        std::string name;
        /// The library's currency, which lives as long as the program.
        detail::EranosCurrency const *currency{nullptr};
        std::int32_t numericCode{0};
        std::uint8_t decimalPlaces{0U};
    };

    inline constexpr explicit CurrencyCode(Listed const &listed) noexcept : listed{&listed} {}

    /// One of the entries of detail::CurrencyTable, never null.
    Listed const *listed{nullptr};
};

inline std::expected<CurrencyCode, Error> CurrencyCode::of(std::string_view const code) noexcept {
    return detail::expectedOf(detail::EranosCurrency::of(code)).transform([](auto const &currency) noexcept {
        return detail::fromDetail(*currency);
    });
}

inline std::vector<CurrencyCode> CurrencyCode::all() noexcept { return detail::recordsOf<CurrencyCode>(*detail::EranosCurrencyList::all()); }

} // namespace eranos

#endif // ERANOS_CURRENCY_CODE_HPP
