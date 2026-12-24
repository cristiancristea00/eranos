//! The command line: each command runs what it names, and anything else is a
//! usage error that lists the commands.

use std::assert_matches;
use std::path::{Path, PathBuf};

use super::*;
use crate::gates::Metadata;
use crate::plan;
use crate::process::{Step, WORKSPACE};

/// Two packages as `cargo metadata --no-deps --format-version 1` prints
/// them: one with a library, a test, and two examples, one with a binary.
pub(crate) const METADATA: &str = r#"{
    "packages": [
        {
            "name": "eranos",
            "targets": [
                {"kind": ["lib"], "name": "eranos"},
                {"kind": ["example"], "name": "quickstart"},
                {"kind": ["test"], "name": "scenarios"},
                {"kind": ["example"], "name": "persistence"}
            ]
        },
        {
            "name": "xtask",
            "targets": [{"kind": ["bin"], "name": "xtask"}, {"kind": ["example"], "name": "demo"}]
        }
    ],
    "target_directory": "/eranos/target",
    "version": 1
}"#;

/// Line records as `llvm-cov export -format=lcov` prints them, of a program
/// whose tests ran every line and every function.
const COVERED: &str = "SF:/eranos/include/eranos.h
FN:1,tests.c:eranosFirst
FNDA:1,tests.c:eranosFirst
DA:1,1
end_of_record
";

/// What `cargo llvm-cov show-env --sh` prints, cut to two variables: where
/// a program writes its coverage, and the wrapper that instruments a build.
pub(crate) const EXPORTS: &str =
    "export LLVM_PROFILE_FILE='/eranos/target/llvm-cov-target/eranos-%p-%14m.profraw'
export RUSTC_WRAPPER=/cargo-llvm-cov
";

/// What `swift build --show-bin-path` prints: the directory of the built
/// programs, and a new line.
const PROGRAMS: &str = "/programs\n";

/// What `swift test --show-codecov-path` prints: `SwiftPM`'s report of the
/// coverage, below the directory of the built programs, and a new line.
const CODECOV: &str = "/programs/codecov/Eranos.json\n";

/// The program that runs the Swift package's tests, below the directory of
/// the built programs.
const TEST_PROGRAM: &str = "/programs/EranosTests.xctest/Contents/MacOS/EranosTests";

/// An XML report as `JaCoCo` and Kover write it, of a program whose tests took
/// every branch.
const BRANCHES: &str = r#"<report name="eranos"><package name="eranos"><sourcefile name="Money.java"><line nr="12" mi="0" ci="4" mb="0" cb="2"/><counter type="BRANCH" missed="0" covered="2"/></sourcefile></package></report>"#;

/// A runner that records every step instead of running it, answers the step
/// that prints async-lock's features with `tree`, the one that prints Node's
/// version with `node`, those that print the C, C++, and Swift tests' coverage
/// with `coverage`, those that print the Java and Kotlin tests' branches with
/// `branches`, those that say where the Swift tests and their coverage are
/// with [`TEST_PROGRAM`] and [`CODECOV`], the one that prints cargo-llvm-cov's
/// environment with `exports`, the one that prints the directory of the Swift
/// examples' programs with [`PROGRAMS`], the one that lists the paths
/// `.gitignore` ignores with `ignored`, and every other output with
/// `metadata`, records every directory it clears or creates, every file it
/// writes, and every text it reports, builds for Apple platforms when `apple`,
/// has set only the environment variables `variables`, and fails at the step
/// `failing` or at every file operation of the kind `failing_files`.
#[derive(Debug, Default)]
pub(crate) struct Recorder {
    pub(crate) apple: bool,
    pub(crate) branches: String,
    pub(crate) cleared: Vec<PathBuf>,
    pub(crate) coverage: String,
    pub(crate) created: Vec<PathBuf>,
    exports: String,
    pub(crate) ignored: String,
    pub(crate) metadata: String,
    pub(crate) node: String,
    pub(crate) reported: Vec<String>,
    pub(crate) steps: Vec<Step>,
    pub(crate) tree: String,
    pub(crate) variables: Vec<&'static str>,
    pub(crate) written: Vec<PathBuf>,
    pub(crate) failing: Option<Step>,
    pub(crate) failing_files: Option<FileOperation>,
}

