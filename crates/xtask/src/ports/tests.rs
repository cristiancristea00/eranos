//! The ports of the examples: built on a glue whose identifiers count up,
//! each run where its language builds, and each report compared byte for
//! byte with its Rust example's, the first line that differs named.

use std::fs;
use std::path::Path;

use super::*;
use crate::process::WORKSPACE;
use crate::tests::{FileOperation, METADATA, Recorder};

/// The language of the first port that runs on a machine, and the last
/// step a report of it that differs lets run.
struct FirstPort {
    /// Whether the machine builds for Apple platforms.
    apple: bool,
    /// The language, as the failure names it.
    language: &'static str,
    /// The step that runs the port.
    last: Step,
}

/// A report that differs from the Rust example's, and the failure's account
/// of the first line that differs.
struct Difference {
    /// What the Rust example prints there, as the failure writes it.
    expected: &'static str,
    /// What the port prints there, as the failure writes it.
    found: &'static str,
    /// The line's number.
    line: usize,
    /// The port's report.
    report: &'static str,
}

/// The variables set, and the one the failure names as missing.
struct Unset {
    /// The variable the failure names.
    missing: &'static str,
    /// The variables set.
    variables: &'static [&'static str],
}

/// The directory of a C or C++ package's ports, and their files' extension.
struct NativePorts {
    /// The directory, from the workspace root.
    directory: &'static str,
    /// The extension, the language's.
    language: &'static str,
}

/// The metadata of the target directory of the glue whose identifiers count
/// up, in [`METADATA`]'s.
fn sequential() -> Metadata {
    Metadata::parse(METADATA).unwrap().inner(DIRECTORY)
}

/// A reference for `example` whose report is `report`.
fn reference(example: &str, report: &str) -> Reference {
    Reference {
        example: example.to_owned(),
        report: report.to_owned(),
    }
}

