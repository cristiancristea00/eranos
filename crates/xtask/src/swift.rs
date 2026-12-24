//! The gates of the Swift package, on macOS: the `XCFramework` of the library
//! for every Apple platform, the generated Swift in the package, and the
//! package's build, tests, linters, and documentation.

use std::path::{Path, PathBuf};

use crate::Failure;
use crate::gates::Metadata;
use crate::language::Language;
use crate::plan::{Action, Phase};
use crate::process::{self, Profile, Step, WORKSPACE};
use crate::records::Records;

/// The Swift package, from the workspace root.
pub(crate) const PACKAGE: &str = "bindings/swift";

/// The package of the Swift ports of the examples, from the workspace root,
/// which depends on the Swift package as `..`.
const EXAMPLES: &str = "bindings/swift/examples";

/// The static library every Apple target builds.
const LIBRARY: &str = "liberanos_uniffi.a";

/// A library of the `XCFramework`, for one platform and kind of device, and
/// the Rust targets it is built from: two are joined by `lipo`.
#[derive(Debug)]
struct AppleLibrary {
    name: &'static str,
    targets: &'static [&'static str],
}

/// Every library of the `XCFramework`: iOS, iPadOS, macOS, Mac Catalyst, tvOS,
/// watchOS, and visionOS, on devices and in simulators, every one on stable
/// Rust.
const APPLE_LIBRARIES: [AppleLibrary; 10] = [
    AppleLibrary {
        name: "ios",
        targets: &["aarch64-apple-ios"],
    },
    AppleLibrary {
        name: "ios-simulator",
        targets: &["aarch64-apple-ios-sim", "x86_64-apple-ios"],
    },
    AppleLibrary {
        name: "mac-catalyst",
        targets: &["aarch64-apple-ios-macabi", "x86_64-apple-ios-macabi"],
    },
    AppleLibrary {
        name: "macos",
        targets: &["aarch64-apple-darwin", "x86_64-apple-darwin"],
    },
    AppleLibrary {
        name: "tvos",
        targets: &["aarch64-apple-tvos"],
    },
    AppleLibrary {
        name: "tvos-simulator",
        targets: &["aarch64-apple-tvos-sim"],
    },
    AppleLibrary {
        name: "visionos",
        targets: &["aarch64-apple-visionos"],
    },
    AppleLibrary {
        name: "visionos-simulator",
        targets: &["aarch64-apple-visionos-sim"],
    },
    AppleLibrary {
        name: "watchos",
        targets: &["aarch64-apple-watchos"],
    },
    AppleLibrary {
        name: "watchos-simulator",
        targets: &["aarch64-apple-watchos-sim"],
    },
];

/// The Swift package's gates, in order: the libraries of every Apple target,
/// the `XCFramework` in place of the old one, the generated Swift, and the
/// package's and the examples' builds, whose log the analyser reads, then
/// the package's checks.
#[must_use]
pub(crate) fn actions(metadata: &Metadata) -> Vec<Action> {
    let mut actions = Action::runs(Phase::Prepare, libraries(metadata));
    actions.push(Action::clear(
        Phase::Prepare,
        Path::new(WORKSPACE)
            .join(PACKAGE)
            .join("EranosFFI.xcframework"),
    ));
    actions.extend(Action::runs(Phase::Prepare, package(metadata)));

    let log = build_log(metadata);
    actions.push(Action::read(Phase::Prepare, build(), move |package| {
        Ok(vec![Action::read(
            Phase::Prepare,
            build_examples(),
            move |examples| {
                Ok(vec![Action::write(
                    Phase::Prepare,
                    log,
                    format!("{package}{examples}"),
                )])
            },
        )])
    }));

    actions.extend(checks(metadata));

    actions
}

/// Where the gates keep the Apple libraries, their headers, and the build
/// log, under cargo's target directory, and where the packages keep those of
/// the release libraries. The steps' paths are written with `/`, which the
/// programs of every host accept, so a step reads alike on every host.
fn apple(metadata: &Metadata, profile: Profile) -> String {
    match profile {
        Profile::Debug => format!("{}/apple", metadata.target_directory),
        Profile::Release => format!("{}/apple-release", metadata.target_directory),
    }
}