/// A kind of file operation a runner does besides running steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FileOperation {
    /// Clearing a directory.
    Clear,
    /// Creating a directory.
    Create,
    /// Writing a file.
    Write,
}

impl Recorder {
    /// A recorder that answers with [`METADATA`], a tree without features,
    /// Node 24, [`COVERED`], and [`BRANCHES`], builds for Apple platforms, has set every
    /// variable the Kotlin, Kotlin Multiplatform, and C and C++ gates need,
    /// and fails at no step.
    pub(crate) fn new() -> Self {
        Self {
            apple: true,
            branches: BRANCHES.to_owned(),
            coverage: COVERED.to_owned(),
            exports: EXPORTS.to_owned(),
            metadata: METADATA.to_owned(),
            node: "v24.21.0\n".to_owned(),
            variables: [
                kotlin::VARIABLES.as_slice(),
                kmp::VARIABLES.as_slice(),
                &[capi::VARIABLE],
            ]
            .concat(),
            ..Self::default()
        }
    }

    /// Records `step`, and fails if it is the failing one.
    fn record(&mut self, step: &Step) -> Result<(), Failure> {
        self.steps.push(step.clone());

        (self.failing.as_ref() != Some(step)).ok_or(Failure::Usage)
    }
}

impl Runner for Recorder {
    fn run(&mut self, step: &Step) -> Result<(), Failure> {
        self.record(step)
    }

    fn output(&mut self, step: &Step) -> Result<String, Failure> {
        self.record(step)?;

        if *step == gates::lock_features() {
            Ok(self.tree.clone())
        } else if *step == web::node() {
            Ok(self.node.clone())
        } else if [capi::C_PACKAGE, capi::CPP_PACKAGE]
            .iter()
            .any(|&package| *step == capi::coverage(package, "/LLVM_HOME"))
            || *step == swift::line_records(TEST_PROGRAM, "/programs")
        {
            Ok(self.coverage.clone())
        } else if *step == swift::test_program("/programs") {
            Ok(format!("{TEST_PROGRAM}\n"))
        } else if step.command_line().ends_with("--show-codecov-path") {
            Ok(CODECOV.to_owned())
        } else if step.command_line().starts_with("cat ") {
            Ok(self.branches.clone())
        } else if step
            .command_line()
            .ends_with("cargo llvm-cov show-env --sh")
        {
            Ok(self.exports.clone())
        } else if step.command_line().ends_with("--show-bin-path") {
            Ok(PROGRAMS.to_owned())
        } else if *step == clean::listing() {
            Ok(self.ignored.clone())
        } else {
            Ok(self.metadata.clone())
        }
    }

    fn probe(&mut self, step: &Step) -> Option<String> {
        self.output(step).ok()
    }

    fn report(&mut self, text: &str) {
        self.reported.push(text.to_owned());
    }

    fn clear(&mut self, directory: &Path) -> Result<(), Failure> {
        self.cleared.push(directory.to_owned());

        (Some(FileOperation::Clear) != self.failing_files).ok_or(Failure::Usage)
    }

    fn create(&mut self, directory: &Path) -> Result<(), Failure> {
        self.created.push(directory.to_owned());

        (Some(FileOperation::Create) != self.failing_files).ok_or(Failure::Usage)
    }

    fn write(&mut self, path: &Path, _contents: &str) -> Result<(), Failure> {
        self.written.push(path.to_owned());

        (Some(FileOperation::Write) != self.failing_files).ok_or(Failure::Usage)
    }

    fn builds_apple_platforms(&self) -> bool {
        self.apple
    }

    fn variable(&self, name: &str) -> Option<String> {
        self.variables.contains(&name).then(|| format!("/{name}"))
    }
}

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|&word| word.to_owned()).collect()
}

/// A `clean` command line, and the clean it names.
struct CleanLine {
    /// The command line's words.
    line: &'static [&'static str],
    /// Whether the clean removes or only prints.
    mode: Mode,
    /// What the clean reaches.
    scope: Scope,
}

/// What a clean did: whether it passed, and the steps it ran.
#[derive(Debug, PartialEq, Eq)]
struct CleanOutcome {
    passed: bool,
    steps: Vec<Step>,
}

