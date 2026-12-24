//! The gates of the Kotlin Multiplatform package: the shared layer's tests on
//! the JVM against the package's bindings, the libraries of every target, and
//! the package's build scripts; and the steps that build and run the Kotlin
//! package's ports of the examples on the package's JVM target. The Kotlin
//! package's gates lint, document, and measure the layer's sources and the
//! ports', which this package compiles unchanged.

use crate::Failure;
use crate::gates::Metadata;
use crate::jvm::{self, Jvm};
use crate::kotlin::JDK;
use crate::language::Language;
use crate::plan::{Action, Phase};
use crate::process::{Profile, Runner, Step};

/// The Kotlin Multiplatform project, from the workspace root.
const PROJECT: &str = "bindings/kmp";

/// The files ktlint checks and formats: the build scripts, the package's
/// only sources of its own, without Gradle's output.
const BUILD_SCRIPTS: [&str; 2] = ["**/*.kts", "!**/build/**"];

/// The Kotlin package's ports, compiled here over the package's bindings:
/// gathered by the examples' `ports` task, each a `MainKt` whose library JNA
/// loads.
pub(crate) const JVM: Jvm = Jvm {
    class: "MainKt",
    language: "Kotlin Multiplatform",
    library_path: "jna.library.path",
    ports: "bindings/kmp/examples/build/ports",
};

/// The environment variables the gates need: the Android SDK, which holds
/// the NDK and the platform, and the JDK that [`JDK`] names, the Kotlin
/// package's.
pub(crate) const VARIABLES: [&str; 2] = ["ANDROID_HOME", JDK];

/// The Apple targets of the package, as Kotlin names them: those the
/// package's `UniFFI` plugin builds for.
const APPLE_TARGETS: [&str; 4] = ["IosArm64", "IosSimulatorArm64", "IosX64", "MacosArm64"];

/// The Gradle property that leaves the library the plugin bundles out of the
/// JVM's JAR, so that the JVM loads the one on JNA's path.
const UNBUNDLED: &str = "-Peranos.unbundled";

/// The Kotlin Multiplatform package's gates, in order; the Apple targets
/// compile only where the machine builds for Apple platforms.
///
/// # Errors
///
/// [`Failure::Variable`] for a variable of [`VARIABLES`] that is not set.
pub(crate) fn actions(runner: &impl Runner) -> Result<Vec<Action>, Failure> {
    let [sdk, jdk] = VARIABLES.map(|name| runner.required(name));
    // Gradle finds the Android SDK through the environment the gates run in.
    sdk?;

    Ok(checks(&jdk?, runner.builds_apple_platforms()))
}

/// The actions that run the layer's tests on the JVM, build the Android
/// libraries and, when `apple`, compile the layer for every Apple target,
/// each Gradle run on the JDK at `jdk` and with deprecations as errors, and
/// check the format of the build scripts. The package's `UniFFI` plugin builds
/// the library for each target, adding its Rust target first, and generates
/// the bindings.
#[must_use]
pub(crate) fn checks(jdk: &str, apple: bool) -> Vec<Action> {
    let mut compiled = Vec::new();

    if apple {
        compiled.extend(
            APPLE_TARGETS
                .iter()
                .map(|target| format!(":eranos:compileKotlin{target}")),
        );
    }

    let mut libraries = vec![
        ":generated:bundleAndroidMainAar",
        ":eranos:bundleAndroidMainAar",
    ];
    libraries.extend(compiled.iter().map(String::as_str));

    vec![
        Action::run(
            Phase::Test,
            gradle(
                jdk,
                &[":eranos:jvmTest"],
                "the Kotlin Multiplatform tests on the JVM",
            ),
        ),
        Action::run(
            Phase::Package,
            gradle(jdk, &libraries, "the Kotlin Multiplatform libraries"),
        ),
        Action::run(
            Phase::Lint,
            jvm::ktlint(
                PROJECT,
                &BUILD_SCRIPTS,
                "ktlint on the Kotlin Multiplatform build scripts",
            ),
        ),
    ]
}

/// The step that runs Gradle's `tasks` in the project, reported as `name`,
/// on the JDK at `jdk`.
fn gradle(jdk: &str, tasks: &[&str], name: &str) -> Step {
    jvm::gradle(PROJECT, tasks, name).with_variable("JAVA_HOME", jdk)
}

