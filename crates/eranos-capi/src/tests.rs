//! What the C and C++ tests cannot reach of the bridge: the end of the process
//! after a job panicked, which no call can bring about, and the null pointers
//! that C passes for an absent object. A panic that ended the worker alone
//! would leave every later callback waiting, and a null pointer taken as a
//! reference is undefined behaviour.

use std::collections::BTreeSet;
use std::env;
use std::process::Command;

use super::*;

/// The variable that makes this test program the child that panics.
const PANICS: &str = "ERANOS_CAPI_TEST_PANICS";

/// A job that panics must end the whole process, not its thread alone, and
/// not as the panic of a test, which an app's process would survive.
#[test]
fn a_panic_in_a_job_ends_the_process() {
    if env::var_os(PANICS).is_some() {
        thread::spawn(|| guarded(|| panic!("the job panics")))
            .join()
            .unwrap_or_default();

        return;
    }

    let child = Command::new(env::current_exe().unwrap())
        .args(["--exact", "tests::a_panic_in_a_job_ends_the_process"])
        .env(PANICS, "1")
        .output()
        .unwrap();

    // SIGABRT on Unix; Windows has a code of its own for an abort.
    #[cfg(unix)]
    assert_eq!(
        std::os::unix::process::ExitStatusExt::signal(&child.status),
        Some(6)
    );
    // 0 is the code of a test that passes, and 101 of one that panics.
    #[cfg(not(unix))]
    assert!(!matches!(child.status.code(), None | Some(0 | 101)));
}

/// The C layer hands what a getter lends to that type's `copy`, a null
/// pointer where the getter lends none, and C has one signature for both
/// forms of `copy`: of the bridge, only this keeps a type that may be absent
/// from the form that takes a reference.
#[test]
fn a_type_that_may_be_absent_copies_an_absent_object() {
    let mut absent = BTreeSet::new();
    let mut present = BTreeSet::new();

    for source in [
        include_str!("error.rs"),
        include_str!("generated/expense_group.rs"),
        include_str!("generated/records.rs"),
        include_str!("values.rs"),
    ] {
        // Whatever lifetime a getter names, or none.
        absent.extend(source.split("Option<&").skip(1).filter_map(|rest| {
            let borrowed = rest.split('>').next()?;

            borrowed.split_whitespace().next_back()
        }));

        let mut object = "";

        for line in source.lines().map(str::trim) {
            if let Some(name) = line
                .strip_prefix("impl ")
                .and_then(|rest| rest.strip_suffix(" {"))
            {
                object = name;
            } else if line.starts_with("pub fn copy(object: &Self)") {
                present.insert(object);
            }
        }
    }

    // The two that every group reads: a list's record, and a required field.
    assert!(absent.contains("EranosExpenseItem"), "{absent:?}");
    assert!(present.contains("EranosCost"), "{present:?}");
    assert_eq!(
        present.intersection(&absent).collect::<Vec<_>>(),
        Vec::<&&str>::new()
    );
}
