//! llvm-cov's line records: a reader that skipped a record, or asked one copy
//! of a header's function for what another ran, would pass a layer that the
//! tests do not cover, or refuse one that they do.

use std::assert_matches;

use super::*;

/// Line records of one header, as llvm-cov prints them.
fn report(records: &[&str]) -> String {
    format!("SF:/layer.h\n{}\nend_of_record\n", records.join("\n"))
}

/// A function that starts on the line of another, as a closure does in the
/// getter that makes it, would hide behind it if a line stood for both; it is
/// counted, and named by its line, on its own.
#[test]
fn each_function_of_a_line_counts_where_each_name_is_one() {
    let report = report(&[
        "FN:1,getter",
        "FN:1,closure",
        "FNDA:1,getter",
        "FNDA:0,closure",
        "DA:1,1",
    ]);
    let functions = Records::parse(&report).unwrap().functions();

    assert_eq!(functions.to_string(), "1 of 2");
    assert_eq!(functions.unrun, "\n  a function at /layer.h:1");
}

/// The instantiations of a C++ template have names of their own, and one of
/// them that ran runs the template's code: they count as one function, which
/// one instantiation that ran covers, whichever it is.
#[test]
fn the_functions_of_a_line_are_one_where_they_are_copies() {
    for ran in ["first", "second", "third"] {
        let runs = |name| u8::from(ran == name);
        let report = report(&[
            "FN:1,first",
            "FN:1,second",
            "FN:1,third",
            "FN:2,other",
            &format!("FNDA:{},first", runs("first")),
            &format!("FNDA:{},second", runs("second")),
            &format!("FNDA:{},third", runs("third")),
            "FNDA:0,other",
            "DA:1,1",
        ]);
        let functions = Records::parse(&report).unwrap().functions_by_line();

        assert_eq!(functions.to_string(), "1 of 2", "{ran}");
        assert_eq!(functions.unrun, "\n  the function other at /layer.h:2");
    }
}

/// A branch counts as taken when any copy took it, and one whose condition
/// never ran, which llvm-cov writes with `-`, as one that was not.
#[test]
fn a_branch_that_one_copy_took_is_taken() {
    let copy = |first, second| {
        report(&[
            "FN:1,first",
            "FNDA:1,first",
            "DA:1,1",
            &format!("BRDA:1,0,0,{first}"),
            &format!("BRDA:1,0,1,{second}"),
        ])
    };

    for (first, second, taken) in [
        (copy(3, 0), copy(0, 1), "2 of 2"),
        (copy(3, 0), copy(2, 0), "1 of 2"),
    ] {
        let both = format!("{first}{second}");
        let branches = Records::parse(&both).unwrap().branches();

        assert_eq!(branches.to_string(), taken);
    }

    let unreached = report(&["FN:1,first", "FNDA:0,first", "DA:1,0", "BRDA:1,0,0,-"]);
    let branches = Records::parse(&unreached).unwrap().branches();

    assert_eq!(branches.to_string(), "0 of 1");
    assert_eq!(branches.unrun, "\n  a branch at /layer.h:1");
}

/// Records the gates cannot read, or a report of nothing, would otherwise
/// pass for full coverage; each fails as what it is.
#[test]
fn records_of_another_form_are_refused() {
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
        report(&["FN:1,first", "FNDA:1", "DA:1,1"]),
        report(&[function, "FNDA:1,second", "DA:1,1"]),
        report(&[function, "DA:1"]),
        report(&[function, "DA:one,1"]),
        report(&[function, "DA:1,=="]),
        report(&[function, "DA:1,1", "BRDA:1"]),
        report(&[function, "DA:1,1", "BRDA:one,0,0,1"]),
        report(&[function, "DA:1,1", "BRDA:1,0"]),
        report(&[function, "DA:1,1", "BRDA:1,0,0,+"]),
    ] {
        assert_matches!(
            Records::parse(&output),
            Err(Failure::CoverageRecords(_)),
            "{output}"
        );
    }
}