/// The static library cargo builds for `target` in `profile`.
fn target_library(metadata: &Metadata, target: &str, profile: Profile) -> String {
    format!(
        "{}/{target}/{}/{LIBRARY}",
        metadata.target_directory,
        profile.directory()
    )
}

/// The library of the `XCFramework` for `library` in `profile`: the one
/// target's own, or the one `lipo` joins from two.
fn joined_library(metadata: &Metadata, library: &AppleLibrary, profile: Profile) -> String {
    match library.targets {
        [target] => target_library(metadata, target, profile),
        _ => format!("{}/{}/{LIBRARY}", apple(metadata, profile), library.name),
    }
}

/// The steps that build the static library for every Apple target, join
/// the pairs that share a platform, and gather the C header and module map
/// the generated Swift imports.
#[must_use]
pub(crate) fn libraries(metadata: &Metadata) -> Vec<Step> {
    libraries_in(metadata, Profile::Debug)
}

/// The steps of [`libraries`] in `profile`.
fn libraries_in(metadata: &Metadata, profile: Profile) -> Vec<Step> {
    let targets: Vec<&str> = APPLE_LIBRARIES
        .iter()
        .flat_map(|library| library.targets.iter().copied())
        .collect();
    let mut add = vec!["target", "add"];

    add.extend(&targets);

    let mut build = vec!["build", "--package", "eranos-uniffi", "--lib"];
    build.extend(profile.arguments());

    for target in &targets {
        build.extend(["--target", target]);
    }

    let mut steps = vec![
        Step::new(&add, "the Apple targets", "rustup"),
        Step::cargo(&build, "the static library of every Apple target"),
    ];

    for library in APPLE_LIBRARIES
        .iter()
        .filter(|library| 1 < library.targets.len())
    {
        let directory = format!("{}/{}", apple(metadata, profile), library.name);
        let output = joined_library(metadata, library, profile);
        let parts: Vec<String> = library
            .targets
            .iter()
            .map(|target| target_library(metadata, target, profile))
            .collect();
        let mut lipo = vec!["-create"];

        lipo.extend(parts.iter().map(String::as_str));
        lipo.extend(["-output", &output]);

        steps.push(Step::new(
            &["-p", &directory],
            &format!("the {} directory", library.name),
            "mkdir",
        ));
        steps.push(Step::new(
            &lipo,
            &format!("the {} library", library.name),
            "lipo",
        ));
    }

    steps.extend(header_copies(metadata, profile));

    steps
}

/// The steps that copy the C header and the module map generated from
/// `metadata`'s host library into the headers directory of the libraries in
/// `profile`, which every `XCFramework` of them carries.
fn header_copies(metadata: &Metadata, profile: Profile) -> Vec<Step> {
    let generated = format!("{}/uniffi/swift", metadata.target_directory);
    let headers = format!("{}/headers", apple(metadata, profile));
    let copy = |from: &str, to: &str, name: &str| {
        Step::new(
            &[&format!("{generated}/{from}"), &format!("{headers}/{to}")],
            name,
            "cp",
        )
    };

    vec![
        Step::new(&["-p", &headers], "the headers directory", "mkdir"),
        copy(
            "EranosGeneratedFFI.h",
            "EranosGeneratedFFI.h",
            "the C header",
        ),
        copy(
            "EranosGeneratedFFI.modulemap",
            "module.modulemap",
            "the module map",
        ),
    ]
}

/// The steps that make the `XCFramework` of every library, copy the generated
/// Swift into the package, and clear the earlier builds of the package and
/// of its examples, so that the analyser's log names every file.
#[must_use]
pub(crate) fn package(metadata: &Metadata) -> Vec<Step> {
    let output = format!("{PACKAGE}/EranosFFI.xcframework");
    let mut steps = vec![framework(metadata, Profile::Debug, &output)];

    steps.extend(generated_module(metadata, PACKAGE));
    steps.extend([
        swift(
            &["package", "--package-path", PACKAGE, "clean"],
            "the Swift package's earlier build",
        ),
        swift(
            &["package", "--package-path", EXAMPLES, "clean"],
            "the Swift examples' earlier build",
        ),
    ]);

    steps
}

