//! The C and C++ packages' gates: the static library, then for each package
//! the headers Diplomat generates, the tests under the sanitizers with their
//! coverage, the format, the lint, and the documentation, in that order,
//! stopping at the first that fails, and none of them without an LLVM.

use std::assert_matches;
use std::fs;

use super::*;
use crate::plan;
use crate::tests::{FileOperation, METADATA, Recorder};

/// A package, and the arguments of its builds' dialect that its lint passes
/// the compiler.
struct Dialect {
    dialect: &'static str,
    package: Package,
}

/// Runs the packages' gates with `runner`, as the gates run them.
fn run(runner: &mut Recorder, metadata: &Metadata) -> Result<(), Failure> {
    let actions = actions(runner, metadata)?;

    plan::execute(runner, actions, &|_| true)
}

/// The steps the gates run for `package`, from the library on, with the LLVM
/// the recorder names.
fn package_steps(package: Package, metadata: &Metadata) -> Vec<Step> {
    let mut steps = vec![headers(package)];
    steps.extend(tests(package, "/LLVM_HOME", metadata));
    steps.push(coverage(package, "/LLVM_HOME"));
    steps.extend(plan::steps(&checks(package, "/LLVM_HOME")));

    steps
}

/// A package whose steps ran out of order, or on another LLVM, would lint
/// headers Diplomat had not yet written, or measure a program built without
/// coverage; the gates build the library once, then run the C package's
/// steps and the C++ package's, each in a cleared `generated` and a new
/// `build`.
#[test]
fn each_package_is_generated_tested_measured_and_checked_in_order() {
    let metadata = Metadata::parse(METADATA).unwrap();
    let mut recorder = Recorder::new();

    run(&mut recorder, &metadata).unwrap();

    let mut expected = vec![library()];
    expected.extend(package_steps(C_PACKAGE, &metadata));
    expected.extend(package_steps(CPP_PACKAGE, &metadata));

    assert_eq!(recorder.steps, expected);
    assert_eq!(
        recorder.cleared,
        [
            directory(C_PACKAGE, "generated"),
            directory(C_PACKAGE, "build"),
            directory(CPP_PACKAGE, "generated"),
            directory(CPP_PACKAGE, "build"),
        ]
    );
    assert_eq!(
        recorder.created,
        [
            directory(C_PACKAGE, "build"),
            directory(CPP_PACKAGE, "build")
        ]
    );
}

/// The tests' build would pass code the layer's rules refuse, or tests that
/// read freed memory, without warnings as errors and the sanitizers, and a
/// finding the sanitizers let the program recover from would end in a
/// success; the commands pin every flag.
#[test]
fn the_tests_build_with_warnings_as_errors_the_sanitizers_and_coverage() {
    let metadata = Metadata::parse(METADATA).unwrap();
    let lines: Vec<String> = tests(CPP_PACKAGE, "/LLVM_HOME", &metadata)
        .iter()
        .map(Step::command_line)
        .collect();
    let flags = "-Wall -Wextra -Wpedantic -Werror -g -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer \
                 -fprofile-instr-generate -fcoverage-mapping -pthread -Iinclude -isystem generated";

    assert_eq!(
        lines[0],
        format!(
            "cd bindings/cpp && /LLVM_HOME/bin/clang++ -std=c++23 -fno-exceptions {flags} tests/tests.cpp /eranos/target/debug/liberanos_capi.a {} \
             -o build/tests",
            SYSTEM_LIBRARIES.join(" ")
        )
    );
    assert_eq!(
        lines[1],
        format!(
            "cd bindings/cpp && ASAN_OPTIONS='detect_leaks=1' LSAN_OPTIONS='print_suppressions=0:suppressions={WORKSPACE}/crates/xtask/leaks.supp' LLVM_PROFILE_FILE='build/tests.profraw' {WORKSPACE}/bindings/cpp/build/tests"
        )
    );
    assert_eq!(
        lines[2],
        "cd bindings/cpp && /LLVM_HOME/bin/llvm-profdata merge -sparse build/tests.profraw -o build/tests.profdata"
    );
    assert_eq!(
        coverage(CPP_PACKAGE, "/LLVM_HOME").command_line(),
        "cd bindings/cpp && /LLVM_HOME/bin/llvm-cov export -format=lcov build/tests -instr-profile=build/tests.profdata include"
    );
    assert!(
        tests(C_PACKAGE, "/LLVM_HOME", &metadata)[0]
            .command_line()
            .contains("/LLVM_HOME/bin/clang -std=c23 ")
    );
}