/// The steps of the Swift package's checks, with those that read where its
/// tests' coverage is, which follow the step that says it.
pub(crate) fn swift_checks(metadata: &Metadata) -> Vec<Step> {
    let mut steps = plan::steps(&swift::checks(metadata));
    steps.splice(
        2..2,
        [
            swift::test_program("/programs"),
            swift::line_records(TEST_PROGRAM, "/programs"),
        ],
    );

    steps
}

/// The ports' steps: of the two examples of eranos that [`METADATA`] lists,
/// the Swift ports only where `apple`, the Kotlin ports over each package's
/// bindings, the Java ports, the TypeScript ports in their copy of the
/// package, the C and the C++ ports, each language's built before any runs,
/// and the Python ports in their copy of the package; the recorder answers
/// the programs' directory with [`PROGRAMS`], and an example of another
/// package has no port.
fn ported(metadata: &Metadata, apple: bool) -> Vec<Step> {
    let sequential = metadata.inner(ports::DIRECTORY);
    let mut steps = vec![
        ports::library(&sequential),
        kmp::sequential_library(&sequential),
        web::sequential_library(&sequential),
        capi::sequential_library(&sequential),
    ];

    steps.extend(gates::generators(&sequential));

    if apple {
        steps.extend(swift::copy(&sequential));
        steps.extend(swift::examples(&sequential));
        steps.push(swift::examples_directory(&sequential));
        steps.extend(
            ["quickstart", "persistence"].map(|example| ports::port("Swift", example, "/programs")),
        );
    }

    steps.push(kotlin::ports(metadata));
    steps.extend(
        ["quickstart", "persistence"]
            .map(|example| jvm::port(&kotlin::JVM, example, "/JAVA_HOME", &sequential)),
    );

    steps.push(kmp::ports("/JAVA_HOME"));
    steps.extend(
        ["quickstart", "persistence"]
            .map(|example| jvm::port(&kmp::JVM, example, "/JAVA_HOME", &sequential)),
    );

    steps.push(java::ports(metadata));
    steps.extend(
        ["quickstart", "persistence"]
            .map(|example| jvm::port(&java::JVM, example, "/JAVA_HOME", &sequential)),
    );

    steps.extend(web::copy(&sequential));
    steps.push(web::copied_generator(&sequential));
    steps.extend(["quickstart", "persistence"].map(|example| web::port(example, &sequential)));

    for package in [capi::C_PACKAGE, capi::CPP_PACKAGE] {
        steps.extend(
            ["quickstart", "persistence"]
                .map(|example| capi::port_build(package, "/LLVM_HOME", &sequential, example)),
        );
        steps.extend(
            ["quickstart", "persistence"].map(|example| capi::port(package, example, &sequential)),
        );
    }

    steps.extend(python::copy(&sequential));
    steps.extend(["quickstart", "persistence"].map(|example| python::port(example, &sequential)));

    steps
}

/// What the ports of every language clear, the Swift ports' copy only where
/// `apple`.
fn ported_cleared(sequential: &Metadata, apple: bool) -> Vec<PathBuf> {
    ports::cleared(sequential, &ports::runnable(&ports::LANGUAGES, apple))
}

/// The steps of the packages the gates check last, alike on every machine:
/// the C and C++ packages over eranos-capi's library, then the Python
/// package.
fn last_packages(metadata: &Metadata) -> Vec<Step> {
    let mut steps = vec![capi::library()];

    for package in [capi::C_PACKAGE, capi::CPP_PACKAGE] {
        steps.push(capi::headers(package));
        steps.extend(capi::tests(package, "/LLVM_HOME", metadata));
        steps.push(capi::coverage(package, "/LLVM_HOME"));
        steps.extend(plan::steps(&capi::checks(package, "/LLVM_HOME")));
    }

    steps.extend([
        python::module(metadata),
        python::library(metadata),
        python::environment(),
    ]);
    steps.extend(plan::steps(&python::checks()));

    steps
}

