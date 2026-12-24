# Testing

What the test suites check, and how to write one. [AGENTS.md](../AGENTS.md)
holds the gates, [DEVELOPMENT.md](DEVELOPMENT.md) every command.

## 1. What the tests claim

- **Money must add up.** Every test that divides an amount checks the parts
  against the whole; the properties check it for random inputs.
- **Numbers users see are pinned.** Hand-computed splits, the rounding rule,
  the FNV-1a tie rotation, and the serialised shapes are asserted literally,
  so a change to any of them fails a test before it changes what a group owes
  ([VERSIONING.md](VERSIONING.md)).
- **Incremental equals rebuilt.** A property test compares the group's totals
  with a full rebuild after random changes.
- **A refused or dropped call changes nothing.** Every error path leaves the
  group as it was, and so does each asynchronous call dropped at each of its
  yields, or cancelled there or while it waits for the lock.
- **The public API is tested as a caller uses it.** Integration tests and
  examples use only `eranos::…`; unit tests reach private items, and
  visibility is never widened for them.

Property tests (proptest) carry the invariants, and each has a hand-computed
companion that pins concrete numbers. The exact solver is checked against an
exhaustive search.

## 2. Ports of the examples

Every example of `crates/eranos/examples` has a port in each binding's
`examples` package, which follows it section by section through the
language's hand-written layer alone and prints its report byte for byte. A
test in `crates/xtask` holds every example to a port in every language. Every
text of a report is one the library writes
([BINDINGS.md § 5](BINDINGS.md#5-the-text-a-binding-shows)), so a byte that
differs is a value shown otherwise.

A port generates identifiers in its example's order: it uses its language's
generating form where the example calls a constructor with the plain name, and
the form that takes the identifier where the example calls a `with_id` twin.
Gate 9 keeps each example's report, and gate 19 runs every port on libraries
built with `sequential-ids` in `target/sequential`, and prints both versions
of the first line that differs. The Swift ports run on macOS, on a copy of the
package over the host library; the Kotlin ports run twice, over the Kotlin
package's bindings and over the Kotlin Multiplatform package's; and the C and
C++ ports run with `LeakSanitizer`, which macOS runs only when asked.

## 3. Helpers and fixtures

Helpers are plain functions at the top of the test file (`member(1)`,
`eur("12.00")`, `day()`); those that several subjects of a module share stay in
its `tests.rs`, or in the `main.rs` of an integration test. A test names
members, categories, and entries by identifiers it builds from text with `new`,
such as `member-001`, whose byte order is the order the test means. The tie
rotation hashes the text of an expense's identifier, so a test that pins which
member receives a leftover cent gives the expense one through
`Expense::builder_with_id`. An integration test builds its entries once and
clones them wherever two groups must be equal.

A test polls a future by hand: with `Waker::noop()` when only the pending
polls count, and with a counting waker when a wake-up must happen. It pins
where a computation yields (the exact solver's table of 16 balances fills in
one poll and that of 17 in two; a currency change of 2 100 entries yields
twice) and drops the future at each yield. A test that needs another thread
gives it 50 ms and bounds the number of polls instead of timing anything.

## 4. Writing a test here

- Every test module starts with a `//!` doc saying what its tests protect, and
  every test has a `///` doc stating what breaks in production if it
  regresses, not what the code does. In Python the docstrings say the same.
  Inside a test, each group of assertions gets a `//` line naming the case.
- Names are claims in snake_case. `a_*` and `the_*` declare one
  (`a_single_payer_is_owed_every_other_share`), `every_*` guards a whole set
  (`every_registry_example_validates`), `*_round_trips*` pairs encoding with
  decoding, and a claim has its other half
  (`a_zero_weight_never_receives_a_leftover_unit`). Only pytest needs the
  prefix `test_`.
- Tests are held to the library's clippy lints. `clippy.toml` allows
  unwrapping, expecting, panicking, and indexing inside `#[test]` functions
  and `#[cfg(test)]` modules; the helpers of an integration test declare the
  same exception once, at the top of their file, with `#![expect(...)]`.
- No `#[ignore]`: a test that does not run protects nothing. No
  `#[should_panic]`: the library returns errors. No snapshots: a wrong change
  would pass by rewriting the snapshot. No floating point near money, but as
  the input of a `from_f64`.

## 5. Coverage

Coverage is a diagnostic, never a gate, for the Rust code: `cargo xtask
coverage` ([DEVELOPMENT.md § 5](DEVELOPMENT.md#5-coverage-and-mutation-testing))
merges a run with every feature and one without the default features, since
each compiles code the other leaves out, with the foreign tests' runs on an
instrumented build of eranos-uniffi and eranos-capi. Every line, region, and
function is covered, so a gap is a missing test or dead code. The report leaves
out:

- the code the glue's proc macros write, for which rustc maps no coverage; the
  core's tests call every form of it;
- eranos-glue-macros, which runs inside the compiler; eranos-glue's tests
  measure what it calls;
- eranos-kmp and eranos-web, which compile eranos-uniffi's sources again;
- eranos-uniffi-bindgen, the generators, which no app loads;
- doctests, so an item that only its example covers shows as missed.

Three rules keep the coverage whole:

- **A reachable branch gets a test**, however extreme its input: an amount
  near `i64::MAX`, a crafted file, 63 balances for the exact solver's
  out-of-memory path.
- **A branch that cannot run is removed, not kept as a fallback.** A function
  whose failure is impossible becomes infallible, and a lossless integer
  conversion falls back with `unwrap_or_default()` and a comment saying why it
  cannot fail.
- **Generic functions stay small.** The report keeps the best single
  instantiation, so logic that every instantiation shares lives in a function
  that is not generic.

In the packages coverage is a gate, on the hand-written layer alone:

| Package | Held to 100 % | By |
| --- | --- | --- |
| Kotlin | lines and methods | Kover |
| Java | instructions, lines, and methods | JaCoCo |
| TypeScript | lines, branches, functions, and statements | c8 |
| Python | lines and branches | coverage.py |
| C and C++ | lines and functions, under `AddressSanitizer` and `UndefinedBehaviorSanitizer` | llvm-cov |

A line or a function of the C and C++ layers counts as run when any copy of it
ran, since each test file holds its own copies of the inline functions, and a
template has one for each instantiation.

In Python the last arm of an exhaustive `match`, `case _: assert_never(value)`,
is left out. The Kotlin Multiplatform package runs the Kotlin tests and
measures nothing.

The gates also print these, each with what no test ran, and hold none of them:

| Package | Printed | By |
| --- | --- | --- |
| Swift | lines and functions | llvm-cov of Xcode |
| Kotlin | branches | Kover |
| Java | branches | JaCoCo |
| C | branches | llvm-cov |

Swift's regions are not printed: 4 never run, two in each of `adding(_:)` and
`subtracting(_:)` of `Money`, which return what the library answers to a sum
that it always refuses.

The tests take every branch printed but 24 in Kotlin. Each is the arm that the
compiler adds to a `when` over a sealed type or an enum for a value of none of
its cases, and throws; Kover does not know that arm in the form in which Kotlin
2.5 writes it. `assertValue`, in Kotlin and Java, compares each class that
writes its equality out with an equal value, with one that differs in each
field, with `null`, and with an object of another type. Kover leaves out the
last comparison of an equality method when it compares references or a `Long`,
so the figure alone does not show that a test changes that field.

The C++ layer's branches are not printed: clang counts those of the comparisons
that the compiler writes and of a `switch` that names every case, which no test
can take.

## 6. Mutation testing

`cargo mutants --file <file>` changes the code one operator at a time and runs
every crate's tests against each change; a mutant that survives is a change no
test noticed. It is an occasional audit, one file at a time, and matters most
for `eranos-money/src/allocation.rs`, `eranos-expense/src/resolution.rs`, and
`eranos-settlement/src/minimum.rs`. An audit of `eranos-core` also runs once
with `--no-default-features`, to reach the clock-based generator.

## 7. Benchmarks

`benches/settlement.rs` times every strategy on groups of growing size,
`benches/ledger.rs` adding, replacing, and removing one expense in a group of
10 000, and `benches/expense_group.rs` a currency change and loading a saved
group. The timings of [ARCHITECTURE § 13](ARCHITECTURE.md#13-key-numbers) come
from them.

## 8. What to run for a given change

The gates of [AGENTS.md](../AGENTS.md#gates-before-committing) run for every
change, and besides them:

| Change | Run |
| --- | --- |
| rounding, allocation, conversion | `cargo mutants --file crates/eranos-money/src/allocation.rs` |
| a settlement strategy | `cargo bench -p eranos --bench settlement` |
| the ledger or group mutations | `cargo bench -p eranos --bench ledger` |
| a currency change or loading | `cargo bench -p eranos --features serde --bench expense_group` |
| serialised shapes | nothing more, but update [VERSIONING.md](VERSIONING.md) if older files stop loading |
| an example's report | `cargo xtask examples <example>`, and change each port with it |
| a record or a call of the core | `cargo xtask generate`, before the gates |