/// A port that ran on the gates' glue would print identifiers the Rust
/// example does not, and one that ran before its library was built would
/// print nothing; the glue whose identifiers count up is built first, with
/// eranos-kmp's, eranos-web's, and eranos-capi's, its sources generated from it,
/// the Swift ports run on a copy of the package over it only where the
/// machine builds for Apple platforms, and the Kotlin ones on every machine,
/// on the JDK's `java`, JNA loading that library, then again over the Kotlin
/// Multiplatform package's bindings, JNA loading eranos-kmp's, then the
/// Java ones, on the JDK's `java`, which loads that library itself, the
/// TypeScript ones, on Node, in a copy of the package over the WebAssembly
/// build of the glue, whose generator's settings the ports write, the C and
/// the C++ ones, each language's built into a directory of its own, then
/// run, and last the Python ones, in a copy of the package over that
/// library. The JVM ports refuse native access the command line does not
/// grant, as the Java tests do.
#[test]
fn the_ports_run_on_a_glue_whose_identifiers_count_up() {
    let metadata = Metadata::parse(METADATA).unwrap();
    let references = [
        reference("quickstart", "report"),
        reference("persistence", "report"),
    ];
    let jvm_port = |jvm, example| jvm::port(jvm, example, "/JAVA_HOME", &sequential());
    for apple in [true, false] {
        let mut recorder = Recorder::new();
        recorder.apple = apple;
        recorder.metadata = "report".to_owned();
        run(&mut recorder, &metadata, &references, &LANGUAGES).unwrap();
        let mut expected = vec![
            library(&sequential()),
            kmp::sequential_library(&sequential()),
            web::sequential_library(&sequential()),
            capi::sequential_library(&sequential()),
        ];
        expected.extend(gates::generators(&sequential()));
        if apple {
            expected.extend(swift::copy(&sequential()));
            expected.extend(swift::examples(&sequential()));
            expected.push(swift::examples_directory(&sequential()));
            expected.push(port("Swift", "quickstart", "/programs"));
            expected.push(port("Swift", "persistence", "/programs"));
        }
        expected.push(kotlin::ports(&metadata));
        expected.push(jvm_port(&kotlin::JVM, "quickstart"));
        expected.push(jvm_port(&kotlin::JVM, "persistence"));
        expected.push(kmp::ports("/JAVA_HOME"));
        expected.push(jvm_port(&kmp::JVM, "quickstart"));
        expected.push(jvm_port(&kmp::JVM, "persistence"));
        expected.push(java::ports(&metadata));
        expected.push(jvm_port(&java::JVM, "quickstart"));
        expected.push(jvm_port(&java::JVM, "persistence"));
        expected.extend(web::copy(&sequential()));
        expected.push(web::copied_generator(&sequential()));
        expected.push(web::port("quickstart", &sequential()));
        expected.push(web::port("persistence", &sequential()));
        for package in [capi::C_PACKAGE, capi::CPP_PACKAGE] {
            for example in ["quickstart", "persistence"] {
                expected.push(capi::port_build(
                    package,
                    "/LLVM_HOME",
                    &sequential(),
                    example,
                ));
            }
            expected.push(capi::port(package, "quickstart", &sequential()));
            expected.push(capi::port(package, "persistence", &sequential()));
        }
        expected.extend(python::copy(&sequential()));
        expected.push(python::port("quickstart", &sequential()));
        expected.push(python::port("persistence", &sequential()));
        assert_eq!(recorder.steps, expected, "{apple}");
        assert_eq!(
            recorder.cleared,
            cleared(&sequential(), &runnable(&LANGUAGES, apple)),
            "{apple}"
        );
        assert_eq!(recorder.written, [web::copied_configuration(&sequential())]);
        assert_eq!(
            recorder.created,
            [capi::C_PACKAGE, capi::CPP_PACKAGE]
                .map(|package| capi::package_directory(package, &sequential()))
        );
    }
    assert_eq!(
        web::port("members_and_accounts", &sequential()).command_line(),
        "cd /eranos/target/sequential/typescript && node --import tsx examples/members_and_accounts.ts"
    );
    assert_eq!(
        web::copied_generator(&sequential()).command_line(),
        "cd /eranos/target/sequential/typescript && CARGO_TARGET_DIR='/eranos/target/sequential' \
         uniffi-bindgen-react-native build wasm2 --config ubrn.config.yaml --no-wasm-build"
    );
    assert_eq!(
        library(&sequential()).command_line(),
        "CARGO_TARGET_DIR='/eranos/target/sequential' cargo build --package eranos-uniffi --features sequential-ids"
    );
    assert_eq!(
        jvm::port(&java::JVM, "restaurant_bill", "/JAVA_HOME", &sequential()).command_line(),
        "/JAVA_HOME/bin/java --enable-native-access=ALL-UNNAMED --illegal-native-access=deny \
         -Dstdout.encoding=UTF-8 -Djava.library.path=/eranos/target/sequential/debug \
         -cp bindings/java/build/ports/* eranos.examples.restaurantbill.Main"
    );
    assert_eq!(
        jvm::port(&kmp::JVM, "grand_tour", "/JAVA_HOME", &sequential()).command_line(),
        "/JAVA_HOME/bin/java --enable-native-access=ALL-UNNAMED --illegal-native-access=deny \
         -Dstdout.encoding=UTF-8 -Djna.library.path=/eranos/target/sequential/debug \
         -cp bindings/kmp/examples/build/ports/* eranos.examples.grandtour.MainKt"
    );
    assert_eq!(
        jvm::port(&kotlin::JVM, "split_methods", "/JAVA_HOME", &sequential()).command_line(),
        "/JAVA_HOME/bin/java --enable-native-access=ALL-UNNAMED --illegal-native-access=deny \
         -Dstdout.encoding=UTF-8 -Djna.library.path=/eranos/target/sequential/debug \
         -cp bindings/kotlin/examples/build/ports/* eranos.examples.splitmethods.MainKt"
    );
}

