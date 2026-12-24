//! The code with which the generated Swift and Python read and write
//! buffers, and Python's imports of modules that few calls need, installed in
//! the files the generator writes.
//!
//! `uniffi` compiles its templates in and takes no other, and those of Swift
//! and Python spend most of a read on fetching each number: Swift through a
//! generic copy that the compiler does not specialise, and Python through a
//! slice of a ctypes pointer. The blocks of code here read and write the same
//! bytes and take the place of the template's. Python's imports of
//! `asyncio`, which only an awaited call needs, and of four modules that the
//! template imports for features this library does not use become lazy. Each
//! names the block it
//! replaces by the lines around it and by a fingerprint of its text, so a
//! release of `uniffi` that changes a template stops the generator until the
//! block is compared with the new one (docs/BINDINGS.md § 8).

use std::error::Error;
use std::fs;
use std::path::PathBuf;

/// A language whose generated file takes blocks from here.
struct Language {
    /// The language, as `--language` names it.
    name: &'static str,
    /// The file the generator writes for it, in the output directory.
    file: &'static str,
    /// The blocks the file takes.
    blocks: &'static [Block],
}

/// A block of code that takes the place of one of the template's.
struct Block {
    /// The first line of the template's block, which its file holds once.
    first: &'static str,
    /// The first line after the block.
    next: &'static str,
    /// The [`fingerprint`] of the template's block.
    fingerprint: u64,
    replacement: &'static str,
}

/// Every language whose generated file takes blocks from here. The names of
/// the files follow `uniffi.toml` of eranos-uniffi and its namespace.
const LANGUAGES: [Language; 2] = [
    Language {
        name: "python",
        file: "eranos.py",
        blocks: &[
            Block {
                first: "import datetime\n",
                next: "import platform\n",
                fingerprint: 0x3860_eed2_e255_4a96,
                replacement: include_str!("runtime/imports.py"),
            },
            Block {
                first: "class _UniffiRustBufferStream:\n",
                next: "# A handful of classes and functions to support the generated data structures.\n",
                fingerprint: 0xbc2c_d96b_c66a_fd03,
                replacement: include_str!("runtime/buffer.py"),
            },
        ],
    },
    Language {
        name: "swift",
        file: "EranosGenerated.swift",
        blocks: &[
            Block {
                first: "fileprivate func readInt<T: FixedWidthInteger>(",
                next: "// Reads an arbitrary number of bytes, to be used to read\n",
                fingerprint: 0x60b2_a7d4_36c0_f3a7,
                replacement: include_str!("runtime/read_int.swift"),
            },
            Block {
                first: "    public static func read(from buf: inout (data: Data, offset: Data.Index)) throws -> String {\n",
                next: "    public static func write(_ value: String, into buf: inout [UInt8]) {\n",
                fingerprint: 0x9e60_32f9_b270_51c2,
                replacement: include_str!("runtime/read_string.swift"),
            },
        ],
    },
];

/// Installs the blocks in the files that the generator, run with
/// `arguments`, wrote.
///
/// # Errors
///
/// When a file cannot be read or written, or holds another template than a
/// block was written for.
pub(crate) fn install(arguments: impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let Options {
        languages,
        directory,
    } = Options::of(arguments);

    for language in &LANGUAGES {
        if languages.iter().any(|name| name == language.name) {
            let file = directory.join(language.file);
            let generated = fs::read_to_string(&file)
                .map_err(|error| format!("cannot read {}: {error}", file.display()))?;

            fs::write(&file, language.installed(generated)?)?;
        }
    }

    Ok(())
}

impl Language {
    /// The file `generated` with every block in its place.
    fn installed(&self, generated: String) -> Result<String, String> {
        self.blocks.iter().try_fold(generated, |text, block| {
            block.installed(&text).ok_or_else(|| {
                format!(
                    "the template of {} does not hold the block that starts with `{}` as it was \
                     when its replacement was written: compare the two and update its fingerprint",
                    self.file,
                    block.first.trim_end(),
                )
            })
        })
    }
}

impl Block {
    /// The file `generated` with the block in the template's place, or
    /// `None` when it does not hold the template's block, once, as it was
    /// when the replacement was written.
    fn installed(&self, generated: &str) -> Option<String> {
        let (before, rest) = generated.split_once(self.first)?;
        let (block, after) = rest.split_once(self.next)?;
        let known = !rest.contains(self.first) && self.fingerprint == fingerprint(block);

        known.then(|| [before, self.replacement, self.next, after].concat())
    }
}

/// What the generator was asked for: only what [`install`] reads of it.
#[derive(Debug, Default, PartialEq, Eq)]
struct Options {
    /// The languages, as `--language` names them.
    languages: Vec<String>,
    /// The output directory.
    directory: PathBuf,
}

impl Options {
    /// The options of a command line that the generator has accepted, in
    /// each form its parser takes: `--out-dir DIRECTORY`,
    /// `--out-dir=DIRECTORY`, and `-o DIRECTORY`.
    fn of(mut arguments: impl Iterator<Item = String>) -> Self {
        let mut options = Self::default();

        while let Some(argument) = arguments.next() {
            let (option, value) = match argument.split_once('=') {
                Some((option, value)) => (option, Some(value.to_owned())),
                None => (argument.as_str(), None),
            };

            match option {
                "--language" | "-l" => options.languages.extend(value.or_else(|| arguments.next())),
                "--out-dir" | "-o" => {
                    options.directory = value
                        .or_else(|| arguments.next())
                        .unwrap_or_default()
                        .into();
                }
                _ => {}
            }
        }

        options
    }
}

/// The FNV-1a hash of `text`, which tells one release's template from
/// another's.
fn fingerprint(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[cfg(test)]
mod tests;