/// `gates` runs every check, reads async-lock's features, lists the
/// examples, runs each one, builds the host library, generates every
/// language's sources into a cleared directory, runs the Swift package's
/// gates where the machine builds for Apple platforms, and the Kotlin,
/// Java, TypeScript, Kotlin Multiplatform, C, C++, and Python packages', the
/// Kotlin Multiplatform package with its Apple libraries only where the
/// machine builds them, then the ports, the Swift ones only there; if it ran
/// less, `cargo xtask gates` would pass commits the documented gates refuse.
#[test]
fn gates_runs_every_check_every_example_and_every_generator() {
    let mut recorder = Recorder::new();
    run(&words(&["gates"]), &mut recorder).unwrap();

    let metadata = Metadata::parse(METADATA).unwrap();
    let mut expected = gates::checks();

    expected.push(gates::lock_features());
    expected.push(gates::metadata());
    expected.extend(
        gates::examples(&metadata)
            .into_iter()
            .map(|example| example.step),
    );

    expected.push(gates::host_library());
    expected.extend(gates::generators(&metadata));

    let mut packages = kotlin::libraries();
    packages.extend(kotlin::sources(&metadata));
    packages.extend(plan::steps(&kotlin::checks(&metadata)));

    packages.extend(java::sources(&metadata));
    packages.extend(plan::steps(&java::checks(&metadata)));

    packages.push(web::node());
    packages.extend(web::library());
    packages.push(web::install());
    packages.push(web::generator());
    packages.extend(plan::steps(&web::checks()));
    packages.extend(plan::steps(&web::package()));

    let mut elsewhere_packages = packages.clone();
    packages.extend(plan::steps(&kmp::checks("/JAVA_HOME", true)));
    elsewhere_packages.extend(plan::steps(&kmp::checks("/JAVA_HOME", false)));
    packages.extend(last_packages(&metadata));
    elsewhere_packages.extend(last_packages(&metadata));
    packages.extend(ported(&metadata, true));
    elsewhere_packages.extend(ported(&metadata, false));

    let sequential = metadata.inner(ports::DIRECTORY);
    let native_cleared = [capi::C_PACKAGE, capi::CPP_PACKAGE]
        .map(|package| {
            [
                capi::directory(package, "generated"),
                capi::directory(package, "build"),
            ]
        })
        .concat();
    let mut native_created = [capi::C_PACKAGE, capi::CPP_PACKAGE]
        .map(|package| capi::directory(package, "build"))
        .to_vec();

    native_created.extend(
        [capi::C_PACKAGE, capi::CPP_PACKAGE]
            .map(|package| capi::package_directory(package, &sequential)),
    );

    let cleared = gates::generated(&metadata);
    let mut elsewhere = Recorder::new();

    elsewhere.apple = false;
    run(&words(&["gates"]), &mut elsewhere).unwrap();

    assert_eq!(
        elsewhere.steps,
        [expected.clone(), elsewhere_packages].concat()
    );
    assert_eq!(
        elsewhere.cleared,
        [
            cleared.clone(),
            kotlin::generated_sources(),
            java::generated_sources(),
            web::generated_sources(),
            web::bundle(),
        ]
        .into_iter()
        .chain(native_cleared.clone())
        .chain([python::documentation()])
        .chain(ported_cleared(&sequential, false))
        .collect::<Vec<_>>()
    );
    assert_eq!(elsewhere.created, native_created);

    expected.extend(swift::libraries(&metadata));
    expected.extend(swift::package(&metadata));
    expected.push(swift::build());
    expected.push(swift::build_examples());
    expected.extend(swift_checks(&metadata));
    expected.extend(packages);

    assert_eq!(recorder.steps, expected);
    assert_eq!(
        recorder.cleared,
        [
            cleared,
            Path::new(WORKSPACE).join("bindings/swift/EranosFFI.xcframework"),
            kotlin::generated_sources(),
            java::generated_sources(),
            web::generated_sources(),
            web::bundle(),
        ]
        .into_iter()
        .chain(native_cleared)
        .chain([python::documentation()])
        .chain(ported_cleared(&sequential, true))
        .collect::<Vec<_>>()
    );
    assert_eq!(recorder.created, native_created);
}

/// `coverage` measures the Rust tests and the glue, and ends with the
/// report; if it ran less, the report would read the glue as unrun.
#[test]
fn coverage_measures_everything_and_ends_with_the_report() {
    let mut recorder = Recorder::new();
    run(&words(&["coverage"]), &mut recorder).unwrap();

    assert_eq!(recorder.steps.first(), Some(&gates::metadata()));
    assert_eq!(recorder.steps.last(), Some(&coverage::report()));
}

