pub(crate) mod api;

mod jni;
pub use jni::*;

use crate::model::*;

/// Constructors and destructors pass the instance's address as a `long`: Java registers the
/// cleanup of the instance a constructor returns, and the cleanup has only the address to destroy
pub(crate) struct Lifecycle {
    constructors: std::collections::HashSet<Name>,
    destructors: std::collections::HashSet<Name>,
}

#[derive(Copy, Clone, PartialEq)]
pub(crate) enum Raw {
    No,
    Constructor,
    Destructor,
}

impl Lifecycle {
    pub(crate) fn new(lib: &Library) -> Self {
        Self {
            constructors: lib
                .classes()
                .filter_map(|x| x.constructor.as_ref())
                .map(|x| x.function.name.clone())
                .collect(),
            destructors: lib
                .classes()
                .filter_map(|x| x.destructor.as_ref())
                .map(|x| x.function.name.clone())
                .collect(),
        }
    }

    pub(crate) fn raw(&self, function: &Function<Validated>) -> Raw {
        if self.constructors.contains(&function.name) {
            Raw::Constructor
        } else if self.destructors.contains(&function.name) {
            Raw::Destructor
        } else {
            Raw::No
        }
    }
}
