#![allow(clippy::missing_safety_doc)]

extern crate alloc;

pub use callback::*;
pub use class::*;
pub use collection::*;
pub use duration::*;
pub use enums::*;
pub use error::*;
use fallback::*;
pub use integer::*;
pub(crate) use interface_defaults::*;
pub use iterator::*;
pub use lifetime::*;
pub use opaque_struct::*;
pub use primitive_iterator::*;
pub use primitive_pointers::*;
pub use strings::*;
pub use thread_class::*;
use universal::*;

mod callback;
mod class;
mod collection;
mod duration;
mod enums;
mod error;
mod fallback;
mod integer;
mod interface_defaults;
mod iterator;
mod lifetime;
mod opaque_struct;
mod primitive_iterator;
mod primitive_pointers;
mod strings;
mod thread_class;
mod universal;

#[allow(clippy::extra_unused_lifetimes)]
#[allow(clippy::needless_lifetimes)]
pub mod ffi;

/// the version this library reports, which a test sets with `FOO_FFI_REPORTED_VERSION` to load a
/// library that doesn't match its bindings
fn version() -> &'static std::ffi::CStr {
    static VERSION: std::sync::OnceLock<std::ffi::CString> = std::sync::OnceLock::new();
    VERSION.get_or_init(|| {
        let version =
            std::env::var("FOO_FFI_REPORTED_VERSION").unwrap_or_else(|_| "1.2.3".to_string());
        std::ffi::CString::new(version).expect("a version has no NUL")
    })
}

/// Which generated structs are `Clone`, checked when this compiles
///
/// A copy of a callback interface, or of a struct that holds one, would release it twice.
#[cfg(test)]
mod clone_checks {
    use crate::ffi::{EmptyInterface, InnerStructure, Structure, TwoNormal};

    /// Implemented once for a type that isn't `Clone` and twice for one that is, so naming the
    /// implementation of a `Clone` type is ambiguous and doesn't compile
    trait NotClone<Marker> {
        const OK: () = ();
    }
    struct IsClone;
    impl<T> NotClone<()> for T {}
    impl<T: Clone> NotClone<IsClone> for T {}

    const _: () = <EmptyInterface as NotClone<_>>::OK;
    const _: () = <InnerStructure as NotClone<_>>::OK;
    const _: () = <Structure as NotClone<_>>::OK;
    const _: () = <TwoNormal as NotClone<IsClone>>::OK;
}
