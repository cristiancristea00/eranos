//! The `uniffi` generator for Swift, Kotlin, and Python, of the release that
//! builds the library, so the generated code reads the library's metadata as
//! written.
//!
//! The Swift and the Python it writes read and write buffers through the code
//! of `runtime`, which takes the place of the template's, as its lazy imports
//! do in Python.
#![forbid(unsafe_code)]

mod runtime;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    // It ends the process itself when it fails.
    uniffi::uniffi_bindgen_main();

    match runtime::install(env::args()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
