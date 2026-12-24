// Settling up with each strategy on a group where they differ, then recording the chosen plan as transfers until everyone
// is settled. The port of the Rust example `settling_up`, which prints the same report.

#include "eranos.hpp"
#include "report.hpp"

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <format>
#include <print>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

namespace eranos::examples {
namespace {

/// How many friends the festival's group holds: more open balances than the adaptive strategy settles exactly.
constexpr auto FRIENDS{21UZ};

/// How many payments each strategy plans.
struct Counts final {
  public:
    /// The payments of the adaptive plan.
    std::size_t adaptive{0UZ};
    /// The payments of the minimum plan.
    std::size_t minimum{0UZ};
    /// The payments of the greedy plan.
    std::size_t greedy{0UZ};
    /// The payments of the direct plan.
    std::size_t direct{0UZ};
};

/// A row of the table of expenses: what was bought, who paid it, who shares it, and its amount.
struct ExpenseRow final {
  public:
    /// The headers of the table's columns, in the order it prints them.
    static inline constexpr Cells<4UZ> HEADERS{"Expense", "Paid by", "Shared by", "Amount"};

    /// What was bought.
    std::string name;
    /// Who paid it.
    std::string payer;
    /// Who shares it.
    std::string participants;
    /// What it cost.
    std::string amount;

    /// The row's cells, in the order of the table's headers.
    ///
    /// @return The cells
    [[nodiscard]] inline constexpr Cells<4UZ> cells() const noexcept { return {name, payer, participants, amount}; }
};

/// A row of the table of balances: what a member paid and consumed, and their balance.
struct BalanceRow final {
  public:
    /// The headers of the table's columns, in the order it prints them.
    static inline constexpr Cells<4UZ> HEADERS{"Member", "Paid", "Consumed", "Balance"};

    /// Their first name.
    std::string name;
    /// What they paid.
    std::string paid;
    /// What they consumed.
    std::string consumed;
    /// What is left: what they paid minus what they consumed.
    std::string balance;

    /// The row's cells, in the order of the table's headers.
    ///
    /// @return The cells
    [[nodiscard]] inline constexpr Cells<4UZ> cells() const noexcept { return {name, paid, consumed, balance}; }
};

/// A row of the table of payments: who pays whom, and how much.
struct PaymentRow final {
  public:
    /// The headers of the table's columns, in the order it prints them.
    static inline constexpr Cells<3UZ> HEADERS{"From", "To", "Amount"};

    /// Who pays.
    std::string sender;
    /// Who is paid.
    std::string receiver;
    /// How much is paid.
    std::string amount;

    /// The row's cells, in the order of the table's headers.
    ///
    /// @return The cells
    [[nodiscard]] inline constexpr Cells<3UZ> cells() const noexcept { return {sender, receiver, amount}; }
};

/// A row of the table of strategies: what a strategy guarantees, what it costs, and how many payments it plans here.
struct StrategyRow final {
  public:
    /// The headers of the table's columns, in the order it prints them.
    static inline constexpr Cells<4UZ> HEADERS{"Strategy", "Guarantee", "Cost", "Payments here"};

    /// Its name.
    std::string_view strategy;
    /// What it promises.
    std::string_view guarantee;
    /// How long it takes.
    std::string_view cost;
    /// How many payments it plans for the group.
    std::string payments;

