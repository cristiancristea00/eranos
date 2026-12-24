//! The gates of the C and C++ packages: eranos-capi's static library, the C
//! and C++ headers that Diplomat generates from it beneath each package's
//! hand-written layer, and each package's tests, built with warnings as errors
//! and run under `AddressSanitizer` and `UndefinedBehaviorSanitizer`, with their
//! coverage of the layer, format, lint, and documentation; and the ports of
//! the examples, built the same way on a library whose identifiers count up.

use std::collections::{BTreeMap, HashMap};
use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::Failure;
use crate::gates::Metadata;
use crate::language::Language;
use crate::plan::{Action, Phase};
use crate::process::{Runner, Step, Variable, WORKSPACE};

/// The environment variable that names the LLVM installation whose tools the
/// gates run: its clang builds the tests with the sanitizers and with
/// coverage, and its llvm-profdata, llvm-cov, clang-format, and clang-tidy
/// read and check them. Homebrew's `llvm` is keg-only, so its tools are not
/// on `PATH`, and Xcode's clang comes without the linters.
pub(crate) const VARIABLE: &str = "LLVM_HOME";

/// The libraries eranos-capi's static library needs besides the C library,
/// as `rustc --print native-static-libs` lists them for the host.
const SYSTEM_LIBRARIES: &[&str] = if cfg!(target_os = "macos") {
    &["-liconv"]
} else {
    &["-lgcc_s", "-lutil", "-lrt", "-lpthread", "-lm", "-ldl"]
};

/// One of the two packages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Package {
    /// The package's name in the gates' headings: C or C++.
    pub(crate) name: &'static str,
    /// The package's directory, from the workspace root.
    directory: &'static str,
    /// The language Diplomat generates the package's headers in.
    language: &'static str,
    /// The compiler, in LLVM's `bin` directory.
    compiler: &'static str,
    /// The flags of the language the package's code keeps to: its standard,
    /// and for C++ no exceptions, so that a `throw` or a `try` in a header
    /// fails the build.
    dialect: &'static [&'static str],
    /// The tests, from the package's directory: one source per subject, the
    /// support they share, and the list that runs them, its header declaring
    /// every test.
    tests: &'static [&'static str],
    /// The hand-written headers, from the package's directory: the layer
    /// the tests cover and the formatter checks.
    headers: &'static [&'static str],
    /// The ports of the examples, from the package's directory: the report
    /// module they share, its header and its source, and one program per
    /// example, which the formatter and the linter check.
    examples: &'static [&'static str],
}

/// The C package: the hand-written C header over Diplomat's C API.
pub(crate) const C_PACKAGE: Package = Package {
    name: "C",
    directory: "bindings/c",
    language: "c",
    compiler: "clang",
    dialect: &["-std=c23"],
    tests: &[
        "tests/asynchronous.c",
        "tests/entries.c",
        "tests/expense_group.c",
        "tests/support.c",
        "tests/support.h",
        "tests/tests.c",
        "tests/tests.h",
        "tests/values.c",
    ],
    headers: &[
        "include/eranos.h",
        "include/eranos/calendar.h",
        "include/eranos/category.h",
        "include/eranos/contact.h",
        "include/eranos/currency_code.h",
        "include/eranos/detail.h",
        "include/eranos/error.h",
        "include/eranos/expense.h",
        "include/eranos/failures.h",
        "include/eranos/expense_group.h",
        "include/eranos/expense_group_reader.h",
        "include/eranos/expense_group_writer.h",
        "include/eranos/identifiers.h",
        "include/eranos/members.h",
        "include/eranos/money.h",
        "include/eranos/ratios.h",
        "include/eranos/split.h",
        "include/eranos/text.h",
        "include/eranos/totals.h",
        "include/eranos/transfer.h",
    ],
    examples: &[
        "examples/grand_tour.c",
        "examples/members_and_accounts.c",
        "examples/multi_currency.c",
        "examples/persistence.c",
        "examples/quickstart.c",
        "examples/report.c",
        "examples/report.h",
        "examples/restaurant_bill.c",
        "examples/settling_up.c",
        "examples/split_methods.c",
    ],
};

