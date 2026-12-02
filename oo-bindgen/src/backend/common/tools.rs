use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{ensure, Context};

use crate::backend::FormattingResult;

/// run doxygen in `cwd` with the configuration read from stdin to generate `what`
pub(crate) fn run_doxygen(cwd: &Path, what: &str, config_lines: &[&str]) -> FormattingResult<()> {
    let mut command = Command::new("doxygen")
        .current_dir(cwd)
        .arg("-")
        .stdin(Stdio::piped())
        .spawn()
        .with_context(|| format!("failed to start doxygen to generate the {what}"))?;

    {
        let stdin = command.stdin.as_mut().context("doxygen has no stdin")?;
        for line in config_lines {
            stdin.write_all(&format!("{line}\n").into_bytes())?;
        }
    }

    let status = command.wait()?;
    ensure!(
        status.success(),
        "doxygen failed with {status} generating the {what} in {}",
        cwd.display()
    );
    Ok(())
}

/// the last component of a path that names a file, such as a license or an extra file to copy
pub(crate) fn file_name(path: &Path) -> FormattingResult<&OsStr> {
    path.file_name()
        .with_context(|| format!("{} doesn't name a file", path.display()))
}