/// A port whose report is not its example's stops the ports at it, naming
/// its language, so no later port hides it: the Swift one where the machine
/// builds for Apple platforms, the Kotlin one elsewhere.
#[test]
fn a_report_that_differs_stops_the_ports_at_its_port() {
    let metadata = Metadata::parse(METADATA).unwrap();
    for FirstPort {
        apple,
        language,
        last,
    } in [
        FirstPort {
            apple: true,
            language: "Swift",
            last: port("Swift", "quickstart", "/programs"),
        },
        FirstPort {
            apple: false,
            language: "Kotlin",
            last: jvm::port(&kotlin::JVM, "quickstart", "/JAVA_HOME", &sequential()),
        },
    ] {
        let mut recorder = Recorder::new();
        recorder.apple = apple;
        let failure = run(
            &mut recorder,
            &metadata,
            &[reference("quickstart", "other")],
            &LANGUAGES,
        );
        assert!(
            matches!(&failure, Err(Failure::Port { language: found, .. }) if language == *found),
            "{failure:?}"
        );
        assert_eq!(recorder.steps.last(), Some(&last));
    }
}

/// A report that differs anywhere, its end included, would pass for the
/// Rust example's otherwise; the failure names the first line that
/// differs and both versions of it.
#[test]
fn a_report_passes_only_byte_for_byte() {
    let example = reference("quickstart", "Weekend\n══\ntotal\n");
    assert!(compare("Swift", &example, "Weekend\n══\ntotal\n").is_ok());
    for Difference {
        expected,
        found,
        line,
        report,
    } in [
        Difference {
            expected: "\"total\"",
            found: "\"Total\"",
            line: 3,
            report: "Weekend\n══\nTotal\n",
        },
        Difference {
            expected: "\"\"",
            found: "the end of the report",
            line: 4,
            report: "Weekend\n══\ntotal",
        },
        Difference {
            expected: "the end of the report",
            found: "\"\"",
            line: 5,
            report: "Weekend\n══\ntotal\n\n",
        },
    ] {
        let failure = compare("Swift", &example, report).unwrap_err();
        assert_eq!(
            failure.to_string(),
            format!(
                "the Swift port of quickstart prints {found} at line {line}, where the Rust example prints {expected}"
            ),
            "{report:?}"
        );
    }
}