/// The C++ package: the hand-written C++ layer over Diplomat's C++ classes.
pub(crate) const CPP_PACKAGE: Package = Package {
    name: "C++",
    directory: "bindings/cpp",
    language: "cpp",
    compiler: "clang++",
    dialect: &["-std=c++23", "-fno-exceptions"],
    tests: &[
        "tests/asynchronous.cpp",
        "tests/entries.cpp",
        "tests/expense_group.cpp",
        "tests/records.cpp",
        "tests/support.hpp",
        "tests/tests.cpp",
        "tests/tests.hpp",
        "tests/values.cpp",
    ],
    headers: &[
        "include/eranos.hpp",
        "include/eranos/calendar.hpp",
        "include/eranos/category.hpp",
        "include/eranos/contact.hpp",
        "include/eranos/currency_code.hpp",
        "include/eranos/detail/conversions.hpp",
        "include/eranos/detail/declarations.hpp",
        "include/eranos/error.hpp",
        "include/eranos/expense.hpp",
        "include/eranos/failures.hpp",
        "include/eranos/expense_group.hpp",
        "include/eranos/expense_group_reader.hpp",
        "include/eranos/expense_group_writer.hpp",
        "include/eranos/identifiers.hpp",
        "include/eranos/members.hpp",
        "include/eranos/money.hpp",
        "include/eranos/ratios.hpp",
        "include/eranos/split.hpp",
        "include/eranos/totals.hpp",
        "include/eranos/transfer.hpp",
    ],
    examples: &[
        "examples/grand_tour.cpp",
        "examples/members_and_accounts.cpp",
        "examples/multi_currency.cpp",
        "examples/persistence.cpp",
        "examples/quickstart.cpp",
        "examples/report.cpp",
        "examples/report.hpp",
        "examples/restaurant_bill.cpp",
        "examples/settling_up.cpp",
        "examples/split_methods.cpp",
    ],
};

/// The C and C++ packages' gates, in order: the library, then for each
/// package its headers in a cleared `generated` directory, its tests in a
/// new `build` directory, their coverage of the hand-written layer, which
/// must be whole, and its checks.
///
/// # Errors
///
/// [`Failure::Variable`] when [`VARIABLE`] is not set.
pub(crate) fn actions(runner: &impl Runner, metadata: &Metadata) -> Result<Vec<Action>, Failure> {
    let llvm = runner.required(VARIABLE)?;
    let mut actions = vec![Action::run(Phase::Prepare, library())];

    for package in [C_PACKAGE, CPP_PACKAGE] {
        for name in ["generated", "build"] {
            actions.push(Action::clear(Phase::Prepare, directory(package, name)));
        }

        actions.push(Action::create(Phase::Prepare, directory(package, "build")));
        actions.push(Action::run(Phase::Prepare, headers(package)));

        actions.extend(Action::runs(Phase::Test, tests(package, &llvm, metadata)));
        actions.push(Action::read(
            Phase::Test,
            coverage(package, &llvm),
            move |report| check_coverage(package, &report).map(|()| Vec::new()),
        ));

        actions.extend(checks(package, &llvm));
    }

    Ok(actions)
}

/// The step that builds eranos-capi's static library, which the tests link.
#[must_use]
pub(crate) fn library() -> Step {
    Step::cargo(
        &["build", "--package", "eranos-capi"],
        "the static library of eranos-capi",
    )
}