/// A port built without the tests' flags would pass code the layer's rules
/// refuse, or read freed memory unnoticed, and one linked with the gates'
/// library would print identifiers its Rust example does not; each port
/// builds under the sanitizers, its program with the report module, on the
/// library whose identifiers count up, into a directory of its own, and runs
/// with `LeakSanitizer`, which macOS leaves off.
#[test]
fn the_ports_build_as_the_tests_do_on_the_library_whose_identifiers_count_up() {
    let sequential = Metadata::parse(METADATA)
        .unwrap()
        .inner(crate::ports::DIRECTORY);
    let flags = "-Wall -Wextra -Wpedantic -Werror -g -fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer \
                 -pthread -Iinclude -isystem generated";

    assert_eq!(
        port_build(C_PACKAGE, "/LLVM_HOME", &sequential, "grand_tour").command_line(),
        format!(
            "cd bindings/c && /LLVM_HOME/bin/clang -std=c23 {flags} examples/report.c examples/grand_tour.c \
             /eranos/target/sequential/debug/liberanos_capi.a {} -o /eranos/target/sequential/c/grand_tour",
            SYSTEM_LIBRARIES.join(" ")
        )
    );
    assert_eq!(
        port(C_PACKAGE, "quickstart", &sequential).command_line(),
        format!(
            "ASAN_OPTIONS='detect_leaks=1' LSAN_OPTIONS='print_suppressions=0:suppressions={WORKSPACE}/crates/xtask/leaks.supp' /eranos/target/sequential/c/quickstart"
        )
    );

    let cpp = port_build(CPP_PACKAGE, "/LLVM_HOME", &sequential, "quickstart").command_line();
    assert!(
        cpp.starts_with(&format!(
            "cd bindings/cpp && /LLVM_HOME/bin/clang++ -std=c++23 -fno-exceptions {flags} examples/report.cpp examples/quickstart.cpp "
        )),
        "{cpp}"
    );
    assert!(
        cpp.ends_with(" -o /eranos/target/sequential/cpp/quickstart"),
        "{cpp}"
    );
    assert_eq!(
        sequential_library(&sequential).command_line(),
        "CARGO_TARGET_DIR='/eranos/target/sequential' cargo build --package eranos-capi --features sequential-ids"
    );
}

/// A lint that read the C++ package with exceptions on would hold its code
/// to what only a build with them needs, such as that no exception escapes a
/// `noexcept` function, one on another standard would read another language,
/// and one without `-pthread` would miss the POSIX declarations that glibc
/// then leaves out; the linter reads each package in its builds' dialect, with
/// that flag.
#[test]
fn the_lint_reads_each_package_in_its_builds_dialect() {
    for Dialect { dialect, package } in [
        Dialect {
            dialect: " -- -std=c23 -pthread -Iinclude ",
            package: C_PACKAGE,
        },
        Dialect {
            dialect: " -- -std=c++23 -fno-exceptions -pthread -Iinclude ",
            package: CPP_PACKAGE,
        },
    ] {
        let lint = plan::steps(&checks(package, "/LLVM_HOME"))[1].command_line();
        assert!(lint.contains(dialect), "{lint}");
    }
}

