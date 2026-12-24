# Bindings

How eranos reaches apps in eight languages: one binding core in plain Rust, the
glue crates that export it, and a package per language, whose hand-written layer
is what an app uses. [ARCHITECTURE.md](ARCHITECTURE.md) says how a group works
inside, [DEVELOPMENT.md](DEVELOPMENT.md#2-building-and-testing) holds the
commands, and [TESTING.md](TESTING.md#5-coverage) says how each layer is tested.

| Language | Package | Glue and generator | Runs on |
| --- | --- | --- | --- |
| Swift | `bindings/swift`, the SwiftPM package `Eranos` | `eranos-uniffi`, `uniffi-bindgen` | iOS and iPadOS 17, macOS 14, Mac Catalyst 17, tvOS 17, watchOS 10, and visionOS 1 |
| Kotlin | `bindings/kotlin`, the Gradle modules `eranos` and `eranos-android` | `eranos-uniffi`, `uniffi-bindgen` | Android from API level 26, on four ABIs, and the JVM from release 17 |
| Java | `bindings/java`, the JPMS module `eranos` | `eranos-uniffi`, `uniffi-bindgen-java` | JDK 25 and later |
| Kotlin Multiplatform | `bindings/kmp` | `eranos-kmp`, OxiKT 1.5.0 | the JVM, Android, and four Apple targets |
| TypeScript | `bindings/typescript`, the npm package `eranos` | `eranos-web`, uniffi-bindgen-react-native 0.31.0-8 | browsers, and Node 24 and later |
| C | `bindings/c`, `eranos.h` | `eranos-capi`, `diplomat-tool` | C23 |
| C++ | `bindings/cpp`, `eranos.hpp` | `eranos-capi`, `diplomat-tool` | C++23 |
| Python | `bindings/python`, the package `eranos` | `eranos-uniffi`, `uniffi-bindgen` | Python 3.15 and later |

## 1. The crates

`eranos-bindings`, the binding core, holds in plain Rust everything the bindings
expose, so every rule a binding applies is tested in Rust. The glue crates
mirror its types and forward every call to it, converting nothing and deciding
nothing: `eranos-uniffi` for Swift, Kotlin, Java, and Python, `eranos-kmp` and
`eranos-web`, which compile the same sources on the UniFFI releases their
generators read, and `eranos-capi` for C and C++. Each package puts a
hand-written layer over the code its generator writes, and apps see only the
layer.

## 2. What every binding shares

- **Records of text and integers.** Identifiers cross as their text, exchange
  rates as decimals, amounts as 64-bit minor units, percentages in basis points,
  parts in hundredths, and quantities in ten-thousandths. A currency crosses as
  its ISO 4217 numeric code: each layer reads the library's list, `currencies`,
  once and finds the currency of an amount in it, so that an amount carries no
  text and makes no currency of its own. Integers are signed and of 32 bits,
  which every target language has, or of 64 for minor units and quantities; the
  decimal places alone are a `u8`.
- **A record is checked on its way in**, so a bad value is a typed error and
  never wraps into another value. An IBAN whose country code, or a phone number
  whose international form, is not the library's is refused with
  `MismatchedRecord`, which names the field. A record's text of up to 38 bytes,
  such as an identifier, is held in the record, so a read allocates nothing for
  it.
- **Optional means optional in the domain.** An expense's `category` and `tip`
  read back as the built-in category and the no-tip rule when it has no other;
  an item's discount, a note, and a last name may be absent. Text is trimmed,
  and blank text reads back absent.
- **Identity is given or generated.** Every entry and group carries an
  identifier from the moment it is made, and each language has a constructor
  that takes it and one that generates it. Adding an entry returns its
  identifier, and one the group already holds is refused. A replacement names
  the stored entry and takes every field of the record.
- **One error, grouped by module.** Every call reports `EranosError`, with a
  case per module of the library, which holds the module's failure and what it
  holds (`ExpenseGroupFailure::MemberInUse { member, expenses, transfers }`)
  and, as `detail`, the library's message; a field named `message` would clash
  with the property of every Kotlin exception. The core's own cases are
  `MismatchedRecord`; `InvalidJson`, which names the line and column of a
  refused saved group but not its text, which can hold an account number;
  `Cancelled`; and `Released`. The conversion traits of
  [ARCHITECTURE.md § 2](ARCHITECTURE.md#2-crate-order) keep the conversion
  exhaustive.
- **One group object.** `ExpenseGroupHandle` holds a `SharedExpenseGroup` and
  has every call in two forms. The synchronous one waits for the lock where a
  thread can sleep; on wasm, whose one thread must not, it fails with
  `ExpenseGroupFailure::Busy` while another call holds the lock. A call that
  cannot fail answers its value itself outside wasm. The asynchronous one is a
  `Send + 'static` future that waits for the lock.
- **Handles hold the lock across calls.** `read` returns an
  `ExpenseGroupReader`, so that the reads of one report see no change in
  between, and `write` an `ExpenseGroupWriter`. Their calls fail with `Released`
  after `release`, which frees the lock at once, for languages whose collector
  frees objects late; it is not named `close`, which the Kotlin and Java
  generators give every object. A synchronous call of the group on the thread
  that holds a write handle waits forever.
- **The value helpers.** Free functions parse, write, and check every value as
  the library does, convert a double through the `from_f64` conversions, and
  compute an item's totals, so no layer looks up, rounds, or multiplies anything
  itself. `expense_members` and `expense_split_participants` list members in the
  order of their identifiers' UTF-8 bytes, which is not the order of UTF-16 code
  units by which Kotlin, Java, and TypeScript compare strings.
- **What each layer adds.** A record carries no methods through UniFFI, so each
  layer writes the summary's lookups, `Money::zero` and its siblings, and the
  transfer that records a settlement's payment, on its own types.
- **Shapes every generator takes.** The types keep to what UniFFI 0.31, the
  oldest release the glue uses, can mirror: records, enums with data, one error
  enum, and objects, without methods on records or optional lists. Public types
  have no lifetimes or generic parameters on their data.
- **The build.** The web crate enables `uuid`'s `js` feature, through which
  alone `wasm32-unknown-unknown` reads a clock and a random source. The release
  profile keeps `panic = "unwind"`, so that the glue catches a panic at the
  boundary, and the glue crates build no Rust library beside their shared and
  static ones, since cargo skips link-time optimisation for a target that has
  one.

## 3. Types in each language

Each layer turns the core's records into its language's own kinds of type, under
the core's names, and every value prints the library's text.

| What | Swift | Kotlin | Java | TypeScript | C | C++ | Python |
| --- | --- | --- | --- | --- | --- | --- | --- |
| the group and its handles | `final class` | `AutoCloseable` class | `AutoCloseable` final class | `Disposable` class | `EranosExpenseGroup *` | a class that only moves | a context manager |
| an identifier | `Member.ID` | the value class `MemberId` | the record `MemberId` | the branded string `MemberId` | text | the class `MemberId` | the `NewType` `MemberId` |
| a checked value | a struct | a class | a final class, or a record | a class | an opaque object | a class, or a struct without an invariant | a class, or a frozen dataclass |
| an entry | a struct | a class with `copy` | a final class with a builder | the interfaces `Expense` and `ExpenseInput` | an opaque object with setters | a struct | a frozen dataclass |
| a variant | an enum | a sealed interface | a sealed interface of records | a union by `kind` | an opaque object with `kind` | a `std::variant` | a union of frozen dataclasses |
| a failure | `EranosError`, thrown typed | `EranosException` | `EranosException`, checked | `EranosError` | `EranosError *`, returned | `eranos::Error`, in a `std::expected` | `EranosError` |

## 4. Calls, threads, and cancellation

An asynchronous call is cancelled with the language's own mechanism, which the
layer turns into the core's `Cancellation`: the call stops at its next yield, or
at once while it waits for the lock, fails with the cancellation, and leaves the
group as it was. A call the library completed before the cancellation returns
its result instead, and a read or write handle granted meanwhile is released:
by the layer, or in Swift, whose call returns it, with its last reference. Each
layer awaits the library's answer and never drops the generated call: the
generated code frees a call it stops awaiting, with the answer the library
already gave and the lock a handle holds.

| Language | Synchronous form | Asynchronous form | Cancellation |
| --- | --- | --- | --- |
| Swift | `group.name` | `await group.name`, the same name | the task's |
| Kotlin | `group.nameBlocking()` | `group.name()`, a `suspend` function | the coroutine's |
| Java | `group.name()` | `group.nameAsync()`, a `CompletableFuture` | `cancel` on the future |
| TypeScript | `group.nameSync()`, which does not wait | `group.name()`, a Promise | the `AbortSignal` of its options |
| C | `eranosExpenseGroupName(group, text)` | `eranosExpenseGroupNameAsync(group, cancellation, callback)` | `eranosCancellationCancel` |
| C++ | `group.name()` | `group.nameAsync(&cancellation)`, a `std::future` | `cancellation.cancel()` |
| Python | `group.name()` | `await group.name_async()`, a coroutine | `cancel()` on the task |

A synchronous call waits while another call holds the write lock, or while a
change waits behind a read in progress, since the lock lets a waiting change
turn new reads away until it has run. So the main thread of an app and the
thread of an event loop call the asynchronous form. The C and C++ packages run
every asynchronous call on the group's worker thread, in the order of the calls,
and report its outcome there; a load runs on a thread of its own.

## 5. The text a binding shows

Every text a binding shows comes from the library, through the value helpers of
[§ 2](#2-what-every-binding-shares), so a report reads the same in every
language, and a change to how the library writes a value reaches every binding
at once.

A formatter writes from what it is given and cannot fail. Every amount that
crosses is in a currency of the library's list. A percentage, parts, a quantity,
a date, and a time print any numbers: what the library refuses, a negative
percentage, 30 February, or 24:00, is written the way a valid value is, and the
check beside each formatter refuses it. A layer that holds a value it checked
when it made it prints it without a fallback; C, whose structs hold any numbers,
checks with the check.

A phone number and an IBAN cross with the text the library derives from them,
the international form and the country code, so a layer reads it from the record
and calls no helper that could fail. The international form is the number's text
in every language, and the E.164 form is the one to dial, store, and save.

## 6. Account details

An account's IBAN and username cross as text, checked when they reach the
library and printed in full, with no masking and no secret type
([ARCHITECTURE.md § 10](ARCHITECTURE.md#10-account-details)). An app that hides
part of one on screen does so itself.

## 7. Identifiers that repeat

Every glue crate has the feature `sequential-ids`, with which identifiers count
up from one, so a program that generates them in the same order prints the same
text. It is for examples and tests: the identifiers of two devices would
collide. The ports of the examples run on it
([TESTING.md § 2](TESTING.md#2-ports-of-the-examples)).

## 8. The glue crates

- **`eranos-uniffi`**, on UniFFI 0.33.0, copies the core's records, enums, and
  error with `#[uniffi::remote]`. A crate carries the derives of one UniFFI
  release, so the core's items cannot carry them: each carries `#[mirrored]`,
  which adds a macro that hands over its fields, and the core's `mirrors!` hands
  every mirror to the glue's `uniffi_mirror!`. The objects' calls are written
  from the core's `expense_group_calls!` table; the constructors, `read`,
  `write`, and `release` by hand. `crossing.rs` holds the conversions of the
  core's `Currency` and `Text`, which cross as UniFFI's `i32` and string and
  name their metadata, so the generated code knows neither type; UniFFI marks
  the trait unsafe to implement, and the crate's tests hold each to the built-in
  type's form on every UniFFI release the glue uses. `uniffi.toml` names the
  generated modules `EranosGenerated` in Swift, `eranos.internal` in Kotlin and
  Java, and `eranos` in Python. Without its default features UniFFI exports
  nothing unless `macro-scaffolding` is on.
- **`eranos-kmp`** includes those sources by path on UniFFI 0.32.2, the release
  whose metadata OxiKT reads. It goes when OxiKT reads 0.33.
- **`eranos-web`** includes them on UniFFI 0.31.2, the release whose metadata
  uniffi-bindgen-react-native reads, so the sources keep to what 0.31 accepts.
  It links the runtime of the generator's `wasm2` flavour and `wasm-bindgen` at
  0.2.130, the release of the tool the generator runs, and turns on UniFFI's
  `wasm-unstable-single-threaded`, without which its core does not compile for
  `wasm32-unknown-unknown`.
- **`eranos-uniffi-bindgen`** holds the generators for Swift, Kotlin, Python,
  and Java, on the UniFFI release that builds the library. UniFFI compiles its
  templates in, and those with which the generated Swift and Python read a
  buffer spend most of a call there, so `uniffi-bindgen` puts blocks of its own,
  from its `runtime`, in their place once it has written the files. One more
  makes Python's import of `asyncio` lazy, as the layer's imports of it are, so
  that an app that awaits no call never loads it, and those of four modules that
  the generated code does not use. **Each block names the template's by a
  fingerprint of its text**, so a UniFFI release that changes one stops the
  generator until the two are compared and the fingerprint is updated.
- **`eranos-capi`**, on Diplomat 0.18.1, is a bridge that Diplomat's macro turns
  into C functions and that `diplomat-tool` reads to write C headers and C++
  classes.
  - `diplomat-tool` reads source files, not what a macro expands them to, so
    `cargo xtask generate` writes most of the bridge into `src/generated`, from
    the core's `#[mirrored]` items and its trait of calls. A test of xtask fails
    while a committed file holds other tokens than the generator writes. The
    worker thread, the error, currencies, amounts, dates, lists of text, and the
    value helpers are written by hand.
  - Diplomat carries opaque objects, plain structs, and C-like enums. A record
    has a constructor of its required fields, a getter of every field, and, for
    an entry, a setter of each; a list has `len` and `get`; an enum with data
    has `kind`, a constructor per variant, and a getter per field. A date and a
    time of day are plain structs.
  - A getter lends the record or list it hands out, so the C++ layer reads a
    list of expenses without copying one. What it lends lives inside the object
    it was read from, so it is never passed to that object's setters. A type a
    getter lends has `copy`, with which the C layer gives its callers objects of
    their own; it takes an absent object, as a null pointer, only where a getter
    can lend one.
  - A phone number and an IBAN are read-only and made by their `parse`, so C
    never pairs a value with text the library did not derive from it.
  - Text crosses as bytes, which the bridge checks are UTF-8, reporting
    `InvalidText` otherwise. An error crosses as the core's `FlatError`, since
    Diplomat's enums hold no data.
  - An outcome hands a record or a list over by moving it out. A call that takes
    optional text has a twin that passes none, named `clear_` for its `set_`.
  - Diplomat refuses a callback that must be `Send`, so the bridge moves each
    one in a wrapper that asserts it, and the APIs document that a callback runs
    on another thread. **Only one Diplomat library links into a program**, since
    the runtime exports fixed symbol names.

## 9. The packages

The layers share these rules:

- **Values are valid once made.** A value the library checks is a type that only
  its checking factories make, and it prints the library's text. A layer reads
  what the library knows of a currency once, and every amount in the currency
  shares it.
- **Numbers.** A double becomes a value only through the core's `from_f64`
  conversions, and an item's totals come from the core. Every layer but C's adds
  and subtracts two amounts in one currency itself, and leaves to the library
  only a result it refuses, whose error the library gives; a test of each holds
  the two to one another at both ends of the range.
- **Defaults.** An expense starts at the no-tip rule and the built-in category,
  an item at one unit without a discount, a discount at the line, and a tip in
  proportion to each share.
- **Errors.** A failure the library reports is the language's error type, with a
  case or a subclass per module. A call the program should not make, such as one
  through a released handle, fails with the language's own error for it.
- **Ports.** `examples` holds a port per example, over the layer alone
  ([TESTING.md § 2](TESTING.md#2-ports-of-the-examples)), which the package's
  linters check too.

### Swift

`EranosFFI` is an `XCFramework` of ten static libraries from thirteen Apple
targets. The generated Swift compiles as the target `EranosGenerated`, which
`Eranos` imports with `internal import`, so no generated type reaches an app;
both compile in Swift 6 language mode. Building the package takes Swift 6.3,
which Xcode has from 26.4 on. The gates set `ERANOS_STRICT`, with which the
manifest makes the compiler's warnings errors and has it ask for an `unsafe` at
each expression of the layer that could break memory safety; an app builds the
package without either. The layer follows the Swift API Design Guidelines:

- The no-tip rule is `TipRule.noTip`, since `.none` reads as `Optional.none`.
- Whole numbers are `Int`, and an initialiser refuses one beyond the library's
  32 bits before it crosses, with the library's own error for the value.
- Every entry is `Identifiable` and, with every value it holds, `Codable`, in
  Swift's own shape and not the library's saved form. A value decodes through
  its checking initialiser, so data the library refuses throws
  `DecodingError.dataCorrupted`; an identifier decodes unchecked, as one the app
  stored.
- `Decimal` and `DateComponents` cross through the library's checks. Dates,
  times, percentages, parts, quantities, and currencies are `Comparable`.
- Every call that can fail throws `EranosError` as a typed throw; a failure that
  is not the library's is `unexpected`. A synchronous read that cannot fail
  throws nothing, and the group's details are properties.
- A call is one name overloaded by `async`. `withRead` and `withWrite` hold a
  handle for a closure; each has a form whose closure throws `EranosError` alone
  and a disfavoured one whose closure throws any error, so that a closure that
  throws nothing is not ambiguous.
- A task that prefers an executor of its own runs the library's calls on Swift's
  pool all the same: the library wakes a waiting call while it holds the lock of
  its queue, so an executor that runs a task at once, on the thread that resumes
  it, would wait for that lock on the thread that holds it, for good.

### Kotlin

A Gradle build of five modules: `generated` and `generated-android` compile the
generated Kotlin, the latter beside the library of every Android ABI and with
the shrinker rules JNA needs; `eranos`, the layer apps depend on, and
`eranos-android`, which compiles its sources into an Android library, depend on
them as an implementation detail; and `examples` holds the ports. The layer
follows the Kotlin library guidelines:

- A suspending call resumes the generated code on `Dispatchers.Default`: the
  library wakes a waiting call while it holds the lock of its queue, so a
  coroutine that resumed inline, as on Android's `Main.immediate`, would wait
  for that lock on the thread that holds it, for good.
- Explicit API mode, and no data class: every value and entry writes its
  equality, hash, and text out, so that a field added later changes no generated
  `componentN` or `copy`. An entry's own `copy` keeps its identifier.
- `decimalPlaces` is an `Int`, since Kotlin's unsigned types are invisible from
  Java.
- A call through a closed handle throws `IllegalStateException`.
- The binary-compatibility validator checks the layer's API against
  `eranos/api/eranos.api`.
- The compiler reports a result that nothing uses, in the layer and, from Kotlin
  2.5 on, in an app that calls it: one that adds two amounts and drops the sum
  is warned. The adds, the replacements, and the removals are marked as
  ignorable, as they are in Swift.
- The build stays on Gradle 9.7, the last release that does not warn of what
  the validator and Kover call, since a warning fails the gates; it moves on
  when both have a release that does not call it.

### Java

The JAR is the JPMS module `eranos`. The generated Java compiles as a source set
of its own with its warnings allowed; the layer compiles with it patched into
the module, whose `module-info` exports only `eranos`, so `-Xlint:exports`
refuses a public signature that names a generated type. The layer follows
Effective Java and Google Java Style, but for the enums' PascalCase constants:

- An entry and an `ExpenseItem` are built by a builder and edited through
  `toBuilder`; builders and constructors refuse `null` with
  `Objects.requireNonNull`, so a null never reaches the generated code. An
  absent value is an empty `Optional`.
- Java has no unsigned byte: the generated `byte` of decimal places is read with
  `Byte.toUnsignedInt`.
- A call the library refuses only on a platform without threads declares no
  checked exception.
- Cancelling the future of an `Async` call asks the library to cancel the call,
  and the future then reports the library's answer; a dependent future that
  `thenApply` makes would cancel only itself.
- The generated exception is not sealed, so the conversion from it is a table by
  class, which the error test checks against every class the generator writes.

### TypeScript

The generated TypeScript, the WebAssembly module, and wasm-bindgen's glue sit in
`src/internal`, which the package's `exports` leave out: the entry point is the
bundle `dist/eranos.js`, whose declarations drop every item marked `@internal`,
beside `eranos_web.wasm`, which the app hands to `init` before any other call,
since a bundler that copies the file renames it. The generated code's runtime,
`@ubjs/wasm` and `@ubjs/core`, stays a dependency, so the app's resolver picks
its browser or its Node build. The layer follows the Google TypeScript Style
Guide:

- `createMember` and its siblings generate an entry's identifier, and a
  `{ id, … }` literal takes it.
- Currencies compare with `===`.
- The layer refuses an integer outside the range of its field, and a number that
  is not an integer, before it crosses, since the runtime would wrap or truncate
  it and the core would check another value. Amounts and quantities are
  `bigint`.
- A record with a field the library gives a default has two types: the one a
  read returns, `Expense`, requires every field the library always holds, and
  the one an add or a replace takes, `ExpenseInput`, lets those be left out.
  Every output type is assignable to its input type. A replace fills the
  defaults as an add does, rather than keeping the values the group holds.
- `NO_TIP`, `UNCATEGORISED`, and `Quantity.ONE` are literals, since a module
  constant is evaluated before `init` loads the module; a test holds them to the
  core's.
- Aborting the `AbortSignal` of a call's options rejects its Promise with the
  signal's reason. A `Sync` twin throws `ExpenseGroupError` with the failure
  `busy` while another call holds the lock. A call through a released handle
  throws `TypeError`.

`package.json` installs two releases of TypeScript, as Microsoft advises:
`@typescript/native` is TypeScript 7, whose `tsc` checks the types and writes
the declarations, and `typescript` is version 6, whose compiler API
typescript-eslint and TypeDoc read. Version 6 goes when both accept TypeScript
7. The `overrides` give c8, eslint-plugin-tsdoc, and TypeDoc releases of `glob`,
`minimatch`, and typescript-eslint without known vulnerabilities; each goes when
the package asks for such a release itself. TypeDoc calls a method that
`minimatch` 11 removed, which the plugin `typedoc.minimatch.js` puts back; it
goes with TypeDoc's override.

### Kotlin Multiplatform

A Gradle build of three modules on OxiKT's plugin: `generated` holds the Kotlin
the plugin generates from `eranos-kmp`, beside the library it builds for the
JVM, the Android ABIs, and four Apple targets, iOS, its simulator on arm64 and
x86_64, and macOS on arm64; it supports neither tvOS nor watchOS. `eranos`
compiles the Kotlin package's layer from its sources, unchanged, as common code,
and `examples` its ports. The Android plugin's runtime asks for API level 37 to
compile against. The generator reads the crate's metadata through `cargo`, which
it finds on `PATH` or through `CARGO`.

The plugin bundles a debug library in the JVM's JAR, and its loader takes that
one before any other, so the ports and the packages build with
`-Peranos.unbundled`, which leaves it out.

### C

`eranos.h` includes a part per kind of value under `eranos/`, each of
`static inline` functions over Diplomat's C API, whose names start with a type's
and an underscore and are not part of the layer. Its headers need GCC 13 or
later (`-std=c2x`, or `-std=c23` from GCC 14) or Clang 19 or later; MSVC's C
compiler cannot build them.

- Types are PascalCase, functions, parameters, and fields camelCase, and
  constants UPPER_CASE. A function that makes an object from its fields ends in
  `Create`, with the kind of a variant after it and `WithId` for the twin that
  takes an identifier; one that reads a value ends in `Parse` or `FromDouble`.
- A call the library can refuse returns the error, or nullptr on success, and
  gives its value through its last parameter; a call no argument can make fail
  returns its value. **Every object a call returns is the caller's to destroy**,
  and every destroy function takes nullptr. A lookup gives nullptr with no error
  when nothing has the identifier.
- Every function that answers a value is `[[nodiscard]]`. An enum's constants
  are `constexpr` values of the enum's type, so comparing one with a value of
  another enum draws `-Wenum-compare`; a function handed a number that is no
  enumerator ends the program with a message.
- Text goes in as UTF-8 ended by a NUL, nullptr reading as empty text, and comes
  back in an `EranosText`, which the call replaces.
- An amount is made from an `EranosCurrency`, which only the library makes, so
  `eranosMoneyCreate` cannot fail. A date, a time, a percentage, parts, and a
  quantity are plain numbers with a check each.
- An asynchronous call takes a callback struct, a context and a function that
  receives the error or the value, which it owns. The struct stays valid until
  its function runs, once.

### C++

`eranos.hpp` includes a part per kind of value under `eranos/`, and the
conversions to and from Diplomat's classes last, since they need every type
complete. The headers need `std::expected` with its monadic operations and
C++20's defaulted comparisons, which libstdc++ 13, libc++ 17, and MSVC 19.43
with `/std:c++latest` provide; the tests and ports also need libstdc++ 14 or
libc++ 19. The layer follows the C++ Core Guidelines with C's naming rule:

- A call the library can refuse returns a `std::expected` of its value and
  `eranos::Error`. Nothing throws: every function is `noexcept`, so an
  allocation that fails ends the program, and the tests and ports build with
  `-fno-exceptions`.
- A value without an invariant is a struct with public fields; a value the
  library checks is a class with a private constructor; every identifier is a
  class with `std::hash`.
- `ExpenseGroup` owns its handle, so it moves and never copies. A handle
  releases the lock when it is destroyed or released.
- `TipRule::none()` and `CategoryId::uncategorised()` write the library's values
  out so that they are `constexpr`; a test holds them to the bridge's helpers.
- An identifier orders through a `<=>` written out, since the defaulted one
  holds a branch that no comparison takes, which the layer's coverage would
  report.
- `decimalPlaces()` is a `std::uint8_t`, which a stream's `<<` writes as a
  character and `std::format` as a number.

### Python

The generated module, `eranos._internal.eranos`, loads the host library from its
own directory through ctypes, which releases the GIL for every call. The layer's
modules are private, and `eranos` exports what apps use. The generated module
keeps to no checker, so Ruff leaves it out and ty reads only its annotations.
The layer follows PEP 8, but for the enums' PascalCase members and lines of 150
columns:

- A call that takes several arguments takes them by keyword only, so that two
  amounts or two members cannot be swapped, but for a date and a time, whose
  order ISO 8601 gives.
- A value the library checks is a class whose constructor checks it, as
  `datetime.date`'s does. The constructor serves an app's input alone: a value
  the library answers with is made past it, so reading entries checks nothing
  again. Entries and totals are frozen dataclasses, made by keyword and edited
  with `copy.replace`, which keeps the identifier; `create` generates one.
- `NO_TIP`, `UNCATEGORISED`, `Quantity.ONE`, and the listed currencies are read
  once from the core when the package loads, and every amount holds the listed
  currency itself.
- An amount takes `+`, `-`, and unary `-` with the library's checks, so the
  negation of the lowest amount is refused as an overflow.
- A saved group that is not JSON raises `InvalidJsonError`; a call on a closed
  group or a released handle raises `RuntimeError`.
- Cancelling the task of an `_async` call raises `asyncio.CancelledError` in it
  once the library has answered.
- The generated classes are not sealed, so the conversion from them is a table
  by class, which the conversion tests check against every class the generator
  writes.