/// The step that builds eranos-capi's static library with identifiers that
/// count up, into `sequential`'s target directory, which the ports link.
#[must_use]
pub(crate) fn sequential_library(sequential: &Metadata) -> Step {
    Step::cargo(
        &[
            "build",
            "--package",
            "eranos-capi",
            "--features",
            "sequential-ids",
        ],
        "the static library of eranos-capi, with identifiers that count up",
    )
    .with_variable("CARGO_TARGET_DIR", &sequential.target_directory)
}

/// The directory `name` of `package`: `generated`, where Diplomat's headers
/// go, and `build`, where the tests, their coverage, and the documentation
/// go; the gates clear both first, so nothing an earlier run left behind is
/// read.
#[must_use]
pub(crate) fn directory(package: Package, name: &str) -> PathBuf {
    Path::new(WORKSPACE).join(package.directory).join(name)
}

/// The step that generates `package`'s headers from the library's bridge
/// into its `generated` directory, which the package includes as system
/// headers, so no warning of the generated code fails a build.
#[must_use]
pub(crate) fn headers(package: Package) -> Step {
    Step::new(
        &[
            package.language,
            "generated",
            "--entry",
            "../../crates/eranos-capi/src/lib.rs",
        ],
        &format!("the headers Diplomat generates for {}", package.name),
        "diplomat-tool",
    )
    .in_directory(package.directory)
}

/// The flags of every build of `package` under the sanitizers, the tests'
/// and the ports': its dialect, warnings as errors, debugging information,
/// and `AddressSanitizer` and `UndefinedBehaviorSanitizer`, whose every
/// finding ends the run.
fn sanitised(package: Package) -> Vec<&'static str> {
    let mut flags = package.dialect.to_vec();
    flags.extend([
        "-Wall",
        "-Wextra",
        "-Wpedantic",
        "-Werror",
        "-g",
        "-fsanitize=address,undefined",
        "-fno-sanitize-recover=all",
        "-fno-omit-frame-pointer",
    ]);

    flags
}

/// The sources among `files`, the ones that compile, in `package`'s language:
/// a header is read where a source includes it.
fn sources<'file>(
    package: Package,
    files: &'file [&'file str],
) -> impl Iterator<Item = &'file str> {
    let extension = format!(".{}", package.language);

    files
        .iter()
        .copied()
        .filter(move |file| file.ends_with(&extension))
}

/// The steps that build `package`'s tests with LLVM's compiler at `llvm`,
/// under the sanitizers and with coverage, linked with the static library in
/// `metadata`'s target directory; run them; and merge their profile for
/// llvm-cov.
#[must_use]
pub(crate) fn tests(package: Package, llvm: &str, metadata: &Metadata) -> Vec<Step> {
    let library = format!("{}/debug/liberanos_capi.a", metadata.target_directory);
    let mut arguments = sanitised(package);

    arguments.extend([
        "-fprofile-instr-generate",
        "-fcoverage-mapping",
        "-pthread",
        "-Iinclude",
        "-isystem",
        "generated",
    ]);
    arguments.extend(sources(package, package.tests));
    arguments.push(&library);
    arguments.extend(SYSTEM_LIBRARIES);
    arguments.extend(["-o", "build/tests"]);

    let program = format!("{WORKSPACE}/{}/build/tests", package.directory);

    vec![
        Step::new(
            &arguments,
            &format!("the {} tests' build", package.name),
            &format!("{llvm}/bin/{}", package.compiler),
        )
        .in_directory(package.directory),
        Step::new(&[], &format!("the {} tests", package.name), &program)
            .in_directory(package.directory)
            .with_environment(&leaks())
            .with_variable("LLVM_PROFILE_FILE", "build/tests.profraw"),
        Step::new(
            &[
                "merge",
                "-sparse",
                "build/tests.profraw",
                "-o",
                "build/tests.profdata",
            ],
            &format!("the {} tests' profile", package.name),
            &format!("{llvm}/bin/llvm-profdata"),
        )
        .in_directory(package.directory),
    ]
}

