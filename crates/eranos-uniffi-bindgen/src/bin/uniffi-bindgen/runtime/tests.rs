//! Tests of where a block goes and of when it is refused. The tests of the
//! Swift and the Python packages run the code of the blocks, since both
//! packages compile the files the generator writes.

use super::{Block, Language, Options};

/// A template whose block, `slow`, stands between two other lines.
const TEMPLATE: &str = "before\nfn read(\n    slow\n// next\nafter\n";

/// A language of one block, written for [`TEMPLATE`]'s.
const LANGUAGE: Language = Language {
    name: "python",
    file: "eranos.py",
    blocks: &[Block {
        first: "fn read(\n",
        next: "// next\n",
        fingerprint: 0x70e8_768d_d099_9de6,
        replacement: "fn read(\n    fast\n",
    }],
};

/// The options of the command line `line`.
fn options(line: &str) -> Options {
    Options::of(line.split(' ').map(str::to_owned))
}

/// Without this, the generated code would lose the lines around a block, or
/// keep the template's block beside its replacement.
#[test]
fn a_block_takes_the_place_of_the_templates_and_leaves_the_rest() {
    assert_eq!(
        LANGUAGE.installed(TEMPLATE.to_owned()),
        Ok("before\nfn read(\n    fast\n// next\nafter\n".to_owned()),
    );
}

/// Without this, a release of `uniffi` that changes what the block does, or
/// that repeats or drops it, would ship with code written for another one.
#[test]
fn a_block_is_refused_for_another_template_than_it_was_written_for() {
    for changed in [
        TEMPLATE.replace("slow", "slower"),
        TEMPLATE.replace("fn read(", "fn fetch("),
        TEMPLATE.replace("// next", "// other"),
        [TEMPLATE, TEMPLATE].concat(),
    ] {
        let refusal = LANGUAGE.installed(changed).unwrap_err();

        assert!(refusal.contains("eranos.py"), "{refusal}");
        assert!(refusal.contains("`fn read(`"), "{refusal}");
    }
}

/// Without this, a build that spells an option another way, as maturin may,
/// would package the template's code.
#[test]
fn every_form_of_an_option_the_generator_takes_is_read() {
    let expected = Options {
        languages: vec!["swift".to_owned()],
        directory: "out".into(),
    };

    for line in [
        "uniffi-bindgen generate --library a.dylib --language swift --out-dir out --no-format",
        "uniffi-bindgen generate --out-dir=out --language=swift a.dylib",
        "uniffi-bindgen generate -l swift -o out a.dylib",
    ] {
        assert_eq!(options(line), expected, "{line}");
    }
}

/// Without this, a command that writes two languages at once would leave
/// the second as the template writes it.
#[test]
fn every_language_of_a_command_is_read() {
    assert_eq!(
        options("uniffi-bindgen generate -l swift -l python -o out a.dylib").languages,
        ["swift", "python"],
    );
}