/// The step that compiles the Kotlin package's ports of the examples against
/// the package's bindings and gathers them, with every library they run
/// with, into one directory, Gradle running on the JDK at `jdk`.
#[must_use]
pub(crate) fn ports(jdk: &str) -> Step {
    gradle(
        jdk,
        &[UNBUNDLED, ":examples:ports"],
        "the Kotlin Multiplatform ports",
    )
}

/// The step that builds eranos-kmp's library for the host, with identifiers
/// that count up, into `sequential`'s target directory, for the ports.
#[must_use]
pub(crate) fn sequential_library(sequential: &Metadata) -> Step {
    Step::cargo(
        &[
            "build",
            "--package",
            "eranos-kmp",
            "--features",
            "sequential-ids",
        ],
        "the host library of eranos-kmp, with identifiers that count up",
    )
    .with_variable("CARGO_TARGET_DIR", &sequential.target_directory)
}

/// The Kotlin Multiplatform package's formatter, applied: ktlint over the
/// build scripts, the package's only sources of its own.
#[must_use]
pub(crate) fn formats() -> Vec<Action> {
    vec![Action::run(
        Phase::Format,
        jvm::ktlint_format(
            PROJECT,
            &BUILD_SCRIPTS,
            "the format of the Kotlin Multiplatform build scripts, applied",
        ),
    )]
}

/// The actions that build the Kotlin Multiplatform packages an app consumes
/// into their directory of the packages, cleared first: the release
/// libraries of the Android ABIs in both Android libraries, built with the
/// plugin's release property, and the JVM's JARs beside eranos-kmp's host
/// library in release, which JNA loads from the directory
/// `jna.library.path` names; the JARs are built without the property, under
/// which the plugin would build the library for every desktop, with
/// toolchains the host lacks. An Apple target's layer reaches an app through
/// a publication, which the packages leave to the app's build.
///
/// # Errors
///
/// [`Failure::Variable`] for a variable of [`VARIABLES`] that is not set.
pub(crate) fn release(runner: &impl Runner, metadata: &Metadata) -> Result<Vec<Action>, Failure> {
    let [sdk, jdk] = VARIABLES.map(|name| runner.required(name));
    // Gradle finds the Android SDK through the environment the packages build in.
    sdk?;
    let jdk = jdk?;

    let packaged = crate::gates::packaged(metadata, Language::Kmp);
    let package = packaged.to_string_lossy().into_owned();

    Ok(vec![
        Action::clear(Phase::Package, packaged),
        Action::run(
            Phase::Package,
            gradle(
                &jdk,
                &[
                    "-PreleaseBuild=true",
                    ":generated:bundleAndroidMainAar",
                    ":eranos:bundleAndroidMainAar",
                ],
                "the Kotlin Multiplatform packages' Android libraries",
            ),
        ),
        Action::run(
            Phase::Package,
            gradle(
                &jdk,
                &[UNBUNDLED, ":generated:jvmJar", ":eranos:jvmJar"],
                "the Kotlin Multiplatform packages' JVM JARs",
            ),
        ),
        Action::run(
            Phase::Package,
            Step::cargo(
                &["build", "--release", "--package", "eranos-kmp"],
                "the host library of eranos-kmp, in release",
            ),
        ),
        Action::run(
            Phase::Package,
            Step::new(
                &["-p", &package],
                "the Kotlin Multiplatform packages' directory",
                "mkdir",
            ),
        ),
        Action::run(
            Phase::Package,
            Step::new(
                &[
                    &format!("{PROJECT}/generated/build/outputs/aar/generated.aar"),
                    &format!("{PROJECT}/eranos/build/outputs/aar/eranos.aar"),
                    &format!("{PROJECT}/generated/build/libs/generated-jvm.jar"),
                    &format!("{PROJECT}/eranos/build/libs/eranos-jvm.jar"),
                    &crate::gates::library_file("eranos_kmp", metadata, Profile::Release),
                    &package,
                ],
                "the Kotlin Multiplatform packages",
                "cp",
            ),
        ),
    ])
}

#[cfg(test)]
mod tests;