/// A directory of `package`'s own in `metadata`'s target directory, beside
/// the library its programs load: where [`measured_tests`] builds its tests
/// and [`port_build`] its ports.
#[must_use]
pub(crate) fn package_directory(package: Package, metadata: &Metadata) -> PathBuf {
    PathBuf::from(format!(
        "{}/{}",
        metadata.target_directory, package.language
    ))
}

/// The steps that build `package`'s tests with LLVM's compiler at `llvm`,
/// linked with eranos-capi's shared library in `metadata`'s target
/// directory, which holds its own profiling runtime, and run them. They
/// build without the sanitizers and without the layer's own coverage, whose
/// runtime, clang's, would take over from the library's, whose profile
/// cargo-llvm-cov reads.
#[must_use]
pub(crate) fn measured_tests(package: Package, llvm: &str, metadata: &Metadata) -> Vec<Step> {
    let libraries = format!("{}/debug", metadata.target_directory);
    let library = format!("{libraries}/{DLL_PREFIX}eranos_capi{DLL_SUFFIX}");
    let search = format!("-Wl,-rpath,{libraries}");
    let program = format!("{}/tests", package_directory(package, metadata).display());
    let mut arguments = package.dialect.to_vec();

    arguments.extend(["-g", "-pthread", "-Iinclude", "-isystem", "generated"]);
    arguments.extend(sources(package, package.tests));
    arguments.extend([library.as_str(), &search, "-o", &program]);

    vec![
        Step::new(
            &arguments,
            &format!(
                "the {} tests' build, on the instrumented library",
                package.name
            ),
            &format!("{llvm}/bin/{}", package.compiler),
        )
        .in_directory(package.directory),
        Step::new(&[], &format!("the {} tests", package.name), &program)
            .in_directory(package.directory),
    ]
}

/// The step that builds the port of `example` in `package`'s language, its
/// program and the report module, with LLVM's compiler at `llvm`, under the
/// sanitizers as the tests are, on the headers that the package's gates
/// generated, linked with the static library in `sequential`'s target
/// directory, whose identifiers count up.
#[must_use]
pub(crate) fn port_build(
    package: Package,
    llvm: &str,
    sequential: &Metadata,
    example: &str,
) -> Step {
    let library = format!("{}/debug/liberanos_capi.a", sequential.target_directory);
    let report = format!("examples/report.{}", package.language);
    let program = format!("examples/{example}.{}", package.language);
    let output = format!(
        "{}/{example}",
        package_directory(package, sequential).display()
    );
    let mut arguments = sanitised(package);

    arguments.extend([
        "-pthread",
        "-Iinclude",
        "-isystem",
        "generated",
        &report,
        &program,
        &library,
    ]);
    arguments.extend(SYSTEM_LIBRARIES);
    arguments.extend(["-o", &output]);

    Step::new(
        &arguments,
        &format!("the build of the {} port of {example}", package.name),
        &format!("{llvm}/bin/{}", package.compiler),
    )
    .in_directory(package.directory)
}

/// The variable that has a program built with `AddressSanitizer` run
/// `LeakSanitizer` too, which it does by default on Linux alone, so that a
/// test or a port that leaks fails on macOS too, and the one that names what
/// it leaves out, `leaks.supp`, without a line on standard error for each run
/// that meets it.
fn leaks() -> [Variable; 2] {
    [
        Variable::new("ASAN_OPTIONS", "detect_leaks=1"),
        Variable::new(
            "LSAN_OPTIONS",
            &format!("print_suppressions=0:suppressions={WORKSPACE}/crates/xtask/leaks.supp"),
        ),
    ]
}

/// The step that runs the port of `example` in `package`'s language, with
/// `LeakSanitizer`.
#[must_use]
pub(crate) fn port(package: Package, example: &str, sequential: &Metadata) -> Step {
    crate::ports::port(
        package.name,
        example,
        &package_directory(package, sequential).to_string_lossy(),
    )
    .with_environment(&leaks())
}

