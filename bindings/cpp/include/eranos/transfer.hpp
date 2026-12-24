/// @file eranos/transfer.hpp
/// Transfers: money one member paid another.
///
/// A part of eranos.hpp, which includes every part and then the conversions their functions call: include eranos.hpp.

#ifndef ERANOS_TRANSFER_HPP
#define ERANOS_TRANSFER_HPP

// IWYU pragma: private, include "eranos.hpp"

#include "eranos/calendar.hpp"
#include "eranos/detail/declarations.hpp"
#include "eranos/expense.hpp"
#include "eranos/identifiers.hpp"
#include "eranos/totals.hpp"

#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

namespace eranos {

/// A transfer: money one member paid another.
struct Transfer final {
  public:
    /// The record of its required fields under the identifier @p id, such as the key an app's own store gives it; the others start absent, empty,
    /// or at their default. Transfer(MemberId, MemberId, Cost, CalendarDate) generates the identifier instead.
    ///
    /// @param id The identifier, which the app gives: its own, or one TransferId::generate() makes.
    /// @param sender The identifier of the member who paid.
    /// @param receiver The identifier of the member who was paid.
    /// @param cost What was paid.
    /// @param date The day it was paid.
    inline constexpr Transfer(TransferId id, MemberId sender, MemberId receiver, Cost cost, CalendarDate const date) noexcept
        : id{std::move(id)}, sender{std::move(sender)}, receiver{std::move(receiver)}, cost{std::move(cost)}, date{date} {}

    /// The record of its required fields under an identifier generated when it is called, which
    /// Transfer(TransferId, MemberId, MemberId, Cost, CalendarDate) takes instead; the others start absent, empty, or at their default.
    ///
    /// @param sender The identifier of the member who paid.
    /// @param receiver The identifier of the member who was paid.
    /// @param cost What was paid.
    /// @param date The day it was paid.
    inline Transfer(MemberId sender, MemberId receiver, Cost cost, CalendarDate const date) noexcept
        : Transfer(TransferId::generate(), std::move(sender), std::move(receiver), std::move(cost), date) {}

    /// The transfer that records @p payment of a settlement, made on @p date, under the identifier @p id: from its sender to its receiver, of its
    /// amount in the group currency. Transfer(Payment const &, CalendarDate) generates the identifier instead.
    ///
    /// @param id The identifier, which the app gives: its own, or one TransferId::generate() makes.
    /// @param payment The payment.
    /// @param date The day it was paid.
    inline constexpr Transfer(TransferId id, Payment const &payment, CalendarDate const date) noexcept
        : Transfer(std::move(id), payment.sender, payment.receiver, LocalCost{payment.amount}, date) {}

    /// The transfer that records @p payment of a settlement, made on @p date, under an identifier generated when it is called, which
    /// Transfer(TransferId, Payment const &, CalendarDate) takes instead.
    ///
    /// @param payment The payment.
    /// @param date The day it was paid.
    inline Transfer(Payment const &payment, CalendarDate const date) noexcept : Transfer(TransferId::generate(), payment, date) {}

    /// The identifier, which the app gives: its own, or one TransferId::generate() makes.
    TransferId id;

    /// The identifier of the member who paid.
    MemberId sender;

    /// The identifier of the member who was paid.
    MemberId receiver;

    /// What was paid.
    Cost cost;

    /// The day it was paid.
    CalendarDate date;

    /// The time of day it was paid.
    std::optional<TimeOfDay> time{std::nullopt};

    /// A note on the transfer.
    std::optional<std::string> note{std::nullopt};

    /// Whether every field of two records is equal.
    ///
    /// @param left A record
    /// @param right Another record
    /// @return Whether they are equal
    [[nodiscard]] friend constexpr bool operator==(Transfer const &left, Transfer const &right) noexcept = default;
};

namespace detail {

[[nodiscard]] inline Transfer fromDetail(EranosTransfer const &value) noexcept;
[[nodiscard]] inline std::expected<std::unique_ptr<EranosTransfer>, Error> toDetail(Transfer const &value) noexcept;
[[nodiscard]] inline std::vector<Transfer> fromDetail(EranosTransferList const &list) noexcept;

} // namespace detail

} // namespace eranos

#endif // ERANOS_TRANSFER_HPP