/// `generate` writes the C glue's bridge, a file per module, and lays it
/// out.
#[test]
fn generate_writes_the_bridge_and_lays_it_out() {
    let mut recorder = Recorder::new();
    run(&words(&["generate"]), &mut recorder).unwrap();

    assert_eq!(recorder.written.len(), 2);
    assert_eq!(recorder.steps, [generate::format()]);
}

/// Each command line runs the command it names, with the languages and the
/// example it names: `gates --rust` the Rust part, `gates --language` the
/// gates of its language's package, `test`, `lint`, and `format` their
/// language's part, `package` its release packages, `examples` its example's
/// ports in the languages it names, and `doctor` the check of every tool; a
/// line that ran another would check what nobody asked for.
#[test]
fn every_command_line_runs_what_it_names() {
    let from_line = |line: &[&str]| {
        let mut recorder = Recorder::new();
        run(&words(line), &mut recorder).unwrap();

        recorder.steps
    };
    let from_call = |command: &dyn Fn(&mut Recorder) -> Result<(), Failure>| {
        let mut recorder = Recorder::new();
        command(&mut recorder).unwrap();

        recorder.steps
    };

    assert_eq!(
        from_line(&["gates", "--rust"]),
        from_call(&|recorder| gates::run(recorder, Part::Rust))
    );
    assert_eq!(
        from_line(&["gates", "--language", "python"]),
        from_call(&|recorder| commands::package_gates(recorder, &[Language::Python]))
    );
    assert_eq!(
        from_line(&["test", "python"]),
        from_call(&|recorder| commands::test(recorder, &[Language::Python]))
    );
    assert_eq!(
        from_line(&["lint", "all"]),
        from_call(&|recorder| commands::lint(recorder, &Language::ALL))
    );
    assert_eq!(
        from_line(&["format", "rust"]),
        from_call(&|recorder| commands::format(recorder, &[Language::Rust]))
    );
    assert_eq!(
        from_line(&["package", "c"]),
        from_call(&|recorder| commands::package(recorder, &[Language::Capi]))
    );
    assert_eq!(
        from_line(&["examples"]),
        from_call(&|recorder| commands::examples(recorder, None, &ports::LANGUAGES))
    );
    assert_eq!(
        from_line(&["examples", "--language", "c"]),
        from_call(&|recorder| commands::examples(recorder, None, &[Language::Capi]))
    );
    assert_eq!(
        from_line(&["examples", "persistence"]),
        from_call(&|recorder| commands::examples(recorder, Some("persistence"), &ports::LANGUAGES))
    );
    assert_eq!(
        from_line(&["examples", "persistence", "--language", "web"]),
        from_call(&|recorder| commands::examples(recorder, Some("persistence"), &[Language::Web]))
    );

    // The recorder's machine lacks the tools only cargo's list names, so the
    // doctor fails both ways, having checked the same tools.
    let mut routed = Recorder::new();
    let mut called = Recorder::new();

    assert_matches!(
        (
            run(&words(&["doctor"]), &mut routed),
            doctor::run(&mut called)
        ),
        (Err(Failure::Doctor(3)), Err(Failure::Doctor(3)))
    );
    assert_eq!(routed.steps, called.steps);

    for line in [
        &["test", "typescript"][..],
        &["lint", "typescript"],
        &["format", "typescript"],
        &["examples", "--language", "rust"],
        &["examples", "quickstart", "--language", "rust"],
        &["gates", "--language", "rust"],
        &["package", "rust"],
    ] {
        let mut refused = Recorder::new();
        let failure = run(&words(line), &mut refused).unwrap_err();

        assert_matches!(failure, Failure::Language { .. }, "{line:?}");
        assert!(refused.steps.is_empty(), "{line:?}");
    }
}