/// The step that prints, as llvm-cov's line records, what `package`'s tests
/// cover of its hand-written headers, the files under `include`. The records
/// give each line the runs of every copy of it. llvm-cov's summary does not:
/// each source file that includes the layer has its own copies of the
/// functions, and the summary takes the lines of one copy, counts the blank
/// lines of a copy its file never calls, and finds two functions where a
/// constructor that delegates runs in one file and not in another.
#[must_use]
pub(crate) fn coverage(package: Package, llvm: &str) -> Step {
    Step::new(
        &[
            "export",
            "-format=lcov",
            "build/tests",
            "-instr-profile=build/tests.profdata",
            "include",
        ],
        &format!("the {} tests' coverage", package.name),
        &format!("{llvm}/bin/llvm-cov"),
    )
    .in_directory(package.directory)
}

/// A line of one of the layer's headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Place<'report> {
    file: &'report str,
    line: u32,
}

impl fmt::Display for Place<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.file, self.line)
    }
}

/// A function of the layer: its name, without the source file that
/// llvm-cov writes before a copy's, and whether the tests ran any copy.
#[derive(Debug, Clone, Copy)]
struct Function<'report> {
    name: &'report str,
    ran: bool,
}

/// What the tests ran of the layer: each function by the line it starts on,
/// which its copies share, so that two functions that start on one line count
/// as one, and whether each line of code ran in any copy. The instantiations
/// of a C++ template are copies of it too.
#[derive(Debug, Default)]
struct Records<'report> {
    functions: BTreeMap<Place<'report>, Function<'report>>,
    lines: BTreeMap<Place<'report>, bool>,
}

impl<'report> Records<'report> {
    /// Reads `report`, llvm-cov's line records in lcov's format: for each
    /// file `SF:<path>`; `FN:<line>,<name>`, then `FNDA:<runs>,<name>`, for
    /// each copy of a function; `DA:<line>,<runs>` for each line of code;
    /// totals and branches, which the check leaves out; and `end_of_record`.
    ///
    /// # Errors
    ///
    /// [`Failure::CoverageRecords`] with the first record of another form,
    /// and when the records stop within a file or hold no line or no
    /// function, since a report of nothing would pass for a whole one.
    fn parse(report: &'report str) -> Result<Self, Failure> {
        let mut records = Self::default();
        let mut current = None;
        let mut starts = HashMap::new();

        for record in report.lines() {
            let unreadable = || Failure::CoverageRecords(format!("`{record}`"));

            if "end_of_record" == record {
                current.take().ok_or_else(unreadable)?;
                starts.clear();
                continue;
            }

            let (kind, value) = record.split_once(':').ok_or_else(unreadable)?;

            if "SF" == kind {
                if current.replace(value).is_some() {
                    return Err(unreadable());
                }

                continue;
            }

            let file = current.ok_or_else(unreadable)?;
            let fields = || value.split_once(',').ok_or_else(unreadable);

            match kind {
                "FN" => {
                    let (line, name) = fields()?;
                    let line = line.parse().map_err(|_| unreadable())?;
                    let place = Place { file, line };
                    let function = Function {
                        name: name.rsplit(':').next().unwrap_or(name),
                        ran: false,
                    };

                    starts.insert(name, place);
                    records.functions.entry(place).or_insert(function);
                }
                "FNDA" => {
                    let (runs, name) = fields()?;
                    let runs: u64 = runs.parse().map_err(|_| unreadable())?;
                    let function = starts
                        .get(name)
                        .and_then(|place| records.functions.get_mut(place))
                        .ok_or_else(unreadable)?;

                    function.ran |= 0 < runs;
                }
                "DA" => {
                    let (line, runs) = fields()?;
                    let line = line.parse().map_err(|_| unreadable())?;
                    let runs: u64 = runs.parse().map_err(|_| unreadable())?;

                    *records.lines.entry(Place { file, line }).or_default() |= 0 < runs;
                }
                "FNF" | "FNH" | "BRDA" | "BRF" | "BRH" | "LF" | "LH" => {}
                _ => return Err(unreadable()),
            }
        }

        if let Some(file) = current {
            return Err(Failure::CoverageRecords(format!("{file} has no end")));
        }

        if records.functions.is_empty() || records.lines.is_empty() {
            return Err(Failure::CoverageRecords(
                "they hold no function or no line".to_owned(),
            ));
        }

        Ok(records)
    }
}

