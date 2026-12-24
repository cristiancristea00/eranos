//! What the JVM packages share: their Gradle runs, the branches their tests
//! take, and how the JVM starts the port of an example.

use crate::Failure;
use crate::gates::Metadata;
use crate::plan::{Action, Phase};
use crate::process::Step;
use crate::records::Tally;

/// The step that runs Gradle's `tasks` in `project`, a directory under the
/// workspace root, reported as `name`, with every deprecation warning an
/// error, so a build that the next Gradle would refuse fails with this one.
#[must_use]
pub(crate) fn gradle(project: &str, tasks: &[&str], name: &str) -> Step {
    let mut arguments = vec!["gradlew", "--warning-mode=fail"];
    arguments.extend(tasks);

    Step::new(&arguments, name, "sh").in_directory(project)
}

/// The step that checks the format of the files of `project` that `files`
/// match with ktlint, reported as `name`.
#[must_use]
pub(crate) fn ktlint(project: &str, files: &[&str], name: &str) -> Step {
    let mut arguments = vec!["--relative"];
    arguments.extend(files);

    Step::new(&arguments, name, "ktlint").in_directory(project)
}

/// The step that applies ktlint's format to the files of `project` that
/// `files` match, reported as `name`.
#[must_use]
pub(crate) fn ktlint_format(project: &str, files: &[&str], name: &str) -> Step {
    let mut arguments = vec!["--format", "--relative"];
    arguments.extend(files);

    Step::new(&arguments, name, "ktlint").in_directory(project)
}

/// The step that runs Gradle's `tasks` as [`gradle`] does, with the tests
/// loading the host library from `metadata`'s target directory.
#[must_use]
pub(crate) fn gradle_on_library(
    project: &str,
    metadata: &Metadata,
    tasks: &[&str],
    name: &str,
) -> Step {
    let library = format!("-Peranos.library={}/debug", metadata.target_directory);
    let mut arguments = vec![library.as_str()];

    arguments.extend(tasks);

    gradle(project, &arguments, name)
}

/// The action that prints how many branches of the `language` layer its tests
/// take, from the XML report at `path`, from the workspace root, which a
/// Gradle run wrote before it. Nothing holds the branches to the whole layer,
/// since the compilers write some that no test can take.
#[must_use]
pub(crate) fn branch_report(language: &'static str, path: &str) -> Action {
    Action::read(
        Phase::Test,
        Step::new(&[path], &format!("the {language} tests' branches"), "cat"),
        move |report| {
            let branches = branches(&report)?;

            Ok(vec![Action::report(
                Phase::Test,
                format!(
                    "the {language} tests take {branches} branches{}",
                    branches.unrun
                ),
            )])
        },
    )
}

/// How many branches the tests took, read from `report`, the XML that `JaCoCo`
/// and Kover write alike: a `sourcefile` element for each source file, and in
/// it a `line` element for each line of code, whose `mb` and `cb` are the
/// branches that the tests missed and took.
///
/// # Errors
///
/// [`Failure::CoverageRecords`] with the first line of another form, and when
/// the report holds no line, since a report of nothing would pass for a whole
/// one.
fn branches(report: &str) -> Result<Tally, Failure> {
    let mut tally = Tally::default();
    let mut file = None;
    let mut is_empty = true;

    for element in report.split('<') {
        if element.starts_with("sourcefile ") {
            file = attribute(element, " name=\"");
        }

        if !element.starts_with("line ") {
            continue;
        }

        let unreadable = || Failure::CoverageRecords(format!("`<{}`", element.trim_end()));
        let count = |start| {
            attribute(element, start)
                .and_then(|value| value.parse::<usize>().ok())
                .ok_or_else(unreadable)
        };
        let file = file.ok_or_else(unreadable)?;
        let line = count(" nr=\"")?;
        let missed = count(" mb=\"")?;
        let taken = count(" cb=\"")?;
        let all = missed + taken;

        is_empty = false;
        tally.add(
            taken,
            all,
            format_args!("{missed} of the {all} branches at {file}:{line}"),
        );
    }

    if is_empty {
        return Err(Failure::CoverageRecords("they hold no line".to_owned()));
    }

    Ok(tally)
}

/// The value of the attribute of `element`, an XML start tag, that `start`
/// begins: a space, its name, and `="`, in which form `JaCoCo` and Kover write
/// every attribute. The caller writes it whole, since a report has thousands
/// of lines, and joining it here would allocate for each attribute of each.
fn attribute<'report>(element: &'report str, start: &str) -> Option<&'report str> {
    let (_, value) = element.split_once(start)?;

    value.split_once('"').map(|(value, _)| value)
}

/// Where a JVM language's ports are gathered, and how the JVM starts one.
pub(crate) struct Jvm {
    /// The class that holds a port's `main`, in the package
    /// `eranos.examples.<example>`, named without underscores.
    pub(crate) class: &'static str,
    /// The language, as a report that differs names it.
    pub(crate) language: &'static str,
    /// The system property that names the directory the library loads from.
    pub(crate) library_path: &'static str,
    /// The directory, from the workspace root, that holds the ports and
    /// every library they run with.
    pub(crate) ports: &'static str,
}

/// The step that runs the port of `example` in `jvm`'s language on the
/// `java` of the JDK at `jdk`, the library loading from `sequential`'s
/// target directory. The port calls native code from the class path, which
/// the launcher grants native access, and refuses it to any code the
/// command line does not grant it to, as the Java tests run. It writes its
/// report in UTF-8, as the Rust example does, whatever the machine's locale,
/// from which the JVM would otherwise take the encoding of its output.
#[must_use]
pub(crate) fn port(jvm: &Jvm, example: &str, jdk: &str, sequential: &Metadata) -> Step {
    let library = format!(
        "-D{}={}/debug",
        jvm.library_path, sequential.target_directory
    );
    let classes = format!("{}/*", jvm.ports);
    let class = format!("eranos.examples.{}.{}", example.replace('_', ""), jvm.class);
    let arguments = [
        "--enable-native-access=ALL-UNNAMED",
        "--illegal-native-access=deny",
        "-Dstdout.encoding=UTF-8",
        &library,
        "-cp",
        &classes,
        &class,
    ];

    Step::new(
        &arguments,
        &format!("the {} port of {example}", jvm.language),
        &format!("{jdk}/bin/java"),
    )
}

#[cfg(test)]
mod tests;
