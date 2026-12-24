# Architecture

How eranos is built and why. [README.md](../README.md) says what it does,
[AGENTS.md](../AGENTS.md) holds the conventions, and
[TESTING.md](TESTING.md) says how the rules here are checked.

## 1. Goals and constraints

- **One core for every app.** iOS, Android, and the web share the rules, so a
  group computes the same totals and the same cents everywhere. The core is
  plain Rust: no I/O, no async runtime, and no clock or global state but for
  the three exceptions [AGENTS.md](../AGENTS.md#conventions) lists.
- **Exact money.** A split that loses or invents a cent is a bug users see.
  Every amount is an integer; every division is exact by construction.
- **Changes are atomic and cost what they touch.** Adding, editing, or
  removing an entry costs time proportional to the entry, not the group, and a
  change that fails leaves nothing half-applied.
- **Deterministic everywhere.** The same entries give the same shares, totals,
  and settlement on every device and in any order of arrival; future sync
  relies on this. Identifiers are text compared byte for byte, so the order of
  every list and the tie rotation they seed are the same on every platform.
- **Dependencies for the rules others maintain**: ICU4X for caseless matching
  of category names, language tags, and the categories of email characters;
  `iso4217-static` for currencies; `jiff` for calendar dates and their parser,
  without its clock; `rlibphonenumber` for numbering plans; and besides them
  `thiserror`, `uuid`, `async-lock`, and optionally `serde`. IBAN validation
  and the email rules are in the crates.
- **Licences.** The notices of an app must list Apache-2.0 (iso4217-static, and
  rlibphonenumber with libphonenumber's metadata), Unicode-3.0 (ICU4X),
  Unlicense or MIT (jiff), and Apache-2.0 or MIT (thiserror, uuid, and
  async-lock with event-listener, event-listener-strategy, parking, and
  pin-project-lite), besides those of the crates they bring. `deny.toml` does
  not check licences.

## 2. Crate order

Callers depend on `eranos`, the facade, over twelve internal crates, each of
which owns one part of the domain and its error type. A crate depends only on
crates before it in this order: core; money, calendar, payment-account,
contact, and category; ledger and member; settlement and expense; transfer;
expense-group; the facade; bindings; and the glue crates, uniffi, kmp, web, and
capi.

The facade re-exports what callers use. What it leaves out, such as `Ledger`,
`Change`, `resolve_expense`, `Settlements`, and `allocation`, is machinery that
the crates above use, free to change. So is the conversion trait that stands
beside each non-exhaustive enum the bindings convert (`FromSplit`,
`FromExpenseGroupError`): one method per variant, so that a crate above tells
every variant apart without a wildcard arm
([DEVELOPMENT.md § 3.9](DEVELOPMENT.md#39-a-crossing-between-crates)).

## 3. Data model

An `ExpenseGroup` has an identifier, a name, a **required** currency, in which
every total is, and optionally a note and a language tag. It owns its members,
categories, expenses, and transfers, each listed in the byte order of its
identifiers' text, which for generated ones is creation order; the built-in
Uncategorised comes first among the categories.

The group keeps no entry's shares. They depend on the entry and the group
currency alone, so resolving an entry again gives what it gave when it was
added: removing or replacing one takes those amounts from the ledger, and
`expense_shares` resolves the expense it is asked for. Kept, the shares of an
expense of six would take as much room as the expense. The maps hold a pointer
to each entry, since a B-tree fills its nodes about half when its keys ascend,
as generated identifiers do.

- **Entities are immutable values** built by builders and edited through
  `to_builder`; the group validates every value it receives. The plain
  constructor generates the identifier before anything is checked, so an entry
  the builder then refuses has used one up. `to_builder` keeps the identifier:
  `add_*` refuses one the group already holds, and `replace_*` finds the entry
  by it.
- **An identifier** is text stored as it is given: at most 64 bytes of UTF-8,
  not empty, without control characters, and without whitespace at either end,
  which is refused rather than trimmed. Two are equal when their bytes are, so
  two spellings of one UUID are two identifiers. It lives in a 64-byte buffer
  padded with zero bytes, which no valid text holds, so it is `Copy` and orders
  as its text does. A generated one is a UUID v7 in lowercase hyphenated form;
  Uncategorised's is the nil UUID's text.
- **An expense** has a name, a cost, the payers, a `Split` of the total, a split
  of the amount, whole or by item, a date and an optional time, a category, a
  tip, and an optional note.
- **A split** is `Equal`, `Parts` (hundredths, so 0.5 for a child),
  `Percentages` (basis points summing to exactly 10 000), or `Amounts` (summing
  exactly to what is divided).
- **An item** has a unit price, a quantity, an optional discount, and its own
  split; the items' line totals add up to the amount.
- **A tip** is fixed or a percentage of the amount, added on top, and shared
  `Proportional`ly or `Equal`ly.
- **A transfer** is money one member paid another, with a cost like an
  expense's.
- **Archived members** keep their history and balance and may send and receive
  transfers, but cannot join a new expense; a replacement may keep one in the
  role the original gave them. A member referenced by any entry cannot be
  removed.

## 4. Money and rounding

- `Money` is `i64` minor units plus a `CurrencyCode`, which covers every active
  ISO 4217 code with a minor unit: 165 codes, from the SIX "List One" published
  2026-01-01. Precious metals, drawing rights, and test codes have none and are
  not currencies here.
- `ExchangeRate` is an exact positive decimal of up to 18 places, meaning "one
  unit of the entry's currency is this many units of the group's". Conversion
  multiplies in checked `i128` and rounds **half away from zero**, the rule of
  EU Regulation 1103/97 art. 5.
- `Cost` is `Local(Money)` or `Converted { amount, rate }`. A rate of 1 does not
  make a cost local, because a currency pegged at par (BMD to USD) converts at
  exactly 1. Only the group knows its currency, so it refuses a local cost in
  another currency (`MissingExchangeRate`) and a converted one in its own
  (`UnexpectedExchangeRate`).
- `Percentage` is basis points, `Parts` hundredths, and `Quantity`
  ten-thousandths, all exact integers. An item's line before its discount is the
  unit price times the quantity in `i128`, rounded half away from zero. A line
  below half a minor unit is free: its split divides zero, and an expense of
  free lines alone is refused.
- A `Discount` is a percentage of at most 100 % or a fixed amount of at most
  what it reduces. Off the line, the default, the percentage rounds once; off
  each unit it rounds the unit price first, so three units at 3.33 EUR with 50 %
  off cost 4.98 EUR off each unit and 4.99 EUR off the line. The line total and
  the discount always add up to the line before it.
- **Doubles.** `from_f64` writes the double as std's `Display` does, the
  shortest decimal that reads back as the same double, rounds that text half
  away from zero to the type's places, and parses it. Rounding the text keeps
  what the user typed: the double nearest 1.005 lies below it, so
  `(value * 100.0).round()` gives 1.00 EUR where `from_f64` gives 1.01. NaN and
  the infinities are refused, and a result of zero has no sign.
- **Allocation.** Every division gives each part `total × weight / Σ weights`
  rounded down, and the leftover units go one each to the largest remainders
  (the Hamilton method), so the parts add up exactly. Weights that are all zero
  count as equal. Members are sorted by identifier first, so listing order never
  matters.
- **Ties rotate.** Equal remainders are ordered from a start position given by
  FNV-1a over the UTF-8 bytes of the entry's identifier and the eight bytes of a
  pass number, least significant first. So the extra cent of 10.00 / 3 lands on
  different members from one expense to the next, while the same expense divides
  identically everywhere, without a stored cursor or randomness.
- **Overflow is an error.** The ledger keeps values within ±`i64::MAX`, so any
  value can be negated, and a change that would leave the range is refused
  whole.

## 5. Resolving an entry

Every figure a user enters is validated in the entry's own currency, so
resolution fails only when a conversion leaves the range of an amount. It
produces the entry's shares in the group currency:

```mermaid
flowchart TD
    BASE["1. Base shares, entry currency<br/>whole: one allocation<br/>itemised: one per line, summed per member"]
    TIP["2. Tip<br/>fixed, or amount × rate rounded half up;<br/>allocated by base share, or equally<br/>among the positive base shares"]
    PAYERS["3. Payers<br/>the payer split divides amount + tip"]
    CONVERT{"4. Entry currency<br/>= group currency?"}
    REALLOCATE["Convert the total once;<br/>re-allocate shares and payments<br/>from the converted total"]
    DEBTS["5. Pair debts<br/>each payer's amount over what<br/>participants have left to cover"]
    BASE --> TIP --> PAYERS --> CONVERT
    CONVERT -- no --> REALLOCATE --> DEBTS
    CONVERT -- yes --> DEBTS
```

- **An equal tip** goes to the participants whose base share is positive, so a
  member whose share rounds to zero, or who shares only free lines, tips
  nothing.
- **Converting the total once** and dividing it again keeps both sides exact:
  the converted shares and payments each add up to the converted total, which a
  conversion of each share would not guarantee.
- **The pair debts** feed the direct settlement. Payers are taken in identifier
  order; each payer's amount is allocated over the participants in proportion to
  what each still has to cover, which is then reduced. The last payer receives
  exactly what is left, so every participant's debts add up to their share and
  every payer's credits to what they paid. With one payer the debts are the
  shares, so none are listed.

## 6. The ledger and its caches

The `Ledger` holds the `Summary` (total spent; per member paid, consumed, sent,
received, and net; per category; per member per category) and the netted debt of
every pair of members.

Every member and every category with totals has a **slot**, a small number that
stays theirs while the row lasts, whoever comes and goes around it. A change
looks each identifier up once, and the categories of a member and the pairs of
members name slots rather than identifiers of 64 bytes. A row that reaches zero
is removed and its slot goes to the next new one, so slots depend on the order
the entries came in; comparing two summaries reads the rows by identifier, so a
summary equals a rebuilt one however it was reached.

Every sum is a 128-bit integer, which no group can overflow. A `Change`, an
entry added, removed, or replaced, is therefore applied first and checked
second: when a value it moved ends outside the range of an amount, the opposite
change restores every value exactly and the change is refused. A replacement is
judged by the totals it leads to, not by those between its two halves. A load
and a currency change sum all their entries in a `Tally`, which becomes a ledger
once it is checked.

| Change | Cost | Cached settlements |
| --- | --- | --- |
| add, replace, remove an expense of k members | O(k log m); O(m) when a row comes or goes | dropped if a balance or a pair's debt moved |
| edit an expense's name, note, date, or time | O(k), one comparison | kept |
| add, replace, remove a transfer | O(log m); O(m) when a row comes or goes | the same as for an expense |
| add, replace, archive a member; add or rename a category | O(log m) | kept |
| remove a category, whose totals move to Uncategorised | O(expenses + category totals) | kept |
| change the group currency | O(entries), full rebuild | dropped |
| read the summary | O(1) or O(log m) | |
| read an expense's shares | O(k log k), one resolution | |

Settlements are computed on the first request per strategy and cached in
`OnceLock`s, which keep `ExpenseGroup` `Send + Sync`. No request waits for
another's computation, and one dropped before it completes keeps nothing.

`change_currency` resolves every entry against the new rates into a tally and
swaps its ledger in only if everything succeeded: entries in another currency
become converted costs at the supplied rate, those in the old group currency
included, and entries in the new currency become local.

## 7. Settlement strategies

Every strategy pays out exactly the net balances. Under every strategy but
`Direct`, a member only pays or only receives. Payments are sorted by payer,
then recipient. The caller always names the strategy; there is no default.

| Strategy | Algorithm | Cost | Payments |
| --- | --- | --- | --- |
| `Adaptive` | pair exact opposites; the exact solver when at most 20 balances are left and its table can be allocated, greedy otherwise | at most O(2²⁰·20) time and 1 MiB, else O(n log n) | the minimum within the limit, greedy's beyond |
| `MinimumTransfers` | pair exact opposites; subset dynamic program for the largest partition into zero-sum groups | O(2ⁿ·n) time, 2ⁿ bytes | the minimum: n − (number of groups) |
| `Greedy` | largest debtor pays largest creditor, ties to the lower identifier | O(n log n) | at most n − 1, within 3/2 of the minimum |
| `Direct` | every netted pair debt becomes a payment | O(pairs) | up to one per pair; each traces back to shared expenses |

Minimising the number of payments is NP-hard (Verhoeff, "Settling multiple debts
efficiently", 2004): n balances need n − g payments, where g is the largest
number of disjoint groups that each sum to zero. The solver:

1. **Pairs exact opposites** (x owed, x owing) first. That is always optimal: if
   an optimal partition put the two in groups G and H, then {x, −x} and (G ∪ H)
   ∖ {x, −x} is a partition with as many groups.
2. **Runs `table[S] = max over i in S of table[S ∖ {i}] + [ΣS = 0]`** over every
   subset S of the remaining balances, one byte per subset. Walking back from
   the full set along the maximum orders the members so that the prefix sums hit
   zero exactly at the group boundaries.
3. **Settles each group** with debtors and creditors in member order, each
   payment the overlap of the current debt and credit. A group of a maximum
   partition has no zero-sum subgroup, so it takes exactly one payment fewer
   than its size.

There is no size limit but the table, which must fit in the address space (n ≤
63 on 64-bit targets, about 30 on wasm32); beyond it, or when the allocator
refuses, the solver returns `SettlementError::OutOfMemory`. Linux, which
overcommits memory, and iOS, which ends memory-hungry apps, may stop the process
before an allocation fails, so an app takes `Adaptive`.

`Adaptive` stops at 20 balances, a 1 MiB table, which even a budget phone in a
browser fills within about a fifth of a second; every balance more doubles that.
The limit is part of the numbers
([VERSIONING § 1](VERSIONING.md#1-the-public-contract)).
`SettlementPlan::strategy` names the strategy whose plan it is, never
`Adaptive`. A device whose allocator refuses the table settles greedily where
another settles exactly.

`Greedy` computes two plans, with and without exact opposites paired first, and
keeps the one with fewer payments, the first on a tie. Every payment clears at
least one member, so n balances take at most n − 1. The 3/2 bound holds because
the pairs belong to a minimal plan, and the m balances they leave hold no
opposite pair: every zero-sum group among them has at least three members, so
they need at least 2m/3 payments, where the second plan makes at most m − 1.
Neither plan always wins: for −3, −3, −5, +6, and +5 the first takes four
payments and the second three, and for −14, −4, −16, −9, +20, +16, +18, −7, and
−4 the first takes six, the minimum, and the second seven.

## 8. Validation and errors

A builder's `build()` checks the entry on its own: names, positive amounts,
sums, currencies inside the entry, discounts, and tips. The group's `add_*` and
`replace_*` check it against the group, that its members exist and are not
archived, its category exists, and its cost is converted exactly when it is
foreign, and against the ledger's range. The group is unchanged when an error is
returned.

Each module has one error enum, none wraps another, and a function reports the
failure of its own module, so a caller that mixes modules uses its own error
type or `Box<dyn Error>`. Messages never repeat the rejected text, because
inputs include account numbers and contact details.

## 9. The serialised form

With the `serde` feature, `ExpenseGroup` and every type it stores serialise and
deserialise; `SavedExpenseGroup` only deserialises. A group serialises only its
inputs, never the derived totals:

```text
{
  "format": 4,
  "id": "…",
  "name": "Lisbon",
  "currency": "EUR",
  "language": "pt-PT",
  "members":    [{"id": "…", "first_name": "Ana", …}],
  "archived":   ["…"],
  "categories": [{"id": "…", "name": "Food"}],
  "expenses":   [{"id": "…", "name": "Dinner",
                  "amount": {"minor_units": 9000, "currency": "EUR"},
                  "payers": {"equal": ["…"]},
                  "split": {"whole": {"percentages": [["…", 5000], …]}},
                  "date": "2026-09-23",
                  "tip": {"value": {"percentage": 1000}, "distribution": "proportional"}}],
  "transfers":  [{"id": "…", "sender": "…", "receiver": "…", "amount": …, "date": "…"}]
}
```

- Rates and quantities are decimal text, which a reader that parses JSON numbers
  as doubles cannot round; percentages are basis points and parts hundredths;
  each share of a split is the array `[member, value]`.
- Entries name members and categories by identifier. Positions in the file's
  lists would halve the file, but two devices whose groups differ by one member
  would number the others differently, so entries of two files could not be
  compared or merged, as a sync does.
- What a reader can fill in is left out: absent optional fields, the built-in
  category, a tip equal to `TipRule::NONE`, a quantity of one, a discount's
  scope `line`, and an item's line totals.
- Loading checks the entries as the `add_*` methods do, in this order: members,
  categories, expenses, transfers, then the `archived` list, because an expense
  may reference a member archived after it was added. An identifier that two
  expenses or two transfers share is reported after every entry passed its own
  checks. Loading range-checks the totals once, after the last entry, since
  entries replay in the order of their identifiers and the sums in between can
  leave a range the group's never did. A damaged file is refused, never loaded
  inconsistently.
- Deserialising an `ExpenseGroup` reports a refusal as the deserialiser's error;
  deserialising a `SavedExpenseGroup` and calling `into_expense_group` reports
  it as an `ExpenseGroupError`, so an app can tell a newer file from a damaged
  one.
- A file of another `format` is refused as `UnsupportedFormat` rather than read
  with fields silently dropped. The reader stops at a `format` key it cannot
  read, which stands first in every file the library writes; the binding core
  reads a refused text again for the format alone, so a file whose keys were
  reordered names it too.

## 10. Account details

IBANs and usernames are held, printed, and serialised in clear text. `Debug` is
the exception: for an IBAN, a username, an email address, a phone number, and a
member it prints the kind of value and not the value, so a log holds no account
number or contact detail. IBANs are validated against the SWIFT IBAN Registry
(release 103): the country code, the country's length and structure, and the ISO
7064 mod-97 check digits, which must lie between 02 and 98.

**rlibphonenumber writes national numbers to the `log` facade at `trace` level**
while it parses them, and a library cannot turn a dependency's logging off
without global logger state. A binding or an app that installs a logger keeps
the `rlibphonenumber` target below `trace`.

Encryption at rest belongs to each platform's secure storage (Keychain,
Keystore, Web Crypto), which holds keys the library never sees.

## 11. Bindings

Every binding stands on `eranos-bindings`, in plain Rust, a glue crate for its
language's generator, and a hand-written layer: [BINDINGS.md](BINDINGS.md).

## 12. Async and concurrency

The library depends on no async runtime. A computation whose time grows with the
group is a cooperative future: it pends only by yielding, once per budget of
work that a `Pacer` counts, never after an amount of time, so it yields at the
same points on every device.

| Call | Between two yields |
| --- | --- |
| `ExpenseGroup::settlement_async`, while the exact solver fills its table | 2²¹ subsets times balances; no yield for 16 open balances or fewer |
| `ExpenseGroup::change_currency_async` | 1 024 entries |
| `SavedExpenseGroup::into_expense_group_async` | 1 024 members, categories, expenses, transfers, or archivings |

Each returns a `Cooperative`, which an executor awaits like any future and
`Cooperative::complete` runs to its end on the calling thread; the synchronous
calls are those completions. The greedy and direct strategies never yield. A
call writes nothing before its last yield, so one dropped at a yield changes
nothing. What is left after it, building a load's maps and giving each entry of
a currency change its rate, is a few steps an entry. The yield points cost the
exact solver 2 to 3 %, and nothing measurable elsewhere.

### The shared group

`SharedExpenseGroup` puts a group behind async-lock's read-write lock. The queue
of its waiters, event-listener, has its `std` feature on: without it, a spinlock
guards the queue. **A waker must not poll its call on the thread that wakes
it**, since the queue wakes it under that guard
([BINDINGS § 9](BINDINGS.md#kotlin)).

Its clones share one group. `read` and `write` wait for the lock, as
`Send + 'static` futures, and return guards that dereference to the group. Reads
run alongside each other; changes run alone, once the reads in progress are
done; while a change waits, new reads wait behind it, so a stream of reads
cannot starve a change. A guard keeps the lock across a yield, and a wait
dropped before the lock is granted takes nothing:

```mermaid
sequenceDiagram
    participant Settlement as settlement
    participant Read as read
    participant Lock as lock
    participant Change as change
    participant Later as later read
    Settlement->>Lock: shared lock
    Note over Settlement: yields
    Read->>Lock: shared lock
    Lock-->>Read: at once
    Change->>Lock: exclusive
    Note over Change: waits
    Later->>Lock: shared
    Note over Later: waits
    Settlement->>Lock: releases
    Lock-->>Change: granted
    Change->>Lock: releases
    Lock-->>Later: granted
```

### Drivers

| Future | Pends | Driven by |
| --- | --- | --- |
| a `Cooperative` | only by yielding | any executor, or `Cooperative::complete` |
| `SharedExpenseGroup::read` or `write` | while it waits for the lock | any executor, or `block_on`, which sleeps until the future is woken |

`complete` polls again as soon as a poll pends, with a waker that does nothing,
so it is reachable only through `Cooperative`: a future that waits for another
thread would keep the thread busy. On wasm, whose one thread `block_on` would
put to sleep with nothing left to wake it, neither it nor `read_blocking` and
`write_blocking` is compiled; a synchronous caller uses `try_read` or
`try_write`, which fail with `ExpenseGroupError::Busy`.

## 13. Key numbers

Release build on an Apple M4 Pro (`cargo bench -p eranos --features serde --bench '*'`):

| Operation | Size | Time |
| --- | --- | --- |
| `Adaptive` | 18 / 20 / 21 / 100 open balances | 1.0 ms / 4.2 ms / 0.7 µs / 3.8 µs |
| the exact solver in WebAssembly (Node 24), against native code | 16 / 18 / 20 open balances | 1.4 / 1.3 / 1.3 times as long |
| `Greedy` through the TypeScript package (Node 24) | 100 members | 0.05 ms, mostly crossing into JavaScript |
| `MinimumTransfers` | 12 / 16 / 20 / 24 open balances | 13 µs / 0.24 ms / 4.2 ms / 78 ms |
| `Greedy` | 100 / 1 000 members | 3.7 µs / 56 µs |
| `Direct` | 100 members sharing every expense (4 950 pairs) | 0.10 ms |
| add or remove an expense of six members | group of 10 000 expenses | ≈ 0.3 µs |
| read a member's totals | any | ≈ 7 ns |
| change the currency | group of 10 000 expenses | 2.4 ms |
| load a saved group from JSON | group of 10 000 expenses | 7.9 ms |
| the exact solver's work between two yields | 2²¹ subsets times balances | ≈ 0.4 ms |
| a currency change's work between two yields | 1 024 entries | ≈ 0.25 ms |