/// The step that makes the `XCFramework` at `output` of every library in
/// `profile`, with the headers the generated Swift imports.
fn framework(metadata: &Metadata, profile: Profile, output: &str) -> Step {
    let headers = format!("{}/headers", apple(metadata, profile));
    let libraries: Vec<String> = APPLE_LIBRARIES
        .iter()
        .map(|library| joined_library(metadata, library, profile))
        .collect();

    xcframework(&libraries, &headers, output, "the XCFramework")
}

/// The step that makes the `XCFramework` at `output` of `libraries`, each
/// with the headers in `headers`, reported as `name`.
fn xcframework(libraries: &[String], headers: &str, output: &str, name: &str) -> Step {
    let mut arguments = vec!["-create-xcframework"];

    for library in libraries {
        arguments.extend(["-library", library, "-headers", headers]);
    }

    arguments.extend(["-output", output]);

    Step::new(&arguments, name, "xcodebuild")
}

/// The step that copies the package's manifests, sources, and tests into
/// `destination`, reported as `name`.
fn package_sources(destination: &str, name: &str) -> Step {
    Step::new(
        &[
            "-R",
            &format!("{PACKAGE}/Package.swift"),
            &format!("{PACKAGE}/Package.resolved"),
            &format!("{PACKAGE}/Sources"),
            &format!("{PACKAGE}/Tests"),
            destination,
        ],
        name,
        "cp",
    )
}

/// The steps that copy the Swift generated from `metadata`'s host library
/// into the generated module of the package at `package`.
fn generated_module(metadata: &Metadata, package: &str) -> Vec<Step> {
    process::generated_copy(
        "Swift",
        &format!(
            "{}/uniffi/swift/EranosGenerated.swift",
            metadata.target_directory
        ),
        &format!("{package}/Sources/EranosGenerated"),
        "the generated module's directory",
        &[],
    )
}

/// The actions that build the Swift package an app consumes into its
/// directory of the packages, cleared first: the static library of every
/// Apple target in release, joined and gathered as the gates do, their
/// `XCFramework`, and a copy of the package's manifests, sources, tests, and
/// generated Swift beside it, which an app adds as a local package.
#[must_use]
pub(crate) fn release(metadata: &Metadata) -> Vec<Action> {
    let packaged = crate::gates::packaged(metadata, Language::Swift);
    let package = packaged.to_string_lossy().into_owned();
    let framework_path = format!("{package}/EranosFFI.xcframework");
    let mut actions = vec![Action::clear(Phase::Package, packaged)];

    actions.extend(Action::runs(
        Phase::Package,
        libraries_in(metadata, Profile::Release),
    ));
    actions.extend(Action::runs(
        Phase::Package,
        vec![
            Step::new(&["-p", &package], "the Swift package's directory", "mkdir"),
            framework(metadata, Profile::Release, &framework_path),
            package_sources(&package, "the Swift package's sources"),
        ],
    ));
    actions.extend(Action::runs(
        Phase::Package,
        generated_module(metadata, &package),
    ));

    actions
}

/// The variable under which the package's manifests make the compiler's
/// warnings errors. `SwiftPM` drops that setting only for a package that an
/// app fetches, and an app adds this one by its path, so a manifest that always
/// had it would let a warning of a newer compiler fail the app's build.
const STRICT: &str = "ERANOS_STRICT";

/// The step that runs `swift` with `arguments` on the package or on its
/// examples, whose compiler's warnings are errors.
fn swift(arguments: &[&str], name: &str) -> Step {
    Step::new(arguments, name, "swift").with_variable(STRICT, "1")
}

/// The step that builds the package and its tests, with their coverage, as
/// the tests run them, printing every compiler call for the analyser.
#[must_use]
pub(crate) fn build() -> Step {
    swift(
        &[
            "build",
            "--package-path",
            PACKAGE,
            "--build-tests",
            "--enable-code-coverage",
            "--verbose",
        ],
        "the Swift package's build",
    )
}

