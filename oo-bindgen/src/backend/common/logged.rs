//! Filesystem operations that log what they do and name their paths in any error

use std::path::Path;

use anyhow::Context;

use crate::backend::FormattingResult;

pub(crate) fn copy<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> FormattingResult<u64> {
    let (from, to) = (from.as_ref(), to.as_ref());
    tracing::info!("Copy: {} to {}", from.display(), to.display());
    std::fs::copy(from, to)
        .with_context(|| format!("failed to copy {} to {}", from.display(), to.display()))
}

pub(crate) fn write<P: AsRef<Path>, C: AsRef<[u8]>>(path: P, contents: C) -> FormattingResult<()> {
    let path = path.as_ref();
    tracing::info!("Write file: {}", path.display());
    std::fs::write(path, contents).with_context(|| format!("failed to write {}", path.display()))
}

pub(crate) fn create_dir_all<P: AsRef<Path>>(path: P) -> FormattingResult<()> {
    let path = path.as_ref();
    tracing::info!("Create dir: {}", path.display());
    std::fs::create_dir_all(path).with_context(|| format!("failed to create {}", path.display()))
}

pub(crate) fn remove_dir_all<P: AsRef<Path>>(path: P) -> FormattingResult<()> {
    let path = path.as_ref();
    tracing::info!("Remove dir: {}", path.display());
    std::fs::remove_dir_all(path).with_context(|| format!("failed to remove {}", path.display()))
}