    /// The row's cells, in the order of the table's headers.
    ///
    /// @return The cells
    [[nodiscard]] inline constexpr Cells<4UZ> cells() const noexcept { return {strategy, guarantee, cost, payments}; }
};

/// The name of @p strategy as the apps show it.
[[nodiscard]] inline constexpr std::string_view strategyName(SettlementStrategy const strategy) noexcept {
    switch (strategy) {
    case SettlementStrategy::ADAPTIVE:
        return "Adaptive";
    case SettlementStrategy::MINIMUM_TRANSFERS:
        return "MinimumTransfers";
    case SettlementStrategy::GREEDY:
        return "Greedy";
    case SettlementStrategy::DIRECT:
        return "Direct";
    }

    std::unreachable();
}

/// Records an expense of @p amount euros, named @p name, that @p payer paid and @p members share equally.
// NOLINTNEXTLINE(bugprone-easily-swappable-parameters): the name, then the amount, in the order the Rust example gives them.
void spend(ExpenseGroup &group, std::string const &name, std::string_view const amount, MemberId const &payer,
           std::vector<MemberId> members) noexcept {
    static_cast<void>(must(group.addExpense(Expense(name, LocalCost{must(Money::parse(amount, must(CurrencyCode::of("EUR"))))}, EqualSplit{{payer}},
                                                    WholeExpenseSplit{EqualSplit{std::move(members)}}, must(CalendarDate::of(2026, 9, 20))))));
}

/// Prints what each member of @p group paid and consumed, and their balance.
void printBalances(ExpenseGroup const &group) noexcept {
    auto const summary{group.summary()};
    std::vector<BalanceRow> rows{};

    for (auto const &member : group.members()) {
        auto const found{summary.member(member.id)};
        rows.push_back({
            .name = member.firstName,
            .paid = found.paid.toString(),
            .consumed = found.share.toString(),
            .balance = toString(found.balance),
        });
    }

    printTable(rows, 1UZ);
}

/// Prints the payments of @p settlement: who pays whom, and how much.
void printPayments(ExpenseGroup const &group, SettlementPlan const &settlement) noexcept {
    std::vector<PaymentRow> rows{};
    rows.reserve(settlement.payments.size());

    for (auto const &payment : settlement.payments) {
        rows.push_back(
            {.sender = firstName(group, payment.sender), .receiver = firstName(group, payment.receiver), .amount = payment.amount.toString()});
    }

    printTable(rows, 2UZ);
}

/// Prints each strategy's plan with what it promises; returns the number of payments of each.
[[nodiscard]] Counts strategies(ExpenseGroup const &group) noexcept {
    section("3. Minimum transfers");
    auto const minimum{must(group.settlement(SettlementStrategy::MINIMUM_TRANSFERS))};
    std::println("The fewest payments possible. Finding them is NP-hard; the solver does it exactly by\n"
                 "splitting the balances into as many groups that sum to zero as it can: here\n"
                 "{{Ana, Dan, Eva}} and {{Bob, Carol, Filip}}, each settled with one payment fewer than\n"
                 "its size. {} payments:",
                 minimum.payments.size());
    printPayments(group, minimum);

    section("4. Greedy");
    auto const greedy{must(group.settlement(SettlementStrategy::GREEDY))};
    std::println("The largest debtor pays the largest creditor, again and again: fast, at most one\n"
                 "payment fewer than the members with a balance, but not always the minimum. {}\n"
                 "payments here:",
                 greedy.payments.size());
    printPayments(group, greedy);

    section("5. Direct");
    auto const direct{must(group.settlement(SettlementStrategy::DIRECT))};
    std::println("No simplification: everyone pays back the people who paid for them, with the debts\n"
                 "between each pair of members netted. The most payments ({}), but each one traces\n"
                 "back to shared expenses:",
                 direct.payments.size());
    printPayments(group, direct);

    section("6. Adaptive");
    auto const adaptive{must(group.settlement(SettlementStrategy::ADAPTIVE))};
    std::println("The fewest payments while they are quick to find, greedy's beyond: up to 20 open\n"
                 "balances the minimum solver settles them, past that greedy does, and the plan\n"
                 "names the strategy whose plan it is. Six balances are well within the limit, so\n"
                 "the plan is the one {} gives, the same {} payments.",
                 strategyName(adaptive.strategy), adaptive.payments.size());

    section("7. The strategies side by side");
    Counts const counts{
        .adaptive = adaptive.payments.size(),
        .minimum = minimum.payments.size(),
        .greedy = greedy.payments.size(),
        .direct = direct.payments.size(),
    };
    printTable<StrategyRow>(
        {
            {
                .strategy = "MinimumTransfers",
                .guarantee = "the fewest payments",
                .cost = "O(2ⁿ·n) for n open balances",
                .payments = std::to_string(counts.minimum),
            },
            {
                .strategy = "Greedy",
                .guarantee = "at most n − 1 payments",
                .cost = "O(n log n)",
                .payments = std::to_string(counts.greedy),
            },
            {
                .strategy = "Direct",
                .guarantee = "one payment per pair in debt",
                .cost = "O(pairs)",
                .payments = std::to_string(counts.direct),
            },
            {
                .strategy = "Adaptive",
                .guarantee = "the fewest up to 20 balances",
                .cost = "as MinimumTransfers, then Greedy",
                .payments = std::to_string(counts.adaptive),
            },
        },
        3UZ);

    return counts;
}

/// Settles a group of 21 friends, more open balances than the adaptive strategy settles exactly, and prints which
/// strategy's plan it took; returns the number of payments.
[[nodiscard]] std::size_t festival() noexcept {
    section("8. A larger group");
    auto const euro{must(CurrencyCode::of("EUR"))};
    auto group{must(ExpenseGroup::create("Festival", euro))};

    std::vector<MemberId> friends{};
    friends.reserve(FRIENDS);

    for (auto number{1UZ}; FRIENDS >= number; ++number) {
        auto const member{must(group.addMember(Member(std::format("Friend {}", number))))};
        friends.push_back(member);
    }

    // Friend i buys a round of 0.21·i² EUR for all 21, so each share is i² cents with nothing to round, and friend i's
    // balance is 21·i² − 3311 cents: never zero, and never the opposite of another's.
    auto const date{must(CalendarDate::of(2026, 9, 18))};

    for (auto index{0UZ}; friends.size() > index; ++index) {
        auto const number{static_cast<std::int64_t>(index) + 1};
        Expense const expense{"Round", LocalCost{Money(static_cast<std::int64_t>(FRIENDS) * number * number, euro)}, EqualSplit{{friends.at(index)}},
                              WholeExpenseSplit{EqualSplit{friends}}, date};

        static_cast<void>(must(group.addExpense(expense)));
    }

    auto const summary{group.summary()};
    auto const open{
        static_cast<std::size_t>(
            std::ranges::count_if(summary.members, [](MemberSummary const &totals) noexcept { return 0 != totals.net.minorUnits; })),
    };
    auto const adaptive{must(group.settlement(SettlementStrategy::ADAPTIVE))};
    auto const greedy{must(group.settlement(SettlementStrategy::GREEDY))};

    std::println("Twenty-one friends at a festival each bought one round for everyone, each round\n"
                 "at another price, so all {} end with a balance and no two of them cancel out.\n"
                 "That is more than the 20 the adaptive strategy settles exactly, so it takes the\n"
                 "plan {} gives and says so: the same {} payments.",
                 open, strategyName(adaptive.strategy), adaptive.payments.size());
    check(FRIENDS == open, "every friend has a balance");
    check(SettlementStrategy::GREEDY == adaptive.strategy, "the adaptive plan is greedy's");
    check(greedy.payments == adaptive.payments, "the adaptive plan makes greedy's payments");

    return adaptive.payments.size();
}

/// Runs the example.
void run() noexcept {
    auto group{must(ExpenseGroup::create("Ski week", must(CurrencyCode::of("EUR"))))};
    auto const ana{must(group.addMember(Member("Ana")))};
    auto const bob{must(group.addMember(Member("Bob")))};
    auto const carol{must(group.addMember(Member("Carol")))};
    auto const dan{must(group.addMember(Member("Dan")))};
    auto const eva{must(group.addMember(Member("Eva")))};
    auto const filip{must(group.addMember(Member("Filip")))};

    title("Ski week: four ways to settle up");
    printLine("Six friends spent a week in the mountains. The library can turn their balances\n"
              "into payments in four ways, and the app picks one.");

    section("1. What was spent");
    spend(group, "Cabin", "12.00", dan, {dan, eva, filip});
    spend(group, "Lift passes", "9.00", bob, {bob, carol, filip});
    spend(group, "Groceries", "6.00", carol, {bob, dan});
    spend(group, "Coffee", "2.00", ana, {dan, eva});
    spend(group, "Snacks", "1.00", filip, {ana});

    std::vector<ExpenseRow> expenses{};

    for (auto const &expense : group.expenses()) {
        expenses.push_back({
            .name = expense.name,
            .payer = names(group, must(members(expense.payers))),
            .participants = names(group, must(participants(expense.split))),
            .amount = must(total(expense)).toString(),
        });
    }

    printTable(expenses, 3UZ);

    section("2. Balances");
    printLine("Four members are owed money and two owe it:");
    printBalances(group);

    auto const counts{strategies(group)};
    auto const festivalPayments{festival()};

    section("9. Settling up for real");

    for (auto const &payment : must(group.settlement(SettlementStrategy::MINIMUM_TRANSFERS)).payments) {
        static_cast<void>(must(group.addTransfer(Transfer(payment, must(CalendarDate::of(2026, 9, 27))))));
    }

    printLine("Each payment of the minimum plan, once made, is recorded as a transfer. Afterwards\n"
              "every balance is zero and a new settlement has nothing left to pay:");
    printBalances(group);
    std::println("Payments still needed: {}.", must(group.settlement(SettlementStrategy::MINIMUM_TRANSFERS)).payments.size());

    // {Ana, Dan, Eva} and {Bob, Carol, Filip} each sum to zero, so four payments suffice, and the adaptive plan is that one;
    // greedy pays the largest amounts first and needs five; the unsimplified debts between pairs need seven.
    check(4UZ == counts.adaptive && 4UZ == counts.minimum && 5UZ == counts.greedy && 7UZ == counts.direct,
          "the adaptive, minimum, greedy, and direct plans take 4, 4, 5, and 7 payments");

    // Greedy settles the festival's 21 balances in 19 payments.
    check(19UZ == festivalPayments, "the festival's plan takes 19 payments");

    auto const summary{group.summary()};

    for (auto const &member : std::array<MemberId, 6UZ>{ana, bob, carol, dan, eva, filip}) {
        check(Balance(SettledBalance{}) == summary.member(member).balance, "every member is settled");
    }
}

} // namespace
} // namespace eranos::examples

int main() noexcept {
    eranos::examples::run();

    return EXIT_SUCCESS;
}
