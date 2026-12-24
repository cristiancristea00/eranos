# eranos

[![CI](https://github.com/cristiancristea00/eranos/actions/workflows/ci.yml/badge.svg)](https://github.com/cristiancristea00/eranos/actions/workflows/ci.yml)

eranos is a Rust library for tracking what a group of people spends
together, on a trip, a day out, or in a household, and for settling up
afterwards. It records who paid for what and how each expense is shared,
keeps every total and balance current as entries change, and turns the
balances into payments.

It is the shared core of the eranos apps for iOS, Android, and the web,
which reach it through its [bindings](#bindings) for eight languages. The
library itself is plain Rust with no I/O and no async runtime.

## Concepts

- **`ExpenseGroup`**: a trip or a household, with a name, a currency, a
  language, and everything below. A `SharedExpenseGroup` shares one between
  tasks and threads behind a read-write lock.
- **`Member`**: a person, with an email, a phone number, and
  `PaymentAccount`s, IBANs or payment-app usernames. An archived member keeps
  their history and joins no new expense.
- **`Category`**: a label the group defines, beside the built-in
  "Uncategorised".
- **`Expense`**: a name, a `Cost`, its payers, a split, a date, and an
  optional `TipRule` and category. A cost is in the group currency, or in
  another one at a fixed exchange rate.
- **`Split`**: equal, by parts, by percentages, or by exact amounts, of the
  whole expense or of each `ExpenseItem` of a bill, which has its own
  `Quantity` and `Discount`.
- **`Transfer`**: money one member paid another, such as a repayment.
- **`Summary`**: spending, balances, and totals per member and category,
  always current.
- **`SettlementPlan`**: the payments that bring every balance to zero.

## Quick start

```rust
use eranos::{
    Balance, CalendarDate, CurrencyCode, Expense, ExpenseGroup, Member, Money, Percentage, SettlementStrategy,
    Split, TipRule,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut group = ExpenseGroup::builder("Lisbon", CurrencyCode::EUR).build()?;
    let ana = group.add_member(Member::builder("Ana").build()?)?;
    let bob = group.add_member(Member::builder("Bob").build()?)?;
    let carol = group.add_member(Member::builder("Carol").build()?)?;

    // Ana paid dinner for three, plus a 10 % tip.
    let (amount, day) = (Money::parse("90.00", CurrencyCode::EUR)?, CalendarDate::new(2026, 9, 23)?);
    let dinner = Expense::builder("Dinner", amount, ana, Split::equal([ana, bob, carol]), day)
        .tip(TipRule::percentage(Percentage::parse("10")?))
        .build()?;
    group.add_expense(dinner)?;

    let summary = group.summary();
    assert_eq!(summary.total_spent(), Money::parse("99.00", CurrencyCode::EUR)?);
    assert_eq!(summary.member(bob).balance(), Balance::Owes(Money::parse("33.00", CurrencyCode::EUR)?));

    // Bob and Carol each pay Ana back 33.00.
    let settlement = group.settlement(SettlementStrategy::MinimumTransfers)?;
    for payment in settlement.payments() {
        println!("{} pays {}", payment.sender(), payment.amount());
    }
    Ok(())
}
```

## How it works

```mermaid
flowchart LR
    ENTRIES["Expenses and transfers<br/>(entered in any currency)"]
    RESOLVE["Resolution<br/>exact splits, tips,<br/>one conversion per entry"]
    LEDGER[("Ledger<br/>running totals<br/>pairwise debts")]
    SUMMARY["Summary<br/>always current"]
    SETTLE["Settlement<br/>computed on request,<br/>cached until balances change"]
    ENTRIES --> RESOLVE --> LEDGER
    LEDGER --> SUMMARY
    LEDGER --> SETTLE
```

- **Money is exact.** Amounts are whole minor units, never floats, and every
  division hands out its leftover cents so that the parts add up, the same
  way on every device
  ([docs/ARCHITECTURE.md § 4](https://github.com/cristiancristea00/eranos/blob/main/docs/ARCHITECTURE.md#4-money-and-rounding)).
- **Every currency, one ledger.** An expense in another currency carries the
  rate fixed when it is entered, and is converted once into the group's.
- **Identifiers are the app's or generated.** `Member::builder` generates a
  UUID v7, unique across devices and in creation order; its twin
  `Member::builder_with_id` takes the app's own, any text of up to 64 bytes
  without control characters or whitespace at either end. Lists follow the
  identifiers' byte order.
- **Totals are incremental.** Each change moves the totals by its own shares,
  checked for overflow before anything is written: a failed change leaves the
  group untouched.
- **Async without a runtime.** The slow calls, the fewest-payments plan, a
  currency change, and loading, also come as futures that yield while they
  work, for any executor or none
  ([docs/ARCHITECTURE.md § 12](https://github.com/cristiancristea00/eranos/blob/main/docs/ARCHITECTURE.md#12-async-and-concurrency)).
- **Four settlement strategies**:

  | Strategy           | Payments                                                        | Cost                                                    |
  | ------------------ | --------------------------------------------------------------- | ------------------------------------------------------- |
  | `Adaptive`         | the minimum while at most 20 balances are open, greedy's beyond | at most `MinimumTransfers`' cost at 20 balances (1 MiB) |
  | `MinimumTransfers` | the provable minimum (the problem is NP-hard)                   | O(2ⁿ·n) time, 2ⁿ bytes for n open balances              |
  | `Greedy`           | at most n − 1, within 3/2 of the minimum                        | O(n log n)                                              |
  | `Direct`           | one per pair of members with a netted debt                      | O(pairs)                                                |

The design, with its trade-offs, is in
[docs/ARCHITECTURE.md](https://github.com/cristiancristea00/eranos/blob/main/docs/ARCHITECTURE.md).

## Examples

Each example prints a report that explains every step, and asserts its own
numbers. `quickstart` is the shortest, `split_methods`, `restaurant_bill`,
`multi_currency`, `settling_up`, and `members_and_accounts` show one part
each, `persistence` saves and loads a group, and `grand_tour` tells one story
with every feature:

```sh
cargo run -p eranos --example settling_up
cargo run -p eranos --features serde --example persistence
cargo run -p eranos --all-features --example grand_tour
```

Every example has a port in each binding's package that prints the same
report, byte for byte.

## Features

Both features are off by default:

- **`serde`** implements `Serialize` and `Deserialize` for a group and every
  type it stores. A loaded group is validated entry by entry.
- **`sequential-ids`** makes identifiers count up from one, so that examples
  and tests print the same text on every run. It is never for apps, whose
  identifiers would collide across devices.

## Bindings

| Language             | Package               | Runs on                                                           |
| -------------------- | --------------------- | ----------------------------------------------------------------- |
| Swift                | `bindings/swift`      | iOS, iPadOS, macOS, Mac Catalyst, tvOS, watchOS, and visionOS     |
| Kotlin               | `bindings/kotlin`     | Android and the JVM                                               |
| Java                 | `bindings/java`       | JDK 25 and later                                                  |
| Kotlin Multiplatform | `bindings/kmp`        | the JVM, Android, and Apple platforms, from one Kotlin source set |
| TypeScript           | `bindings/typescript` | browsers, and Node 24 and later                                   |
| C                    | `bindings/c`          | C23                                                               |
| C++                  | `bindings/cpp`        | C++23                                                             |
| Python               | `bindings/python`     | Python 3.15 and later                                             |

Each package puts a hand-written layer, in its language's own idiom, over code
generated from the library. `cargo xtask package <language>` builds its
release packages into `target/packages`. How they are built, and each layer's
shape: [docs/BINDINGS.md](https://github.com/cristiancristea00/eranos/blob/main/docs/BINDINGS.md).

## Development

```sh
cargo xtask gates                                   # every commit gate, in order
cargo xtask test python                             # one language's tests: also lint, format, and examples
cargo test --workspace --all-features               # unit, integration, property, and doc tests
cargo bench -p eranos --features serde --bench '*'  # every benchmark
```

The conventions and the gates are in [AGENTS.md](https://github.com/cristiancristea00/eranos/blob/main/AGENTS.md), every command
and change recipe in [docs/DEVELOPMENT.md](https://github.com/cristiancristea00/eranos/blob/main/docs/DEVELOPMENT.md), and the
test suites in [docs/TESTING.md](https://github.com/cristiancristea00/eranos/blob/main/docs/TESTING.md).

eranos follows [Semantic Versioning](https://semver.org/); before 1.0 a
breaking change bumps the minor version. The public Rust API, the serialised
format, and the rounding results are all part of the contract:
[docs/VERSIONING.md](https://github.com/cristiancristea00/eranos/blob/main/docs/VERSIONING.md).
