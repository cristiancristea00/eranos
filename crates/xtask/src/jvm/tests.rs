//! The JVM packages' shared steps. A Gradle run without deprecations as
//! errors would pass a build that the next Gradle refuses, and one without
//! the host library would test a stale one.

use std::assert_matches;

use super::*;
use crate::plan;
use crate::tests::{METADATA, Recorder};

/// Every Gradle run fails on a deprecation, runs in its project, and, for
/// the tests, loads the host library from cargo's target directory.
#[test]
fn every_gradle_run_fails_on_a_deprecation() {
    assert_eq!(
        gradle("bindings/kmp", &[":eranos:jvmTest"], "the tests").command_line(),
        "cd bindings/kmp && sh gradlew --warning-mode=fail :eranos:jvmTest"
    );
    assert_eq!(
        gradle_on_library(
            "bindings/java",
            &Metadata::parse(METADATA).unwrap(),
            &["test", "javadoc"],
            "the tests"
        )
        .command_line(),
        "cd bindings/java && sh gradlew --warning-mode=fail -Peranos.library=/eranos/target/debug test javadoc"
    );
}

/// An XML report of `elements`, as `JaCoCo` and Kover write it, up to its
/// totals.
fn report(elements: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?><report name=\"eranos\"><package name=\"eranos\">{elements}<counter type=\"BRANCH\" missed=\"9\" covered=\"9\"/></package></report>"
    )
}

/// A branch that no test takes would go unseen, or be looked for on another
/// line: the lines of each source file add up, and each with a branch that
/// was missed is named with how many it has. A report's totals, which the
/// lines give, are not counted again. `JaCoCo` writes its report on one line
/// and Kover an element on each.
#[test]
fn the_branches_of_every_line_add_up_and_the_missed_are_named() {
    for separator in ["", "\n"] {
        let elements = [
            "<sourcefile name=\"Money.java\">",
            "<line nr=\"12\" mi=\"0\" ci=\"4\" mb=\"1\" cb=\"3\"/>",
            "<line nr=\"13\" mi=\"0\" ci=\"4\" mb=\"0\" cb=\"2\"/>",
            "</sourcefile>",
            "<sourcefile name=\"Split.java\">",
            "<line nr=\"7\" mi=\"0\" ci=\"1\" mb=\"0\" cb=\"0\"/>",
            "<line nr=\"8\" mi=\"0\" ci=\"1\" mb=\"2\" cb=\"0\"/>",
            "</sourcefile>",
        ];
        let branches = branches(&report(&elements.join(separator))).unwrap();

        assert_eq!(branches.to_string(), "5 of 8");
        assert_eq!(
            branches.unrun,
            "\n  1 of the 4 branches at Money.java:12\n  2 of the 2 branches at Split.java:8"
        );
    }
}

/// A report the gates cannot read, or one of nothing, would otherwise read as
/// one of a layer without branches.
#[test]
fn a_report_of_another_form_is_refused() {
    for output in [
        String::new(),
        "{}".to_owned(),
        report(""),
        // A line outside any source file, and one of a file without a name.
        report("<line nr=\"1\" mb=\"0\" cb=\"0\"/>"),
        report("<sourcefile id=\"1\"><line nr=\"1\" mb=\"0\" cb=\"0\"/>"),
        // An attribute that is missing, no count, or not closed.
        report("<sourcefile name=\"A\"><line mb=\"0\" cb=\"0\"/>"),
        report("<sourcefile name=\"A\"><line nr=\"1\" cb=\"0\"/>"),
        report("<sourcefile name=\"A\"><line nr=\"1\" mb=\"-1\" cb=\"0\"/>"),
        report("<sourcefile name=\"A\"><line nr=\"1\" mb=\"0\" cb=\"none\"/>"),
        "<sourcefile name=\"A\"><line nr=\"1\" mb=\"0\" cb=\"0".to_owned(),
    ] {
        assert_matches!(
            branches(&output),
            Err(Failure::CoverageRecords(_)),
            "{output}"
        );
    }
}

/// The gates print what the tests took of a package's branches, whatever it
/// is, and stop only at a report they cannot read.
#[test]
fn a_package_s_branches_are_printed_and_hold_nothing_up() {
    let run = |branches: String| {
        let mut recorder = Recorder::new();
        recorder.branches = branches;

        let action = branch_report("Java", "bindings/java/report.xml");
        let outcome = plan::execute(&mut recorder, vec![action], &|_| true);

        assert_eq!(
            recorder.steps[0].command_line(),
            "cat bindings/java/report.xml"
        );

        outcome.map(|()| recorder.reported)
    };

    assert_eq!(
        run(report(
            "<sourcefile name=\"Money.java\"><line nr=\"12\" mb=\"1\" cb=\"3\"/>"
        ))
        .unwrap(),
        ["the Java tests take 3 of 4 branches\n  1 of the 4 branches at Money.java:12"]
    );
    assert_matches!(run("{}".to_owned()), Err(Failure::CoverageRecords(_)));
}
