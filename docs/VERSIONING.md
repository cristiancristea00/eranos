# Versioning

eranos follows [Semantic Versioning 2.0.0](https://semver.org/): the version
tells the apps whether an upgrade can change their code or their users'
numbers.

## 1. The public contract

- **The Rust API**: every public item reachable from `eranos::`, its
  signature, and its documented behaviour.
- **The serialised form**: the JSON shapes of
  [ARCHITECTURE § 9](ARCHITECTURE.md#9-the-serialised-form) and the `FORMAT`
  number.
- **The numbers**: the shares, totals, and settlements computed from the same
  entries, since two devices on different releases must compute the same cent
  for the same expense. A change to the allocation order, the FNV-1a tie
  rotation, the rounding rule, the conversion of a double, an item's line
  total, which participants a tip is allocated among, or a strategy's payment
  choice is breaking without any change of the API. The rotation's seed is the
  text of the expense's identifier, byte for byte, so an upper-case and a
  lower-case spelling of one UUID split and sort differently.
- **The minimum Rust version**, `rust-version` in `Cargo.toml`.
- **The concurrency**: which lock each `SharedExpenseGroup` guard holds, the
  order in which waiting calls get it, and that a call dropped before it
  completes changes nothing.
- **The floors**: what each package runs on, as
  [BINDINGS.md](BINDINGS.md) lists it.

The contract of a binding is the API of its language's package. For C it is
what `eranos.h` and its parts declare, not the names Diplomat generates. The
Kotlin package records its API in `bindings/kotlin/eranos/api/eranos.api`,
which the gates check the layer against.

Outside the contract are the internal crates on their own, which are not
published and take the workspace's version, what the facade does not re-export,
such as `eranos_ledger::Ledger`, and `eranos-bindings`. A re-exported type is
covered through its `eranos::` path, so it may move between crates.

## 2. What moves the number

Before 1.0.0, the minor version plays the role of the major one:

| Change | Before 1.0 | From 1.0 |
| --- | --- | --- |
| breaking (`!` commit): removed or changed API, a new variant in a matchable position, a new case of the bindings' error or its failures, which every layer matches exhaustively, a serialised shape older releases cannot read, different numbers for the same entries | 0.**y**.0 | **x**.0.0 |
| `feat`: new API, a new variant of a Rust error, a new optional serialised field | 0.y.**z** | x.**y**.0 |
| `fix` that restores documented behaviour | 0.y.**z** | x.y.**z** |
| any other type, without visible change | none | none |

A `fix` that changes numbers users already saw is still breaking: record it
as `fix!` with a `BREAKING CHANGE:` footer naming what changes.

A dependency whose data decides which values are valid is pinned exactly
(`=x.y.z`), since saved groups load through the same checks as input:

- `iso4217-static`: a move is a `feat` when it only adds currencies, and
  breaking when it removes one or changes its minor unit.
- ICU4X's crates, whose Unicode tables decide which category names clash and
  which email addresses are valid, follow the same rule. Their data crates
  still take the patch releases of the same minor version.
- `rlibphonenumber`: every move is breaking, since its metadata can withdraw a
  range, after which groups holding such a number stop loading, and since the
  grouping of `PhoneNumber::international` follows it
  ([DEVELOPMENT § 3.8](DEVELOPMENT.md#38-a-libphonenumber-metadata-release)).

An IBAN registry release that changes a length or a structure is breaking for
the same reason.

## 3. Bumping, step by step

1. Edit `[workspace.package] version` in `Cargo.toml`, and the version of
   the TypeScript package's `package.json` and of the Python package's
   `pyproject.toml`, which a test of xtask holds to it.
2. Build without `--locked` so `Cargo.lock` refreshes, and refresh the two
   packages' lock files: `npm install --package-lock-only` in
   `bindings/typescript` and `uv lock` in `bindings/python`.
3. Commit the bump together with the change it describes.
4. Tag it when asked: `git tag -s vX.Y.Z -m 'eranos vX.Y.Z'`.

## 4. Deprecating and removing

Mark the old item `#[deprecated(since = "…", note = "use … instead")]` in a
minor release and remove it in the next breaking one, whose footer names what
disappeared and its replacement. Before 1.0, a breaking release may remove an
item at once. A release reads one `FORMAT` alone, so a serialised shape is never
removed or changed while `FORMAT` stays the same.

## 5. What the version does not promise

Timings, where a call yields and so how many polls it takes, the format of
`Debug`, the text of an error (match on its variants), and the identifiers the
`sequential-ids` feature generates may change in any release. The crate is
`publish = false`: the apps consume it from this repository.

## 6. The minimum Rust version

CI builds with the latest stable release, and no job checks an older one, so
`rust-version` moves up whenever the code needs a newer release. Raising it is
a `build` commit and bumps the minor version, because it can break a
consumer's build.