/// A failure stops the ports there, so no port runs on a library that was
/// not built or on sources that were not generated, and no report is
/// compared with another example's: the library, a generator, the copy or
/// the build of the Swift examples, the programs' directory that could not
/// be printed, the build of the Kotlin or the Kotlin Multiplatform ports or
/// of a C one, a port that fails, a directory that could not be cleared or
/// created, or a variable the JVM's or the C ports need that is not set,
/// which stops them before any step.
#[test]
fn a_failure_stops_the_ports_where_it_happens() {
    let metadata = Metadata::parse(METADATA).unwrap();
    // What the recorder answers every port with, so each report matches.
    let references = [reference("quickstart", METADATA)];
    for failing in [
        library(&sequential()),
        gates::generators(&sequential())[0].clone(),
        swift::copy(&sequential())[0].clone(),
        swift::examples(&sequential())[2].clone(),
        swift::examples_directory(&sequential()),
        port("Swift", "quickstart", "/programs"),
        kotlin::ports(&metadata),
        jvm::port(&kotlin::JVM, "quickstart", "/JAVA_HOME", &sequential()),
        kmp::ports("/JAVA_HOME"),
        jvm::port(&kmp::JVM, "quickstart", "/JAVA_HOME", &sequential()),
        java::ports(&metadata),
        jvm::port(&java::JVM, "quickstart", "/JAVA_HOME", &sequential()),
        web::sequential_library(&sequential()),
        web::copy(&sequential())[1].clone(),
        web::copied_generator(&sequential()),
        web::port("quickstart", &sequential()),
        capi::sequential_library(&sequential()),
        capi::port_build(capi::C_PACKAGE, "/LLVM_HOME", &sequential(), "quickstart"),
        capi::port(capi::C_PACKAGE, "quickstart", &sequential()),
        capi::port_build(capi::CPP_PACKAGE, "/LLVM_HOME", &sequential(), "quickstart"),
        capi::port(capi::CPP_PACKAGE, "quickstart", &sequential()),
    ] {
        let mut recorder = Recorder::new();
        recorder.failing = Some(failing.clone());
        assert!(matches!(
            run(&mut recorder, &metadata, &references, &LANGUAGES),
            Err(Failure::Usage)
        ));
        assert_eq!(recorder.steps.last(), Some(&failing));
    }
    let mut blocked = Recorder::new();
    blocked.failing_files = Some(FileOperation::Clear);
    assert!(matches!(
        run(&mut blocked, &metadata, &[], &LANGUAGES),
        Err(Failure::Usage)
    ));
    assert_eq!(
        blocked.steps,
        [
            library(&sequential()),
            kmp::sequential_library(&sequential()),
            web::sequential_library(&sequential()),
            capi::sequential_library(&sequential()),
        ]
    );
    let mut uncreated = Recorder::new();
    uncreated.failing_files = Some(FileOperation::Create);
    assert!(matches!(
        run(&mut uncreated, &metadata, &references, &LANGUAGES),
        Err(Failure::Usage)
    ));
    assert_eq!(
        uncreated.steps.last(),
        Some(&web::port("quickstart", &sequential()))
    );
    let mut unwritten = Recorder::new();
    unwritten.failing_files = Some(FileOperation::Write);
    assert!(matches!(
        run(&mut unwritten, &metadata, &references, &LANGUAGES),
        Err(Failure::Usage)
    ));
    assert_eq!(unwritten.steps.last(), web::copy(&sequential()).last());
    for Unset { missing, variables } in [
        Unset {
            missing: "JAVA_HOME",
            variables: &[],
        },
        Unset {
            missing: "ANDROID_HOME",
            variables: &["JAVA_HOME"],
        },
        Unset {
            missing: "LLVM_HOME",
            variables: &["JAVA_HOME", "ANDROID_HOME"],
        },
    ] {
        let mut unnamed = Recorder::new();
        unnamed.variables = variables.to_vec();
        let failure = run(&mut unnamed, &metadata, &references, &LANGUAGES);
        assert!(
            matches!(failure, Err(Failure::Variable(name)) if missing == name),
            "{failure:?}"
        );
        assert_eq!(unnamed.steps, Vec::<Step>::new());
    }
}

/// The ports of one language that read another's variables would stop a
/// run that needs neither, and ones that skipped their own would fail after
/// the libraries' builds: each language's ports read only their own, before
/// any step, and build only the libraries they run on.
#[test]
fn the_ports_of_one_language_read_its_variables_and_build_its_libraries() {
    let metadata = Metadata::parse(METADATA).unwrap();
    let references = [reference("quickstart", METADATA)];
    let mut unset = Recorder::new();
    unset.variables.clear();
    let failure = run(&mut unset, &metadata, &references, &[Language::Java]);
    assert!(
        matches!(failure, Err(Failure::Variable("JAVA_HOME"))),
        "{failure:?}"
    );
    assert_eq!(unset.steps, Vec::<Step>::new());
    let mut python = Recorder::new();
    python.variables.clear();
    run(&mut python, &metadata, &references, &[Language::Python]).unwrap();
    assert_eq!(python.steps[0], library(&sequential()));
    for other in [
        kmp::sequential_library(&sequential()),
        web::sequential_library(&sequential()),
        capi::sequential_library(&sequential()),
    ] {
        assert!(!python.steps.contains(&other), "{other:?}");
    }
    let mut web = Recorder::new();
    run(&mut web, &metadata, &references, &[Language::Web]).unwrap();
    assert_eq!(web.steps[0], web::sequential_library(&sequential()));
    assert!(!web.steps.contains(&library(&sequential())));
    // The Kotlin Multiplatform ports load eranos-kmp's library, which the
    // ports alone build, since the package's checks build one of their own.
    let mut kmp = Recorder::new();
    run(&mut kmp, &metadata, &references, &[Language::Kmp]).unwrap();
    assert_eq!(kmp.steps[0], kmp::sequential_library(&sequential()));
    assert!(!kmp.steps.contains(&library(&sequential())));
    let mut without_jdk = Recorder::new();
    without_jdk.variables.retain(|&name| kotlin::JDK != name);
    let refused = run(&mut without_jdk, &metadata, &references, &[Language::Kmp]);
    assert!(
        matches!(refused, Err(Failure::Variable("JAVA_HOME"))),
        "{refused:?}"
    );
    assert_eq!(web.cleared, web::copied_directories(&sequential()));
}