/// Succeeds when `report`, what [`coverage`] printed, shows every line and
/// every function of `package`'s layer run by its tests, in any of the
/// copies that the tests' files hold.
///
/// # Errors
///
/// [`Failure::Coverage`] with what ran of each and every function and line
/// that no test ran, and [`Failure::CoverageRecords`] when `report` is not
/// llvm-cov's line records.
fn check_coverage(package: Package, report: &str) -> Result<(), Failure> {
    let Records { functions, lines } = Records::parse(report)?;
    let unrun_functions: Vec<String> = functions
        .iter()
        .filter(|(_, function)| !function.ran)
        .map(|(place, function)| format!("\n  the function {} at {place}", function.name))
        .collect();
    let unrun_lines: Vec<String> = lines
        .iter()
        .filter(|&(_, &ran)| !ran)
        .map(|(place, _)| format!("\n  the line {place}"))
        .collect();
    let whole = unrun_functions.is_empty() && unrun_lines.is_empty();

    whole.ok_or_else(|| Failure::Coverage {
        functions: format!(
            "{} of {}",
            functions.len() - unrun_functions.len(),
            functions.len()
        ),
        lines: format!("{} of {}", lines.len() - unrun_lines.len(), lines.len()),
        package: package.name,
        unrun: [unrun_functions, unrun_lines].concat().concat(),
    })
}

/// The files of `package` that clang-format checks and applies to: the
/// layer's headers, the tests, and the ports.
fn formatted(package: Package) -> Vec<&'static str> {
    let mut sources = package.headers.to_vec();
    sources.extend(package.tests);
    sources.extend(package.examples);

    sources
}

/// The C and C++ packages' formatter, applied: clang-format, of the LLVM at
/// `llvm`, over the files each package's check reads.
#[must_use]
pub(crate) fn formats(llvm: &str) -> Vec<Action> {
    [C_PACKAGE, CPP_PACKAGE]
        .map(|package| {
            let mut arguments = vec!["-i"];
            arguments.extend(formatted(package));

            Action::run(
                Phase::Format,
                Step::new(
                    &arguments,
                    &format!("the {} format, applied", package.name),
                    &format!("{llvm}/bin/clang-format"),
                )
                .in_directory(package.directory),
            )
        })
        .into()
}

/// The steps that check `package`'s format with clang-format, lint its tests,
/// its ports, and every header they include with clang-tidy, and build its
/// documentation with Doxygen, each with warnings as errors. The linter reads
/// the code with `-pthread`, as the builds do: under `-std=c23`, glibc
/// declares POSIX functions such as `sigsetjmp` only with a feature macro,
/// which that flag turns on. `xargs` lints as many programs at once as the
/// machine has processors, since clang-tidy parses the layer's header again
/// for each and runs on one, and fails when one of them does.
#[must_use]
pub(crate) fn checks(package: Package, llvm: &str) -> Vec<Action> {
    let mut format = vec!["--dry-run", "--Werror"];
    format.extend(formatted(package));

    let tidy = format!("{llvm}/bin/clang-tidy");
    let lint = format!(
        "printf '%s\\n' \"$@\" | xargs -P \"$(getconf _NPROCESSORS_ONLN)\" -I {{}} \"$0\" --quiet {{}} -- \
         {} -pthread -Iinclude -isystem generated",
        package.dialect.join(" ")
    );
    let mut programs = vec!["-c", &lint, &tidy];

    programs.extend(sources(package, package.tests));
    programs.extend(sources(package, package.examples));

    vec![
        Action::run(
            Phase::Lint,
            Step::new(
                &format,
                &format!("the {} format", package.name),
                &format!("{llvm}/bin/clang-format"),
            )
            .in_directory(package.directory),
        ),
        Action::run(
            Phase::Lint,
            Step::new(&programs, &format!("the {} lint", package.name), "sh")
                .in_directory(package.directory),
        ),
        Action::run(
            Phase::Documentation,
            Step::new(
                &["Doxyfile"],
                &format!("the {} documentation", package.name),
                "doxygen",
            )
            .in_directory(package.directory),
        ),
    ]
}