/// The step that builds the examples' package over the package, printing
/// every compiler call for the analyser; the ports run from a copy, on a
/// library whose identifiers count up.
#[must_use]
pub(crate) fn build_examples() -> Step {
    swift(
        &["build", "--package-path", EXAMPLES, "--verbose"],
        "the Swift examples' build",
    )
}

/// Where the builds' compiler calls go, for the analyser: the package's,
/// then its examples'.
fn build_log(metadata: &Metadata) -> PathBuf {
    PathBuf::from(format!(
        "{}/swift-build.log",
        apple(metadata, Profile::Debug)
    ))
}

/// What `SwiftPM` calls its report of the package's coverage, in the directory
/// that holds the built programs; the profile that llvm-cov reads is beside
/// it.
const REPORT: &str = "/codecov/Eranos.json";

/// The action that prints how many lines and functions of the hand-written
/// layer the tests run, and each that they do not, which nothing holds to the
/// whole layer. `SwiftPM` builds into another directory with each of its build
/// systems, and says which.
fn coverage() -> Action {
    let directory = swift(
        &["test", "--package-path", PACKAGE, "--show-codecov-path"],
        "where the Swift tests' coverage is",
    );

    Action::read(Phase::Test, directory, |report| {
        let programs = report.trim_end().trim_end_matches(REPORT).to_owned();

        Ok(vec![Action::read(
            Phase::Test,
            test_program(&programs),
            move |program| {
                Ok(vec![Action::read(
                    Phase::Test,
                    line_records(program.trim_end(), &programs),
                    |records| reported(&records),
                )])
            },
        )])
    })
}

/// The step that prints the path of the tests' program, in a bundle in
/// `programs` that each of `SwiftPM`'s build systems names in its own way.
#[must_use]
pub(crate) fn test_program(programs: &str) -> Step {
    Step::new(
        &[programs, "-path", "*.xctest/Contents/MacOS/*", "-type", "f"],
        "the Swift tests' program",
        "find",
    )
}

/// The step that prints, as llvm-cov's line records, what the tests' `program`
/// ran of the hand-written layer, from the profile in `programs`, with the
/// llvm-cov of the Xcode that built it, which reads the coverage of its own
/// compiler.
#[must_use]
pub(crate) fn line_records(program: &str, programs: &str) -> Step {
    Step::new(
        &[
            "llvm-cov",
            "export",
            "-format=lcov",
            program,
            &format!("-instr-profile={programs}/codecov/default.profdata"),
            &format!("{PACKAGE}/Sources/Eranos"),
        ],
        "the Swift tests' coverage",
        "xcrun",
    )
}

/// The action that prints what `records`, llvm-cov's line records, say ran.
///
/// # Errors
///
/// [`Failure::CoverageRecords`] when `records` have another form.
fn reported(records: &str) -> Result<Vec<Action>, Failure> {
    let records = Records::parse(records)?;
    let functions = records.functions();
    let lines = records.lines();

    Ok(vec![Action::report(
        Phase::Test,
        format!(
            "the Swift tests run {lines} lines and {functions} functions{}{}",
            functions.unrun, lines.unrun
        ),
    )])
}

/// The steps that test the package, print what the tests run of it, lint it,
/// analyse it, and build its documentation, each with warnings as errors.
#[must_use]
pub(crate) fn checks(metadata: &Metadata) -> Vec<Action> {
    let log = build_log(metadata).to_string_lossy().into_owned();

    vec![
        Action::run(
            Phase::Test,
            swift(
                &["test", "--package-path", PACKAGE, "--enable-code-coverage"],
                "the Swift tests",
            ),
        ),
        coverage(),
        Action::run(
            Phase::Lint,
            Step::new(&["lint", "--strict"], "SwiftLint", "swiftlint").in_directory(PACKAGE),
        ),
        Action::run(
            Phase::Lint,
            Step::new(
                &["analyze", "--strict", "--compiler-log-path", &log],
                "SwiftLint's analyser",
                "swiftlint",
            )
            .in_directory(PACKAGE),
        ),
        Action::run(
            Phase::Documentation,
            swift(
                &[
                    "package",
                    "--package-path",
                    PACKAGE,
                    "generate-documentation",
                    "--target",
                    "Eranos",
                    "--warnings-as-errors",
                ],
                "the Swift documentation",
            ),
        ),
    ]
}

