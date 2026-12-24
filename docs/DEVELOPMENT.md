# Development

Every command and change recipe. The conventions and gates are in
[AGENTS.md](../AGENTS.md), the design in [ARCHITECTURE.md](ARCHITECTURE.md),
and the test suites in [TESTING.md](TESTING.md).

## 1. Prerequisites

- **rustup**, from [rustup.rs](https://rustup.rs): `rust-toolchain.toml` pins
  the stable channel, and the first `cargo` command installs its components.
- **Homebrew tools**: `brew bundle --file Brewfile.develop` installs every
  toolchain and linter the gates run, and cargo-llvm-cov and cargo-mutants.
  `cargo xtask doctor` prints each tool with the version found, and for a
  missing one what installs it.
- **Paths**: the JDK, Node 24, and LLVM are keg-only, the Android tools look
  for their SDK, and Xcode's clang has no clang-tidy:

  ```sh
  export JAVA_HOME="$(brew --prefix openjdk@25)/libexec/openjdk.jdk/Contents/Home"
  export ANDROID_HOME="$(brew --prefix)/share/android-commandlinetools"
  export LLVM_HOME="$(brew --prefix llvm)"
  export PATH="$(brew --prefix node@24)/bin:$LLVM_HOME/bin:$PATH"
  ```

- **Android SDK packages**, once, after accepting their licences:

  ```sh
  sdkmanager --licenses
  sdkmanager "platform-tools" "platforms;android-36" "platforms;android-37.0" "build-tools;36.1.0" "ndk;30.0.16248370"
  ```

- **Xcode**, for the Swift package and every Apple target.

## 2. Building and testing

```sh
cargo xtask gates                                # every commit gate, in order
cargo xtask gates --rust                         # the gates up to the examples', with no binding's toolchain
cargo xtask gates --language python              # every gate of one language's package, as CI runs them
cargo xtask doctor                               # every tool the gates run, with its version or how to install it
cargo xtask test python                          # one language's tests, after building what they read
cargo xtask lint c                               # one language's format checks and linters, likewise
cargo xtask format all                           # every language's formatters, applied
cargo xtask examples grand_tour --language web   # one example and its ports in one language, compared
cargo xtask package python                       # one language's release packages, into target/packages/<language>
cargo xtask generate                             # the C glue's bridge, from the binding core
cargo xtask clean --dry-run                      # what clean would remove: target/ and every ignored path
cargo xtask clean --caches                       # those, and the caches the gates fill outside the repository
cargo test --workspace --all-features            # every Rust suite, doctests included
cargo test -p eranos-money --lib allocation      # one module's unit tests
cargo test -p eranos --test scenarios            # one integration suite
```

A language is `c`, for the C and C++ packages, `java`, `kmp`, `kotlin`,
`python`, `rust`, `swift`, `web`, for the TypeScript package, or `all`, which
leaves Swift out where the machine does not build for Apple platforms.

A change to a record or a call of the binding core needs `cargo xtask
generate`, which writes the C glue's bridge
([BINDINGS.md § 8](BINDINGS.md#8-the-glue-crates)); a test of xtask fails until
it runs.

`cargo xtask package` builds in release what an app consumes:

| Language | What `target/packages/<language>` holds |
| --- | --- |
| `swift` | a copy of the Swift package over an `XCFramework` for every Apple target, which an app adds as a local package |
| `kotlin` | both Android libraries, and the JVM's JARs beside the host library, which JNA loads from the directory `jna.library.path` names |
| `java` | the JAR beside the host library, which the JVM loads from the directory `java.library.path` names |
| `kmp` | the Android libraries and the JVM's JARs beside the host library; an Apple target's layer reaches an app through a publication, which the packages do not make |
| `web` | the npm package's tarball |
| `c` | `lib`, the static and the shared library, and `c` and `cpp`, each package's `include` and `generated` |
| `python` | the wheel for the host, which maturin builds |

The release builds of every target take about 10 GB beside the gates' builds,
and those about 36 GB in `target/` and 5 GB in the packages' directories.
`clean` removes both, with every path the repository's `.gitignore` files
ignore but `local.properties` and `.DS_Store`. `--caches` also empties uv's,
npm's, SwiftPM's, Gradle's, Kotlin/Native's, and cargo's caches, about 11 GB,
which the machine's other projects share. Run it with no build running.

A warm run of the gates on an Apple M4 Pro:

| Gates | Warm | Most of it |
| --- | --- | --- |
| 1–9, the Rust checks, the target lints, and the examples | 28 s | the two test runs, 10 s and 11 s |
| 10–11, the host library and its sources | 4 s |  |
| 12, the Swift package | 56 s | the analyser, 28 s, and the examples' clean build, 15 s |
| 13–16, the Kotlin, Java, TypeScript, and Kotlin Multiplatform packages | 32 s | the TypeScript package, 12 s |
| 17, the C and C++ packages | 81 s | clang-tidy, 24 s on the C tests and ports and 47 s on the C++ ones |
| 18, the Python package | 4 s | Sphinx, 2 s |
| 19, the ports | 85 s | the C++ ports' builds, 48 s |

Every internal crate's tests link the facade, so testing one crate builds the
whole library: after touching a file of eranos-money, its unit tests take
2.1 s to rebuild, where a library of one crate would take 1.1 s.

To work on one package, let the gates build what it reads once, then use its
own commands in its directory. `cargo xtask test <language>` prints each
command it runs.

```sh
# bindings/swift
swift test
swift run --package-path examples settling_up
swiftlint lint --strict

# bindings/kotlin, and bindings/kmp with :eranos:jvmTest
./gradlew :eranos:test
./gradlew :eranos:apiDump        # after a change to the layer's API
./gradlew :eranos:koverHtmlReport
ktlint --format --relative '**/*.kt' '**/*.kts' '!generated/**' '!**/build/**'

# bindings/java
./gradlew test
./gradlew format

# bindings/typescript: the first two write src/internal again after a change to the glue
cargo build -p eranos-web --target wasm32-unknown-unknown --lib
uniffi-bindgen-react-native build wasm2 --config ubrn.config.yaml --no-wasm-build
npm test
npm run format

# bindings/python
uv run pytest
uv run ruff check                # applies the fixes it can
uv run ruff format
uv run ty check

# bindings/c and bindings/cpp
diplomat-tool cpp generated --entry ../../crates/eranos-capi/src/lib.rs
build/tests                      # once cargo xtask test c built it
```

The Kotlin and Java tests load the library from `target/debug` unless
`-Peranos.library=<directory>` names another. A port run by hand prints random
identifiers, since only the gates' build of the library counts them up.

## 3. Making a change

A change that reaches the bindings goes through these places, in this order.
Each layer's tests hold its coverage, so a place that is missed fails a gate.

| Language | Entries and values | Totals and strategies | Failures | Group calls |
| --- | --- | --- | --- | --- |
| Binding core, `crates/eranos-bindings/src` | `expense.rs`, `member.rs`, `transfer.rs` | `ledger.rs`, `settlement.rs` | `error.rs` | `calls.rs` |
| Swift, `Sources/Eranos` | `Entries/`, `Values/` | `Totals/Totals.swift` | `Errors/Failures.swift` | `ExpenseGroup/` |
| Kotlin and Kotlin Multiplatform, `eranos/src/main/kotlin/eranos` | the class's file | `Totals.kt` | `Failures.kt` | `ExpenseGroup.kt` |
| Java, `src/main/java/eranos` | the class's file | `SettlementStrategy.java` | `<Module>Failure.java`, `EranosException.java` | `ExpenseGroup.java` |
| TypeScript, `src` | `entries.ts` | `totals.ts` | `errors.ts` | `expense_group.ts` |
| Python, `src/eranos` | `_entries.py` | `_totals.py` | `_errors.py` | `_expense_group.py` |
| C, `include/eranos` | `expense.h`, `members.h`, `transfer.h` | `totals.h` | `failures.h`, `error.h` | `expense_group.h` |
| C++, `include/eranos` | the same, as `.hpp`, and `detail/conversions.hpp` | `totals.hpp` | `failures.hpp` | `expense_group.hpp` |

The UniFFI copies of the core's records, enums, and failures are written from
their `#[mirrored]` definitions, and `cargo xtask generate` writes the C
bridge's. Kotlin's `./gradlew :eranos:apiDump` records the new API. Apps match
the layers' enums exhaustively, so a new case is breaking in every one
([VERSIONING § 2](VERSIONING.md#2-what-moves-the-number)).

### 3.1 A new split method

1. Add the variant to `Split` in `crates/eranos-expense/src/split.rs`, a
   constructor, its rules in `Split::validate`, and its weights in
   `Split::divide`. Every division goes through `allocate`; a method that
   weights cannot express needs an exact division of its own that adds up to
   the total. `divide` trusts `validate`: an empty split divides into no
   shares and all-zero weights split equally, so `validate` refuses both.
2. Add its method to `FromSplit`, in variant order, and its arm to
   `from_split`; every implementation then fails to build until it handles it.
3. Pin it with a hand-computed case in `split/tests.rs` and in
   `tests/scenarios.rs`, and add it to the recipes of `tests/properties.rs`.
4. Carry it through the bindings, and document it in ARCHITECTURE § 3.

### 3.2 An ISO 4217 amendment

The codes, minor units, and names come from `iso4217-static`, pinned exactly,
which is generated from
[the list SIX Group publishes](https://www.six-group.com/dam/download/financial-information/data-center/iso-currrency/lists/list-one.xml).

1. Move the pin and build without `--locked`.
2. Run `cargo test -p eranos-money --lib currency`. It names the codes to add
   to `currency_code/iso4217.rs` and a changed minor unit; a code the release
   dropped fails the build at its constant.
3. Update the list, `CURRENCY_COUNT`, the pinned decimal places, and the
   publication date in [ARCHITECTURE.md § 4](ARCHITECTURE.md#4-money-and-rounding).

An added code is a `feat`; a removed one, or a changed minor unit, is
breaking.

### 3.3 An IBAN registry update

`crates/eranos-payment-account/src/iban/registry.rs` is generated from the
text file of the
[SWIFT IBAN Registry](https://www.swift.com/standards/data-standards/iban-international-bank-account-number),
which swift.com refuses with 403 unless the request carries browser-like
headers.

The file is tab-separated and transposed: one row per data element, one column
per country after the label. Row 3 holds the country code, row 9 the BBAN
structure, row 20 the IBAN length, and row 22 the example in electronic
format; rows 27 onwards hold multi-line quoted cells, so read only the first
26. The lines end in CRLF: strip the carriage return, or the last country's
cells keep it.

1. Regenerate `COUNTRIES` and `EXAMPLES`, in code order, and the release number
   in the header.
2. Check each changed structure against the PDF of the same release, since the
   text file has had errors: release 98 left out PK, release 99 gave IQ's
   positions as spreadsheet dates, and release 103 gives CZ one BBAN structure
   (`4!n16!n`, used here) and a differently split IBAN structure.
3. Run `cargo test -p eranos-payment-account --lib iban`.

A country added is a `feat`. A changed length or structure can refuse stored
IBANs, so it is breaking.

### 3.4 A new settlement strategy

1. Add the variant to `SettlementStrategy`, with its algorithm, cost, and
   guarantee in its doc comment, and to `SettlementStrategy::all()`; the
   property tests then check that its plans clear every balance.
2. Implement it as `pub(super) fn settle(…) -> Vec<Flow>` in a file of its own
   in `crates/eranos-settlement/src`, and dispatch to it in `settle_paced`. A
   strategy whose time grows faster than its input is an `async fn` that
   reports its work to a `Pacer`, as `minimum.rs` does.
3. Add its cache slot to `Settlements`, and its method and arm to
   `FromSettlementStrategy`.
4. Carry it through the bindings, each with a round trip that reaches its
   conversions.
5. `grand_tour` prints every strategy's plan: change each port with it.
6. Benchmark it in `benches/settlement.rs` and record the timing in
   ARCHITECTURE § 13.

### 3.5 A new field on an entity

1. Add the private field, a getter, and a builder setter, where the orders of
   [AGENTS.md](../AGENTS.md) put them, in the builder and the `*Record` struct
   too. An optional field takes `impl Into<Option<Value>>`; a field with a
   default takes the value itself; an optional text takes the text, trims it,
   treats blank text as absent, and has a `clear_` method.
2. Validate it in `build()`, or in `ExpenseGroup::check_*` when the rule
   depends on the group.
3. With `serde`, add `#[serde(skip_serializing_if = …)]` for an optional field
   and `#[serde(default)]` in the `*Record` struct, and pin the shape in
   `tests/persistence/shape.rs`.
4. Carry it through the bindings: the core record's conversions both ways, and
   in each layer the type, its conversions both ways, and, where the layer
   writes them out, its copy, equality, hash, text, and builder. TypeScript's
   input interface takes the field as optional when it has a default.

### 3.6 A new error variant

1. Add the variant to its crate's `error.rs`, in the group of its subject, and
   its method and arm to the enum's conversion trait. Add a case to the
   `conversion_test!` of `error/tests.rs` and the message to
   `tests/errors.rs`, and name the variant in every `# Errors` it concerns.
2. Carry it through the bindings: each layer's conversion fails to build, or
   its test fails, until the case is there with what it holds.
3. A new error type is a new case of the core's `EranosError`, with a failure
   enum marked `#[mirrored]` and named in `mirrors!` in `mirrors.rs`; Java's
   conversion table in `EranosException.java` and Python's `_ERRORS` register
   it.

A variant is a `feat` in Rust, where the enums are `#[non_exhaustive]`, and
breaking in the bindings.

### 3.7 A lint exception

Fix the finding when there is any way to. Otherwise suppress it at the
narrowest scope with the reason beside it, and take a rule that contradicts a
convention everywhere out of the linter's configuration, with the reason there:

| Linter | Suppression |
| --- | --- |
| Clippy | `#[expect(clippy::lint_name, reason = "...")]`, or `[workspace.lints]` |
| detekt | `@Suppress("RuleName") // reason`, or `detekt.yml` |
| Error Prone, `-Xlint` | `@SuppressWarnings("CheckName")`, with the reason in a comment above |
| ESLint | `// eslint-disable-next-line <rule> -- <reason>` |
| Ruff | `# ruff: ignore[rule-name]`, with the reason above, or `per-file-ignores` |
| ty | `# ty: ignore[rule]`, with the reason above |

A duplicate crate that `multiple_crate_versions` reports, and that only a
dependency's release can remove, goes into `allowed-duplicate-crates` in
`clippy.toml` with the upstream issue. `large-error-threshold` sits one byte
above the size of the library's largest error, `ExpenseGroupError`: a change
that grows it, or the binding core's `EranosError` past it, whose cases cannot
box what they hold, moves the threshold in the same commit.

### 3.8 A libphonenumber metadata release

`rlibphonenumber` embeds libphonenumber's numbering plans and is pinned
exactly. It [follows each release](https://github.com/vloldik/rlibphonenumber/releases)
within days, and Dependabot opens only security updates, so check by hand.

1. Move the pin, run `cargo update -p rlibphonenumber`, and read the
   `Cargo.lock` diff for a crate in two versions.
2. Run the gates; `every_regions_example_numbers_are_accepted` compiles every
   region's patterns.
3. Raise the minor version and commit as `build(contact)!:`, with a
   `BREAKING CHANGE:` footer naming the metadata versions.

### 3.9 A crossing between crates

When code in one crate needs something another holds:

1. Move the logic to the crate that owns its data. A match on another crate's
   `#[non_exhaustive]` enum would need a wildcard arm that never runs, so a
   crate that tells every variant apart implements the enum's conversion trait
   (`FromSplit`, `FromCost`, and the like): one method per variant, and a
   provided `from_…` that matches in the enum's own crate.
2. Otherwise make it a documented public item of its crate, and re-export it
   in the facade only if callers need it.
3. A crate never depends on a crate above it: the code belongs in the crate
   above, or that crate passes what it needs.
4. Compare `target/doc/eranos/all.html` with the one before the change: the
   facade's API changes only by what the change adds.

### 3.10 A new group method

1. Add it to `ExpenseGroup` in `crates/eranos-expense-group/src/lib.rs`, under
   the section of the field it reads or changes. A method whose time grows with
   the group is an `async fn` named `<name>_async` that reports its work to a
   `Pacer`, returned in a `Cooperative`, with the synchronous method as its
   `.complete()`; it writes nothing before its last yield.
2. Forward it in the trait `ExpenseGroupCalls` of `calls.rs` in the binding
   core. It takes the group first, as `&ExpenseGroup` or `&mut ExpenseGroup`,
   which decides the lock, and answers with a `Result` when it can fail. Every
   form on the group, the reader, and the writer is written from it, in the
   core, the UniFFI glue, and the C bridge. A call whose asynchronous form
   yields while it holds the lock names a hand-written body with
   `#[async_body = expense_group::<name>]`.
3. Add both forms to each layer's group, a read to its reader, and the call to
   its writer, named as the layer names the others: overloaded by `async` in
   Swift, `…Blocking` in Kotlin, `…Async` in Java, `…Sync` in TypeScript,
   `…_async` in Python, and `…Async` in C and C++. A call that takes optional
   text has a `clear_` twin in C.
4. Test the conversion in `calls/tests.rs`, both forms in the core's
   `expense_group/tests/changes.rs`, or `reads.rs` for a read, and the call in
   each layer's tests.

## 4. Examples and benchmarks

```sh
cargo run -p eranos --example quickstart
cargo run -p eranos --features serde --example persistence
cargo bench -p eranos --features serde --bench '*'  # everything; minutes
cargo bench -p eranos --bench settlement -- --quick  # a fast sanity pass
cargo bench -p eranos --bench ledger -- "replace"    # one benchmark by name
cargo bench -p eranos --features serde --bench '*' -- --save-baseline main
cargo bench -p eranos --features serde --bench '*' -- --baseline main
```

Timings are wall-clock: run them on an idle machine before quoting them.
`--bench '*'` leaves out the library's own test harness, which refuses
criterion's options.

## 5. Coverage and mutation testing

```sh
cargo xtask coverage                                                              # the Rust tests and the binding glue, in one report
cargo llvm-cov report --ignore-filename-regex eranos-glue-macros/ --html --open   # the same report as HTML
cargo mutants --file crates/eranos-money/src/allocation.rs
```

`cargo xtask coverage` needs what the gates need. It builds into
`target/llvm-cov-target`, so the gates' builds stay as they are, and a run
takes about 2 minutes once the first has built everything. What it measures
and why: [TESTING.md § 5](TESTING.md#5-coverage). A single `--all-features`
run would report the clock-based identifier generator as absent rather than
missed, so its total would still read 100 %.

## 6. Continuous integration

The workflows in `.github/workflows` run on every branch push and on pull
requests from forks. Each can be dispatched by hand.

| Workflow | What it runs | Besides pushes |
| --- | --- | --- |
| `ci.yml` | formatting, clippy, rustdoc, the check of async-lock's features, and the target lints; the tests on Linux, macOS, and Windows, for each feature set by itself; every example, and each benchmark once in test mode | |
| `bindings.yml` | `cargo xtask gates --language` for each package that the change can break, and the C and C++ tests compiled by GCC 14, which backs the packages' GCC floors | every package, weekly |
| `coverage.yml` | `cargo xtask coverage` on macOS, as a page and as llvm-cov's report with regions, each kept for 7 days | weekly |
| `audit.yml` | `cargo deny check advisories sources`, when the crates or the rules change | daily, and on a pull request a review of the dependencies it adds |
| `workflows.yml` | actionlint, shellcheck, zizmor, and the check of `actions.lock`, when `.github` changes | |
| `codeql.yml` | CodeQL on every language but Kotlin, whose release 2.5 it does not read yet; only on main and on pull requests to it | weekly |
| `beta.yml` | clippy and the tests on the next Rust release, weekly and not on a push | |
| `release.yml` | the release packages of every language, on a draft release, for a tag `vX.Y.Z` and not on a push | |

`.github/scripts/select-packages.sh` picks the packages of a push. On a branch
it compares with main, so a later push still checks what an earlier one
changed. On main each push checks its own change alone: a package that one push
broke stays broken behind the green run of the next. `package.yml` checks or
builds one package on one runner, for `bindings.yml` and `release.yml`.

```sh
gh workflow run bindings.yml --ref main -f language=web # one package's gates
gh workflow run release.yml --ref main                  # the packages, without a release
```

No branch is protected, so a failing run blocks nothing.

**The actions** are named by release tag, and `actions.lock` holds the commit
of each, which the runner checks and runs. After a change to a `uses:`, run
`gh actions-lock`, which `gh extension install github/gh-actions-lock`
installs. Before you push a change to a workflow, run the VS Code task `lint
the workflows`, or `actionlint`, `zizmor --offline .github/`, and `gh
actions-lock --verify`.

**Dependabot** updates the actions each month in one pull request, which moves
`actions.lock` too, and opens security updates alone for the crates and the npm
and Python packages. Its commits carry no `Signed-off-by`, so squash-merge them
with a signed-off message.

**An advisory without a fixed release** goes in `deny.toml` with the release it
waits for. The audit fails once the entry is needless.

## 7. Troubleshooting

- **`the README code blocks fail as doctests`**: a fence without a language
  tag is compiled as Rust.
- **`unfulfilled lint expectation`**: delete the `#[expect]`, because the
  reason it states is gone.
- **`UnsatisfiedLinkError: Unable to load library 'eranos_uniffi'`**,
  **`ModuleNotFoundError: No module named 'eranos._internal.eranos'`**, or
  **`Cannot find module '…/src/internal/eranos.js'`**: the library or the
  generated code is missing; `cargo xtask test <language>` writes both.
- **`… is not set`** from the gates, or `SDK location not found` from Gradle:
  export the variables of [§ 1](#1-prerequisites).
- **`the gates run on Node 24`**: put Node 24 first on `PATH`, as § 1 does.
- **`the C tests run … lines and … functions of the C layer`** as an error: the
  lines and functions that no test ran follow. `llvm-cov show build/tests
  -instr-profile=build/tests.profdata include`, in the package's directory,
  shows them in the source.
- **`the Swift tests run … lines and … functions`**, or **`the Kotlin tests take
  … branches`**, as those of Java and C do: a report, not an error; what follows
  is what no test ran ([TESTING.md § 5](TESTING.md#5-coverage)).
- **`the Swift port of … prints … at line …`**, or another language's port:
  `cargo xtask examples <example> --language <language>` runs the example and
  the port again.
- **`No space left on device`**: `cargo xtask clean`.
- **`cargo test --no-default-features` fails where `--all-features` passes**: a
  `use` needed only by serde code sits outside its `#[cfg(feature = "serde")]`.
