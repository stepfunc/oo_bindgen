// a wildcard arm would take a newly added model variant without the backend deciding what to emit
#![deny(clippy::wildcard_enum_match_arm)]

pub(crate) mod c;
pub(crate) mod dotnet;
/// generation routines for Java bindings
pub mod java;
/// generation routines for the Rust FFI
pub mod rust;

mod common;
pub(crate) use common::*;