/// Each `clean` command line runs the clean it names, its flags in either
/// order; one that ran another would remove more than was asked, or print
/// instead of removing. Only a clean that reaches the caches fails without
/// `HOME`, and only a dry run runs cargo's own, so each line's outcome and
/// steps show which clean it ran.
#[test]
fn every_clean_command_line_runs_the_clean_it_names() {
    let outcome = |clean: &dyn Fn(&mut Recorder) -> Result<(), Failure>, home: bool| {
        let mut recorder = Recorder::new();
        recorder.ignored = "bindings/c/build/\0".to_owned();

        if home {
            recorder.variables.push("HOME");
        }

        let passed = clean(&mut recorder).is_ok();

        CleanOutcome {
            passed,
            steps: recorder.steps,
        }
    };

    for CleanLine { line, mode, scope } in [
        CleanLine {
            line: &["clean"],
            mode: Mode::Remove,
            scope: Scope::Repository,
        },
        CleanLine {
            line: &["clean", "--caches"],
            mode: Mode::Remove,
            scope: Scope::WithCaches,
        },
        CleanLine {
            line: &["clean", "--caches", "--dry-run"],
            mode: Mode::DryRun,
            scope: Scope::WithCaches,
        },
        CleanLine {
            line: &["clean", "--dry-run", "--caches"],
            mode: Mode::DryRun,
            scope: Scope::WithCaches,
        },
        CleanLine {
            line: &["clean", "--dry-run"],
            mode: Mode::DryRun,
            scope: Scope::Repository,
        },
    ] {
        for home in [true, false] {
            assert_eq!(
                outcome(&|recorder| run(&words(line), recorder), home),
                outcome(&|recorder| clean::run(recorder, scope, mode), home),
                "{line:?} {home}"
            );
        }
    }
}

/// `help` succeeds and runs nothing.
#[test]
fn help_runs_nothing_and_succeeds() {
    let mut recorder = Recorder::new();
    run(&words(&["help"]), &mut recorder).unwrap();

    assert_eq!(recorder.steps, Vec::<Step>::new());
}

/// No command, an unknown one, or a known one with more words is a usage
/// error that runs nothing, so a mistyped gate run never passes for one.
#[test]
fn anything_but_one_known_command_is_a_usage_error() {
    for line in [
        &[][..],
        &["gate"],
        &["gates", "--all"],
        &["gates", "--language"],
        &["gates", "--rust", "--language", "python"],
        &["help", "gates"],
        &["test"],
        &["test", "python", "rust"],
        &["format"],
        &["examples", "quickstart", "persistence"],
        &["examples", "--language"],
        &["clean", "--caches", "--caches"],
        &["clean", "--dry-run", "--dry-run"],
        &["clean", "--force"],
        &["clean", "all"],
    ] {
        let mut recorder = Recorder::new();
        let failure = run(&words(line), &mut recorder).unwrap_err();

        assert_matches!(failure, Failure::Usage, "{line:?}");
        assert!(recorder.steps.is_empty(), "{line:?}");
    }
}

/// The usage error lists every command, so the fix is on screen.
#[test]
fn a_usage_error_lists_every_command() {
    let message = Failure::Usage.to_string();
    assert!(message.starts_with("unknown command\n\nusage: cargo xtask <command>"));

    for command in [
        "clean", "coverage", "doctor", "examples", "format", "gates", "generate", "help", "lint",
        "package", "test",
    ] {
        assert!(message.contains(&format!("\n  {command} ")), "{command}");
    }
}

/// A missing variable names itself and where the setup is described, so
/// the fix is on screen.
#[test]
fn a_missing_variable_names_itself_and_the_setup() {
    assert_eq!(
        Failure::Variable("ANDROID_HOME").to_string(),
        "ANDROID_HOME is not set; docs/DEVELOPMENT.md § 1 says where it points"
    );
}

/// Another Node names the version found, the one the gates need, and where
/// the setup is described, so the fix is on screen.
#[test]
fn another_node_names_itself_and_the_setup() {
    assert_eq!(
        Failure::Node("v26.1.0".to_owned()).to_string(),
        "the gates run on Node 24, the oldest the package supports, and found v26.1.0; docs/DEVELOPMENT.md § 1 says how to put it first on PATH"
    );
}

/// A metadata failure says where the JSON came from and why it was refused.
#[test]
fn a_metadata_failure_names_cargo_metadata_and_the_reason() {
    let reason = serde_json::from_str::<serde_json::Value>("{").unwrap_err();
    let message = Failure::Metadata(reason).to_string();

    assert!(
        message.starts_with("cargo metadata printed JSON the gates cannot read: EOF"),
        "{message}"
    );
}
