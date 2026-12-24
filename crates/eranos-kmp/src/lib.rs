//! The bindings of eranos for Kotlin Multiplatform, through `uniffi` and
//! `OxiKT`, the Gradle plugin of the package.
//!
//! The crate compiles the sources of `eranos-uniffi` against `uniffi` 0.32.2,
//! whose metadata `OxiKT` 1.5 reads, so the mirrors, objects, and value helpers
//! are those of the other bindings.

uniffi::setup_scaffolding!("eranos");

#[path = "../../eranos-uniffi/src/crossing.rs"]
mod crossing;
#[path = "../../eranos-uniffi/src/mirrors.rs"]
mod mirrors;
#[path = "../../eranos-uniffi/src/objects.rs"]
mod objects;
#[path = "../../eranos-uniffi/src/values.rs"]
mod values;
