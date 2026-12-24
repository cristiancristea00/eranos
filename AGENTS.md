# eranos: contributor notes

The conventions and the gates, for contributors and coding agents.
`README.md` says what the library does, `docs/ARCHITECTURE.md` how it is
built, `docs/BINDINGS.md` how it reaches each language, `docs/DEVELOPMENT.md`
holds every command and change recipe, `docs/TESTING.md` the test suites, and
`docs/VERSIONING.md` what the version number promises. `CLAUDE.md` and
`GEMINI.md` are symlinks to this file.

## Commit messages

[Conventional Commits v1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

```text
<type>(<optional scope>)<!>: <lowercase description, imperative, ≤72 chars>

<optional body: what and why>

<optional footers, e.g. BREAKING CHANGE:>
Signed-off-by: <committer name> <<committer email>>
<optional Co-Authored-By: footers>
```

- Types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `build`, `ci`,
  `perf`, `style`.
- Scopes: one per internal crate, `core`, `calendar`, `money`,
  `payment-account`, `contact`, `member`, `category`, `ledger`, `expense`,
  `settlement`, `transfer`, `expense-group`; `bindings` for the binding core;
  `glue` for the model of its calls and records, the code written from it,
  and its proc macros; `uniffi` for the UniFFI glue and its generators;
  `swift`, `kotlin`, `java`, `python` for those packages; `web` for the
  WebAssembly glue and the TypeScript package; `kmp` for the Kotlin
  Multiplatform glue and package; `capi` for the C glue and the C and C++
  packages; and `serde`, `docs`, `examples`, `build`, `xtask`. A change to
  the facade alone, or to several crates, takes no scope.
- A breaking change appends `!` and adds a `BREAKING CHANGE:` footer.
- One commit per concern, its body prose in full sentences.
- Every commit is signed off, as `git commit -s` does.
- The version moves with the commit it describes: `[workspace.package]
  version` in `Cargo.toml`, and the TypeScript and Python packages' versions,
  which a test holds to it. What bumps what:
  [docs/VERSIONING.md](docs/VERSIONING.md).
- Never commit or push without being asked.

## Gates before committing

`cargo xtask gates` runs these, in this order, and stops at the first that
fails. Each item starts with its first command; a test in `crates/xtask`
holds the list to the code.

1. `cargo fmt --all --check`
2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
3. `cargo clippy --workspace --all-targets --no-default-features -- -D warnings`
4. `rustup target add <the mobile and wasm targets>`, then clippy on `--lib`
   for them, with every feature and without the default ones, as in CI's job;
   eranos-capi, whose worker thread blocks, is left out for wasm.
5. `cargo test --workspace --all-features`
6. `cargo test --workspace --no-default-features`
7. `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps --all-features`
8. `cargo tree --workspace --all-features --edges normal,features --invert async-lock --prefix none`,
   which must show no line `async-lock feature "…"`: with `std`, the lock
   would gain blocking methods that read the clock.
9. `cargo run --quiet --package <package> --all-features --example <name>`
   for every example of every package; gate 19 compares with the reports.
10. `cargo build --package eranos-uniffi`, the library the generators read.
11. `cargo run --quiet --package eranos-uniffi-bindgen --bin <generator> -- generate <arguments>`,
    which writes the Swift, Kotlin, Java, and Python sources into
    `target/uniffi`; generated sources are never committed.
12. `rustup target add <every Apple target>`, on macOS, then the Swift
    package: the `XCFramework`, the tests, SwiftLint, and DocC.
13. `rustup target add <every Android target>`, then the Kotlin package: the
    Android libraries, the tests with every line covered, ktlint, detekt, the
    API check, and Dokka.
14. `cp -R target/uniffi/java/eranos/internal bindings/java/src/generated/java/eranos`,
    then the Java package: google-java-format, the tests with every line
    covered, Javadoc, and the JAR.
15. `rustup target add wasm32-unknown-unknown`, then the TypeScript package:
    Prettier, ESLint, `tsc`, the tests with every branch covered, TypeDoc,
    and the bundle.
16. `sh gradlew --warning-mode=fail :eranos:jvmTest`, which runs the Kotlin
    package's tests over eranos-kmp's bindings, then the rest of the Kotlin
    Multiplatform package.
17. `cargo build --package eranos-capi`, then the C and C++ packages: the
    generated headers, the tests under the sanitisers with every line and
    function covered, clang-format, clang-tidy, and Doxygen.
18. `cp target/uniffi/python/eranos.py bindings/python/src/eranos/_internal`,
    then the Python package: Ruff, ty, the tests with every branch covered,
    and Sphinx.
19. `cargo build --package eranos-uniffi --features sequential-ids`, then
    every language's ports of the examples on libraries whose identifiers
    count up: each report must equal its example's from gate 9, byte for byte.

A single commit passes every gate before it is made. A series runs `cargo
xtask lint all` before each commit and every gate once after the last, and
fixes what they find in a commit of its own. `cargo xtask gates --rust` runs
gates up to the examples', gate 9, `cargo xtask gates --language <language>`
every gate of one package, and `cargo xtask test`, `lint`, and `examples` one
language's part. CI runs the Rust part on every push, with the gates of each
package that the push can break
([docs/DEVELOPMENT.md § 6](docs/DEVELOPMENT.md#6-continuous-integration)).

Clippy findings are fixed, not silenced. `[workspace.lints]` in `Cargo.toml`
gives each lint's reason, and `clippy.toml` the exceptions: what a test needs
to fail loudly, the size of the library's largest error, set one byte above it
so that growth reports again, and the crates a dependency's graph lists twice.
Any other exception is an `#[expect(lint, reason = "...")]` at the narrowest
scope; `#[allow]` is itself an error. Every crate forbids unsafe code but the
four glue crates: an `#[expect]` names eranos-capi's one `unsafe impl Send`
and each `unsafe impl FfiConverter` that the three UniFFI crates share.

## Conventions

- **Names are full words**: `error`, `amount`, `participants`, in locals,
  parameters, closures, tests, and serialised fields. Only id, iban, iso,
  uuid, utc, ffi, fnv, bcp, json, url, api, io, os, cpu, and ui stay short;
  `max` and `min` are words. Enum members are PascalCase, but UPPER_CASE in
  TypeScript, C, and C++, and lowerCamelCase in Swift, as their linters ask.
- **Python passes arguments by keyword.** A function or a dataclass with two or
  more parameters takes them by keyword only, but for a date and a time, whose
  order ISO 8601 gives. A single argument that the function's name explains
  stays positional, unless it is `True`, `False`, `None`, or a number.
- **The constant comes first in a comparison** with a value that is not
  constant, and an ordering operator is mirrored: `0 == count`,
  `nullptr != value`, `0 < amount`, `MAX_SCALE < scale`. This holds in every
  language but Python, where Ruff's `SIM300` and PEP 8 ask for the other
  order. ESLint's `yoda` checks TypeScript; the rules of Error Prone and
  SwiftLint that ask for the opposite are off.
- **Amounts are never floats** but `i64` minor units. A double enters once,
  through the `from_f64` of `Money`, `Percentage`, `Parts`, `Quantity`, or
  `ExchangeRate`, which every binding calls. Every division goes through
  `eranos_money::allocation::allocate`, every conversion through
  `ExchangeRate::convert`, every percentage through
  `allocation::apply_basis_points`, and every fractional quantity through
  `allocation::apply_ten_thousandths`, so parts add up and rounding is the
  documented rule: largest remainder, and half away from zero.
- **Library code does not panic.** `unwrap` and `expect` warn but in tests
  and constant initialisers; arithmetic on amounts is checked and becomes an
  error. The invariant that rules a failure out is written next to the code.
- **The library reads no clock, touches no file, and holds no global
  state**, with three exceptions:
  - Generating an identifier reads the clock and the system's random source
    (UUID v7), under one lock in `eranos-core` that keeps them in creation
    order. With `sequential-ids`, for examples and tests, it takes the next
    value of a counter. Loading a saved group generates none.
  - Phone-number validation reads rlibphonenumber's `PHONE_NUMBER_UTIL`, a
    `LazyLock` that decodes the embedded metadata once.
  - The lock of `SharedExpenseGroup` is async-lock without `std`, which would
    bring methods that read the clock. event-listener below it has `std` on,
    since it guards its queue with a spinlock without it.
- **Async calls are cooperative.** A computation whose time grows with the
  group is an `async fn` that reports its work to a `Pacer`; its public form
  returns it in a `Cooperative`, and the synchronous method is its
  `.complete()`. It writes nothing to the group before its last yield, so a
  dropped call changes nothing. A future that can wait for a lock is never a
  `Cooperative`: `complete` would spin on it
  ([docs/ARCHITECTURE.md § 12](docs/ARCHITECTURE.md#12-async-and-concurrency)).
- **A group changes in one way**: validate the entry, resolve it, apply the
  `Change` to the ledger, which takes it whole or refuses it whole, and drop the
  cached settlements if a balance or a debt between two members moved. Only
  `Ledger::move_category`, which moves a removed category's totals, writes
  otherwise. A property test checks the totals against a full rebuild.
- **The public API grows additively.** Fields are private; entities have
  builders and `to_builder`; public enums are `#[non_exhaustive]`; getters
  have no `get_`. Each crate has one `#[non_exhaustive]` thiserror enum in
  `src/error.rs` (two in payment-account and expense-group), whose messages
  are lowercase, without a full stop, and never echo the text they refused,
  which may be an account number. No error wraps or converts into another.
  Every public type is `Send` and `Sync` and joins the list in `tests/api.rs`.
- **Crates depend downwards**, in the order of
  [docs/ARCHITECTURE.md § 2](docs/ARCHITECTURE.md#2-crate-order), and on the
  facade only as a dev-dependency, for the doc examples. Logic lives in the
  crate that owns its data; what another crate calls is a documented public
  item there, and the facade re-exports only what callers use, with
  `#[doc(inline)]` in its module and `#[doc(no_inline)]` at its root:
  machinery such as `Ledger`, and the conversion traits by which another crate
  matches a non-exhaustive enum without a wildcard, stay out of it. No
  `#[doc(hidden)]`, no glob re-export, and nothing public for tests. Doc
  examples use `eranos::` paths, unit tests `crate::` and `eranos_<crate>::`
  ones, since the facade would link a second copy of the crate. No
  dev-dependency enables a feature. The recipe is
  [docs/DEVELOPMENT.md § 3.9](docs/DEVELOPMENT.md#39-a-crossing-between-crates).
- **A builder starts complete.** `builder`, or a variant of it such as
  `builder_from_payment`, takes every required value; a type without a builder
  has `new`. A constructor of an entity comes in two forms: the plain one
  generates the identifier at the call, `Member::builder(first_name)`, and is
  a one-line call of its twin, which takes it first,
  `Member::builder_with_id(id, first_name)`. `build` generates nothing, and
  the last call of a setter wins.
- **A value with meaning is a named struct**, in every language, its tests,
  and the tools: never a tuple, a Kotlin `Pair`, or a positional array. Tuples
  stay where a standard API hands them out and the code takes them apart at
  once, where one `let` binds several names, and in single-field newtypes.
- **Fields follow one order**: `format` and `id`; then the order a standard or
  the domain fixes (year, month, day; amount before currency); then the
  required fields as a sentence names them, what it is, how much, who, how,
  and when, a derived field after its source; then the optional ones in the
  same order; then collections; and alphabetical order for what is left.
  Constructor arguments, literals, patterns, saved keys, and tables follow the
  declaration; a `parse` takes its text first. A type whose declaration order
  is its sort order derives `Ord`.
- **Accessors follow their fields**: constructors and constants first, then
  for each field its getter, its other readers, and its setters, and last the
  methods that read several fields, such as `build`.
- **Variants follow the domain**, or else the default or simplest comes first:
  `Split` is equal, parts, percentages, then amounts. The arms of a `match`
  and lists of every variant follow the declaration, a catch-all last. Error
  variants are grouped by subject, a range failure last.
- **Serialised data outlives releases.** A new field gets
  `#[serde(default)]`; a type with invariants deserialises through its
  validating constructor, with `eranos_core::deserialise_through!`, and one
  whose form is its text with `eranos_core::serde_text!`; a change older
  readers cannot accept bumps `FORMAT` in `eranos-expense-group`.
- **Doc comments follow rustdoc**: a one-sentence summary, then `# Errors`,
  `# Panics`, and `# Examples`. Examples use `?`, never `unwrap`. Types are
  intra-doc links, and a link to a crate above is plain text.
- **Every fence in README.md has a language tag**, since the README compiles
  as a doctest and an untagged fence as Rust.
- **Comments state constraints, never history**: no "now", "used to", or "no
  longer" about the code. A regression witness in a test may record the
  failure. No comment quotes a timing or a machine: sizes, counts, and
  complexity instead. The measurements are in
  [docs/ARCHITECTURE.md § 13](docs/ARCHITECTURE.md#13-key-numbers).
- **Prose says what it means**: the literal phrase, no metaphor, no emphasis
  in capitals, no reassurance, no signposting. One home per topic, and one
  sentence and a link elsewhere.
- **British English with the Oxford comma**, in prose and in every identifier
  we own, with -ise: organise, serialise, licence, artefact. Names of other
  code keep theirs: `Serialize`, `actions/upload-artifact`.
- **Tests are claims.** Unit tests live in `<module>/tests.rs`, and those of
  several subjects in `<module>/tests/<subject>.rs` below it; every test
  module has a `//!` doc and every test a `///` doc that says what breaks in
  production; names read as claims,
  `an_archived_member_keeps_history_but_joins_no_new_expense`, and start with
  `test_` in Python alone. No `#[ignore]`, no `#[should_panic]`, no snapshots
  ([docs/TESTING.md](docs/TESTING.md)).

### Deliberate choices

- Every directory module uses the `foo.rs` and `foo/` form, never `mod.rs`.
- `.cargo/config.toml` holds only the `xtask` alias: a build flag there, such
  as `target-cpu=native`, would make the mobile and web builds non-portable.
- Every internal crate dev-depends on the facade so its doc examples read as
  callers write them. Cargo allows the cycle; its cost, that testing one
  crate builds them all, is measured in
  [docs/DEVELOPMENT.md § 2](docs/DEVELOPMENT.md#2-building-and-testing).

## Verification habits

- A change to rounding, allocation order, the tie rotation, or conversion
  changes stored shares and must fail a pinned test first; read
  [docs/VERSIONING.md](docs/VERSIONING.md) before you change one.
- Run the tests with `--all-features` and with `--no-default-features`: each
  compiles code that the other leaves out.
- `cargo xtask coverage` is a diagnostic, never a gate. A gap is a missing
  test, or a branch that cannot run, which is restructured away
  ([docs/TESTING.md § 5](docs/TESTING.md#5-coverage)). `cargo mutants --file
  <file>` says whether a test would notice that a line is wrong.
- Benchmarks are wall-clock timings: run
  `cargo bench -p eranos --features serde --bench '*'` on an idle machine, and
  update ARCHITECTURE § 13 and the prose that cites it together.