/// A port the formatter skipped could drift from the package's style, one
/// the linter skipped could hide what the tests' rules refuse, and one the
/// list named but the directory lost would fail for a file no one wrote;
/// the list is the files of each package's `examples` but the linter's
/// settings, which the formatter reads whole and the linter by its sources.
#[test]
fn the_format_and_the_lint_check_every_port() {
    for package in [C_PACKAGE, CPP_PACKAGE] {
        let mut found: Vec<String> = fs::read_dir(
            Path::new(WORKSPACE)
                .join(package.directory)
                .join("examples"),
        )
        .map_or_default(|entries| {
            entries
                .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
                .filter(|name| !name.starts_with('.'))
                .map(|name| format!("examples/{name}"))
                .collect()
        });
        found.sort();

        assert_eq!(found, package.examples, "{}", package.name);

        let words = |step: &Step| -> Vec<String> {
            step.command_line().split(' ').map(str::to_owned).collect()
        };
        let steps = plan::steps(&checks(package, "/LLVM_HOME"));
        let format = words(&steps[0]);
        let lint = words(&steps[1]);

        for example in package.examples {
            assert!(format.iter().any(|word| word == example), "{example}");
            assert_eq!(
                lint.iter().any(|word| word == example),
                example.ends_with(&format!(".{}", package.language)),
                "{example}"
            );
        }
    }
}

/// A header the formatter skipped could drift from the package's style, and
/// one the list named but the directory lost would fail the formatter for a
/// file no one wrote; the lists are the files of each package's `include`.
#[test]
fn the_formatted_headers_are_every_hand_written_header() {
    for package in [C_PACKAGE, CPP_PACKAGE] {
        let root = Path::new(WORKSPACE).join(package.directory);
        let mut found = Vec::new();
        let mut pending = vec![root.join("include")];

        while let Some(directory) = pending.pop() {
            for entry in fs::read_dir(&directory).unwrap() {
                let path = entry.unwrap().path();

                if path.is_dir() {
                    pending.push(path);
                } else {
                    found.push(
                        path.strip_prefix(&root)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                    );
                }
            }
        }

        found.sort();

        let mut listed: Vec<String> = package
            .headers
            .iter()
            .map(|&header| header.to_owned())
            .collect();
        listed.sort();

        assert_eq!(found, listed, "{}", package.name);
    }
}

/// Line records of one header, as llvm-cov prints them.
fn report(records: &[&str]) -> String {
    format!("SF:/layer.h\n{}\nend_of_record\n", records.join("\n"))
}

/// Tests that ran less than the whole layer would let a function no test
/// calls pass for a tested one; a line that no copy ran stops the gates,
/// which say what ran of each and name the line.
#[test]
fn a_line_that_no_copy_ran_stops_the_gates() {
    let partial = report(&[
        "FN:1,values.c:eranosFirst",
        "FN:3,values.c:eranosSecond",
        "FNDA:1,values.c:eranosFirst",
        "FNDA:2,values.c:eranosSecond",
        "DA:1,1",
        "DA:3,2",
        "DA:4,0",
    ]);

    assert_eq!(
        check_coverage(C_PACKAGE, &partial).unwrap_err().to_string(),
        "the C tests run 2 of 3 lines and 2 of 2 functions of the C layer, which they cover whole, and leave unrun:\n  the line /layer.h:4"
    );

    let mut recorder = Recorder::new();
    recorder.coverage = partial;
    let metadata = Metadata::parse(METADATA).unwrap();

    assert_matches!(
        run(&mut recorder, &metadata),
        Err(Failure::Coverage { package: "C", .. })
    );
    assert_eq!(
        recorder.steps.last(),
        Some(&coverage(C_PACKAGE, "/LLVM_HOME"))
    );
}

/// A function no copy of which ran can lie on a line that ran, as a lambda
/// does within the function that makes it; it stops the gates on its own,
/// with its name.
#[test]
fn a_function_that_no_copy_ran_stops_the_gates() {
    let partial = report(&[
        "FN:1,values.cpp:first",
        "FN:2,values.cpp:second",
        "FN:2,entries.cpp:second",
        "FNDA:1,values.cpp:first",
        "FNDA:0,values.cpp:second",
        "FNDA:0,entries.cpp:second",
        "DA:1,1",
        "DA:2,1",
    ]);

    assert_eq!(
        check_coverage(CPP_PACKAGE, &partial)
            .unwrap_err()
            .to_string(),
        "the C++ tests run 2 of 2 lines and 1 of 2 functions of the C++ layer, which they cover whole, and leave unrun:\n  the function second at /layer.h:2"
    );
}