/// The step that names the shared library at `library` by the run path, so
/// an app that links it finds it through its own: macOS records the name a
/// library gives itself, which cargo makes the path it built it at.
#[cfg(target_os = "macos")]
fn install_name(library: &str) -> Vec<Step> {
    vec![Step::new(
        &[
            "-id",
            &format!("@rpath/{DLL_PREFIX}eranos_capi{DLL_SUFFIX}"),
            library,
        ],
        "the shared library's name",
        "install_name_tool",
    )]
}

/// No step: elsewhere, what links a library records the file name alone,
/// which the run path finds.
#[cfg(not(target_os = "macos"))]
const fn install_name(_library: &str) -> Vec<Step> {
    Vec::new()
}

/// The actions that build the C and C++ bundle an app consumes into its
/// directory of the packages, cleared first: eranos-capi's static and shared
/// libraries in release, in `lib`, and each package's hand-written headers
/// and the headers Diplomat generates beneath them, in `c` and `cpp`, laid
/// out as the package lays them, so an app builds with the flags the tests
/// build with.
#[must_use]
pub(crate) fn release(metadata: &Metadata) -> Vec<Action> {
    let packaged = crate::gates::packaged(metadata, Language::Capi);
    let bundle = packaged.to_string_lossy().into_owned();
    let libraries = format!("{bundle}/lib");
    let release = format!("{}/release", metadata.target_directory);
    let mut actions = vec![
        Action::clear(Phase::Package, packaged),
        Action::run(
            Phase::Package,
            Step::cargo(
                &["build", "--release", "--package", "eranos-capi"],
                "the libraries of eranos-capi, in release",
            ),
        ),
        Action::run(
            Phase::Package,
            Step::new(&["-p", &libraries], "the libraries' directory", "mkdir"),
        ),
        Action::run(
            Phase::Package,
            Step::new(
                &[
                    &format!("{release}/liberanos_capi.a"),
                    &format!("{release}/{DLL_PREFIX}eranos_capi{DLL_SUFFIX}"),
                    &libraries,
                ],
                "the libraries of eranos-capi",
                "cp",
            ),
        ),
    ];

    actions.extend(Action::runs(
        Phase::Package,
        install_name(&format!("{libraries}/{DLL_PREFIX}eranos_capi{DLL_SUFFIX}")),
    ));

    for package in [C_PACKAGE, CPP_PACKAGE] {
        let destination = format!("{bundle}/{}", package.language);
        actions.push(Action::clear(
            Phase::Package,
            directory(package, "generated"),
        ));
        actions.push(Action::run(Phase::Package, headers(package)));
        actions.extend(Action::runs(
            Phase::Package,
            vec![
                Step::new(
                    &["-p", &destination],
                    &format!("the {} headers' directory", package.name),
                    "mkdir",
                ),
                Step::new(
                    &[
                        "-R",
                        &format!("{}/include", package.directory),
                        &format!("{}/generated", package.directory),
                        &destination,
                    ],
                    &format!("the {} headers", package.name),
                    "cp",
                ),
            ],
        ));
    }

    actions
}

#[cfg(test)]
mod tests;