/// Where the package is copied in `metadata`'s target directory, beside a
/// library built there: the instrumented one the coverage measures, or the
/// one whose identifiers count up that the examples print. The package keeps
/// the `XCFramework` the gates built.
fn copied_package(metadata: &Metadata) -> PathBuf {
    PathBuf::from(format!("{}/swift", metadata.target_directory))
}

/// What is cleared before the package is copied: the copy's sources, tests,
/// and examples, so a file the package no longer has leaves nothing behind,
/// its `XCFramework`, and the headers it gathers; the copy's builds stay, so
/// a later run builds only what changed.
#[must_use]
pub(crate) fn copied_directories(metadata: &Metadata) -> Vec<PathBuf> {
    let package = copied_package(metadata);

    vec![
        package.join("Sources"),
        package.join("Tests"),
        package.join("examples").join("Sources"),
        package.join("EranosFFI.xcframework"),
        PathBuf::from(format!("{}/headers", apple(metadata, Profile::Debug))),
    ]
}

/// The steps that copy the package, with the generated Swift, into
/// `metadata`'s target directory, and make its `XCFramework` of the shared
/// library there, which a program loads when it starts: the library's
/// instrumentation, when it has any, then writes a profile as the program
/// ends.
#[must_use]
pub(crate) fn copy(metadata: &Metadata) -> Vec<Step> {
    let package = copied_package(metadata).to_string_lossy().into_owned();
    let headers = format!("{}/headers", apple(metadata, Profile::Debug));
    let library = crate::gates::host_library_file(metadata, Profile::Debug);
    let mut steps = vec![
        Step::new(&["-p", &package], "the package's copy", "mkdir"),
        package_sources(&package, "the Swift package"),
    ];

    steps.extend(generated_module(metadata, &package));
    steps.extend(header_copies(metadata, Profile::Debug));
    steps.push(xcframework(
        &[library],
        &headers,
        &format!("{package}/EranosFFI.xcframework"),
        "the XCFramework of the copy's library",
    ));

    steps
}

/// The step that runs the copy's tests on its library.
#[must_use]
pub(crate) fn copy_tests(metadata: &Metadata) -> Step {
    Step::new(
        &[
            "test",
            "--package-path",
            &copied_package(metadata).to_string_lossy(),
        ],
        "the Swift tests",
        "swift",
    )
}

/// Where the examples' package sits in the copy, whose `..` it depends on.
fn copied_examples(metadata: &Metadata) -> String {
    format!("{}/examples", copied_package(metadata).display())
}

/// The steps that copy the examples' package into the copy of the package
/// and build every example there, on the copy's library.
#[must_use]
pub(crate) fn examples(metadata: &Metadata) -> Vec<Step> {
    let examples = copied_examples(metadata);

    vec![
        Step::new(&["-p", &examples], "the examples' directory", "mkdir"),
        Step::new(
            &[
                "-R",
                &format!("{EXAMPLES}/Package.swift"),
                &format!("{EXAMPLES}/Sources"),
                &examples,
            ],
            "the Swift examples",
            "cp",
        ),
        Step::new(
            &["build", "--package-path", &examples],
            "the Swift examples' build in the copy",
            "swift",
        ),
    ]
}

/// The step that prints the directory of the examples' programs.
#[must_use]
pub(crate) fn examples_directory(metadata: &Metadata) -> Step {
    Step::new(
        &[
            "build",
            "--package-path",
            &copied_examples(metadata),
            "--show-bin-path",
        ],
        "the Swift examples' directory",
        "swift",
    )
}

/// The Swift package's formatter, applied: the fixes of its linter, with the
/// package's settings, over the layer, its tests, and the examples.
#[must_use]
pub(crate) fn formats() -> Vec<Action> {
    vec![Action::run(
        Phase::Format,
        Step::new(&["lint", "--fix"], "the Swift format, applied", "swiftlint")
            .in_directory(PACKAGE),
    )]
}

#[cfg(test)]
mod tests;