/// An example without a port would print its report unchecked in that
/// language, and a port without an example would check nothing; the Swift
/// examples' package has a program for every Rust example of eranos and for
/// no other, and so do the Kotlin and the Java examples, a package each,
/// named without underscores, whose `Main.kt` or `Main.java` holds its
/// `main`, the TypeScript, the C, and the C++ examples, a module or a source
/// each beside the report's, and the Python examples, a module each beside
/// the report's, or a package with a `__main__.py`, as the tour is.
#[test]
fn every_example_has_a_port_in_every_language() {
    let names = |directory: &str, keep: fn(&Path) -> Option<String>| {
        let mut names: Vec<String> = fs::read_dir(Path::new(WORKSPACE).join(directory))
            .unwrap()
            .filter_map(|entry| keep(&entry.unwrap().path()))
            .collect();
        names.sort();
        names
    };
    let examples = names("crates/eranos/examples", |path| {
        path.file_stem()
            .filter(|_| path.extension().is_some_and(|extension| "rs" == extension))
            .map(|stem| stem.to_string_lossy().into_owned())
    });
    let swift = names("bindings/swift/examples/Sources", |path| {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| "Report" != name)
    });
    let kotlin = names(
        "bindings/kotlin/examples/src/main/kotlin/eranos/examples",
        |path| {
            path.join("Main.kt")
                .is_file()
                .then(|| {
                    path.file_name()
                        .map(|name| name.to_string_lossy().into_owned())
                })
                .flatten()
        },
    );
    let java = names("bindings/java/src/examples/java/eranos/examples", |path| {
        path.join("Main.java")
            .is_file()
            .then(|| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            })
            .flatten()
    });
    let unseparated: Vec<String> = examples
        .iter()
        .map(|example| example.replace('_', ""))
        .collect();
    assert_eq!(swift, examples);
    assert_eq!(kotlin, unseparated);
    assert_eq!(java, unseparated);
    let typescript = names("bindings/typescript/examples", |path| {
        path.file_stem()
            .filter(|_| path.extension().is_some_and(|extension| "ts" == extension))
            .map(|stem| stem.to_string_lossy().into_owned())
            .filter(|name| "report" != name)
    });
    assert_eq!(typescript, examples);
    for NativePorts {
        directory,
        language,
    } in [
        NativePorts {
            directory: "bindings/c/examples",
            language: "c",
        },
        NativePorts {
            directory: "bindings/cpp/examples",
            language: "cpp",
        },
    ] {
        let sources = fs::read_dir(Path::new(WORKSPACE).join(directory))
            .unwrap()
            .filter_map(|entry| {
                let path = entry.unwrap().path();
                path.file_stem()
                    .filter(|_| {
                        path.extension()
                            .is_some_and(|extension| language == extension)
                    })
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .filter(|name| "report" != name)
            });
        let mut native: Vec<String> = sources.collect();
        native.sort();
        assert_eq!(native, examples, "{language}");
    }
    let python = names("bindings/python/examples", |path| {
        let module = path
            .extension()
            .is_some_and(|extension| "py" == extension)
            .then(|| path.file_stem())
            .flatten();
        let package = path
            .join("__main__.py")
            .is_file()
            .then(|| path.file_name())
            .flatten();
        module
            .or(package)
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| !["__init__", "report"].contains(&name.as_str()))
    });
    assert_eq!(python, examples);
    assert_eq!(8, examples.len());
}
