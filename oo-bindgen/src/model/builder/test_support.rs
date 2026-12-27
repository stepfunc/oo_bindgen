use std::path::PathBuf;

use crate::model::*;

/// an empty library for builder tests
pub(crate) fn library() -> LibraryBuilder {
    let info = LibraryInfo {
        description: String::new(),
        project_url: String::new(),
        repository: String::new(),
        license_name: String::new(),
        license_description: Vec::new(),
        license_path: PathBuf::new(),
        developers: Vec::new(),
        logo_png: &[],
    };
    let settings = LibrarySettings::create(
        "foo",
        "foo",
        ClassSettings::default(),
        IteratorSettings::default(),
        CollectionSettings::default(),
        FutureSettings::default(),
        InterfaceSettings::default(),
    )
    .unwrap();
    LibraryBuilder::new(Version::new(1, 0, 0), info, settings)
}
