//! The Swift package's gates: the library of every Apple target, joined per
//! platform into one `XCFramework`, the generated Swift in the package, and
//! the package's build, tests, linters, and documentation, in that order,
//! stopping at the first that fails.

use std::assert_matches;

use super::*;
use crate::Failure;
use crate::plan;
use crate::tests::{FileOperation, METADATA, Recorder, swift_checks};

/// Runs the package's gates with `runner`, as the gates run them.
fn run(runner: &mut Recorder, metadata: &Metadata) -> Result<(), Failure> {
    plan::execute(runner, actions(metadata), &|_| true)
}

fn metadata() -> Metadata {
    Metadata::parse(METADATA).unwrap()
}

/// A platform left out of the framework, or a target built for none, would
/// ship a package that does not link on that platform.
#[test]
fn every_apple_target_builds_one_library_of_the_framework() {
    let targets: Vec<&str> = APPLE_LIBRARIES
        .iter()
        .flat_map(|library| library.targets.iter().copied())
        .collect();
    assert_eq!(targets.len(), 13);

    let steps = libraries(&metadata());
    assert_eq!(
        steps[0].command_line(),
        format!("rustup target add {}", targets.join(" "))
    );

    let build = steps[1].command_line();

    for target in &targets {
        assert!(build.contains(&format!("--target {target}")), "{target}");
    }

    let joined: Vec<String> = steps
        .iter()
        .filter(|step| step.command_line().starts_with("lipo"))
        .map(Step::command_line)
        .collect();
    assert_eq!(
        joined[0],
        "lipo -create /eranos/target/aarch64-apple-ios-sim/debug/liberanos_uniffi.a \
         /eranos/target/x86_64-apple-ios/debug/liberanos_uniffi.a \
         -output /eranos/target/apple/ios-simulator/liberanos_uniffi.a"
    );
    assert_eq!(joined.len(), 3);

    let framework = package(&metadata())[0].command_line();
    assert_eq!(framework.matches(" -library ").count(), 10);
    assert!(framework.contains("-library /eranos/target/aarch64-apple-ios/debug/liberanos_uniffi.a -headers /eranos/target/apple/headers"));
    assert!(framework.ends_with("-output bindings/swift/EranosFFI.xcframework"));
}

/// The package would build against a stale framework or stale generated
/// Swift, or the analyser would read a log that names no file or none of
/// the examples, if the steps ran in another order; the examples' earlier
/// build is cleared as the package's is, since an incremental build names
/// only what it compiles again.
#[test]
fn the_package_is_built_tested_linted_and_documented_in_order() {
    let mut recorder = Recorder::new();
    run(&mut recorder, &metadata()).unwrap();

    let mut expected = libraries(&metadata());
    expected.extend(package(&metadata()));
    expected.push(build());
    expected.push(build_examples());
    expected.extend(swift_checks(&metadata()));

    assert_eq!(recorder.steps, expected);
    assert_eq!(
        recorder.cleared,
        [Path::new(WORKSPACE).join("bindings/swift/EranosFFI.xcframework")]
    );
    assert_eq!(recorder.written, [build_log(&metadata())]);

    let cleared: Vec<String> = package(&metadata())[3..]
        .iter()
        .map(Step::command_line)
        .collect();
    assert_eq!(
        cleared,
        [
            "ERANOS_STRICT='1' swift package --package-path bindings/swift clean",
            "ERANOS_STRICT='1' swift package --package-path bindings/swift/examples clean",
        ]
    );
    assert_eq!(
        build_examples().command_line(),
        "ERANOS_STRICT='1' swift build --package-path bindings/swift/examples --verbose"
    );

    let lines: Vec<String> = swift_checks(&metadata())
        .iter()
        .map(Step::command_line)
        .collect();
    assert_eq!(
        lines,
        [
            "ERANOS_STRICT='1' swift test --package-path bindings/swift --enable-code-coverage",
            "ERANOS_STRICT='1' swift test --package-path bindings/swift --show-codecov-path",
            "find /programs -path *.xctest/Contents/MacOS/* -type f",
            "xcrun llvm-cov export -format=lcov /programs/EranosTests.xctest/Contents/MacOS/EranosTests -instr-profile=/programs/codecov/default.profdata bindings/swift/Sources/Eranos",
            "cd bindings/swift && swiftlint lint --strict",
            "cd bindings/swift && swiftlint analyze --strict --compiler-log-path /eranos/target/apple/swift-build.log",
            "ERANOS_STRICT='1' swift package --package-path bindings/swift generate-documentation --target Eranos --warnings-as-errors",
        ]
    );
}

/// A line or a function that no test runs would go unseen: the gates name
/// each, a closure on a line that ran included, and go on, since nothing
/// holds the layer to a level; only records they cannot read stop them.
#[test]
fn what_the_tests_leave_unrun_is_named_and_stops_nothing() {
    let mut recorder = Recorder::new();
    recorder.coverage = "SF:/Money.swift\nFN:1,getter\nFN:1,closure\nFNDA:1,getter\nFNDA:0,closure\nDA:1,1\nDA:2,0\nend_of_record\n".to_owned();
    run(&mut recorder, &metadata()).unwrap();

    assert_eq!(
        recorder.reported,
        [
            "the Swift tests run 1 of 2 lines and 1 of 2 functions\n  a function at /Money.swift:1\n  the line /Money.swift:2"
        ]
    );

    recorder.coverage = "{}".to_owned();
    assert_matches!(
        run(&mut recorder, &metadata()),
        Err(Failure::CoverageRecords(_))
    );
}

/// The framework is made in a cleared place once the libraries are built,
/// and the analyser reads a log the builds wrote: a framework that cannot be
/// cleared stops the gates after the libraries, and a log that cannot be
/// written stops them after the examples' build. That a failing step stops
/// the gates is the plan's claim.
#[test]
fn a_framework_or_a_log_the_gates_cannot_write_stops_the_swift_gates() {
    let mut unclear = Recorder::new();
    unclear.failing_files = Some(FileOperation::Clear);

    assert_matches!(run(&mut unclear, &metadata()), Err(Failure::Usage));
    assert_eq!(unclear.steps, libraries(&metadata()));

    let mut unwritten = Recorder::new();
    unwritten.failing_files = Some(FileOperation::Write);

    assert_matches!(run(&mut unwritten, &metadata()), Err(Failure::Usage));
    assert_eq!(unwritten.steps.last(), Some(&build_examples()));
}