/// Each source file of the tests holds its own copy of the layer's
/// functions, so a check that asked every copy to run, or one copy to run
/// whole, would refuse tests that cover the layer between them; a function
/// passes when one copy ran, whichever file holds it.
#[test]
fn a_function_that_one_copy_ran_passes() {
    for ran in ["values.c", "entries.c"] {
        let runs = |file| u8::from(ran == file);
        let whole = report(&[
            "FN:1,values.c:eranosFirst",
            "FN:1,entries.c:eranosFirst",
            &format!("FNDA:{},values.c:eranosFirst", runs("values.c")),
            &format!("FNDA:{},entries.c:eranosFirst", runs("entries.c")),
            "FNF:1",
            "FNH:1",
            "DA:1,1",
            "BRDA:1,0,0,1",
            "BRF:1",
            "BRH:1",
            "LF:2",
            "LH:1",
        ]);

        assert_matches!(check_coverage(C_PACKAGE, &whole), Ok(()), "{ran}");
    }
}

/// Records the gates cannot read, or a report of nothing, would otherwise
/// pass for full coverage; each fails as what it is.
#[test]
fn line_records_of_another_form_are_refused() {
    let function = "FN:1,first\nFNDA:1,first";

    for output in [
        // Nothing, no file, no function, and no line.
        String::new(),
        "\n".to_owned(),
        "SF:/layer.h\nend_of_record\n".to_owned(),
        report(&["DA:1,1"]),
        report(&[function]),
        // Another format, and a record the format does not have.
        r#"{"data": []}"#.to_owned(),
        report(&[function, "DA:1,1", "XX:1"]),
        // A file that does not end, one within another, and records and an
        // end outside any.
        format!("SF:/layer.h\n{function}\nDA:1,1\n"),
        format!("SF:/layer.h\n{function}\nDA:1,1\nSF:/other.h\nend_of_record\n"),
        "DA:1,1\n".to_owned(),
        format!("{}end_of_record\n", report(&[function, "DA:1,1"])),
        // A line, a count, or a field that is not one, and the runs of a
        // function the file does not have.
        report(&["FN:one,first", "DA:1,1"]),
        report(&["FN:1", "DA:1,1"]),
        report(&["FN:1,first", "FNDA:-1,first", "DA:1,1"]),
        report(&[function, "FNDA:1,second", "DA:1,1"]),
        report(&[function, "DA:1"]),
        report(&[function, "DA:one,1"]),
        report(&[function, "DA:1,=="]),
    ] {
        assert_matches!(
            check_coverage(CPP_PACKAGE, &output),
            Err(Failure::CoverageRecords(_)),
            "{output}"
        );
    }
}

/// Without an LLVM the gates would fail deep in the first build, or run
/// Xcode's clang, which has no linters; they fail first instead, naming the
/// variable.
#[test]
fn a_missing_llvm_stops_the_gates_before_any_step() {
    let mut recorder = Recorder::new();
    recorder.variables.retain(|&name| VARIABLE != name);
    let metadata = Metadata::parse(METADATA).unwrap();

    assert_matches!(
        run(&mut recorder, &metadata),
        Err(Failure::Variable("LLVM_HOME"))
    );
    assert_eq!(recorder.steps, Vec::<Step>::new());
}

/// The headers are generated into a cleared directory once the library is
/// built, so headers left from another build are never read: a directory
/// that cannot be cleared stops the gates after the library. That a failing
/// step stops the gates is the plan's claim.
#[test]
fn a_directory_that_cannot_be_cleared_stops_the_c_and_cpp_gates() {
    let metadata = Metadata::parse(METADATA).unwrap();
    let mut blocked = Recorder::new();

    blocked.failing_files = Some(FileOperation::Clear);

    assert_matches!(run(&mut blocked, &metadata), Err(Failure::Usage));
    assert_eq!(blocked.steps, [library()]);
}

/// A build directory that could not be made would leave the compiler
/// without a place for the tests; the gates stop there, before the headers
/// are generated.
#[test]
fn a_build_directory_that_cannot_be_created_stops_the_gates() {
    let mut recorder = Recorder::new();
    recorder.failing_files = Some(FileOperation::Create);
    let metadata = Metadata::parse(METADATA).unwrap();

    assert_matches!(run(&mut recorder, &metadata), Err(Failure::Usage));
    assert_eq!(recorder.steps, [library()]);
}
