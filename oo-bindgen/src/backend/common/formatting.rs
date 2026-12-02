use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::Context;

pub(crate) type FormattingResult<T> = anyhow::Result<T>;

pub(crate) trait Printer {
    fn write(&mut self, s: &str) -> FormattingResult<()>;
    fn newline(&mut self) -> FormattingResult<()>;

    fn writeln(&mut self, s: &str) -> FormattingResult<()> {
        self.newline()?;
        self.write(s)
    }
}

pub(crate) struct FilePrinter {
    path: PathBuf,
    writer: BufWriter<File>,
    first_newline: bool,
}

impl FilePrinter {
    pub(crate) fn new<T: AsRef<Path>>(filepath: T) -> FormattingResult<Self> {
        let path = filepath.as_ref().to_path_buf();
        tracing::info!("Create file: {}", path.display());
        let file =
            File::create(&path).with_context(|| format!("failed to create {}", path.display()))?;
        Ok(Self {
            path,
            writer: BufWriter::new(file),
            first_newline: false,
        })
    }

    /// end the file with a newline and flush it, which dropping the printer would do without
    /// reporting an error
    pub(crate) fn finish(mut self) -> FormattingResult<()> {
        writeln!(self.writer)
            .and_then(|()| self.writer.flush())
            .with_context(|| format!("failed to write {}", self.path.display()))
    }
}

impl Printer for FilePrinter {
    fn write(&mut self, s: &str) -> FormattingResult<()> {
        self.writer
            .write_all(s.as_bytes())
            .with_context(|| format!("failed to write {}", self.path.display()))
    }

    fn newline(&mut self) -> FormattingResult<()> {
        if !self.first_newline {
            self.first_newline = true;
            Ok(())
        } else {
            writeln!(self.writer)
                .with_context(|| format!("failed to write {}", self.path.display()))
        }
    }
}

pub(crate) struct PrefixPrinter<'a, 'b> {
    inner: &'a mut dyn Printer,
    prefix: &'b str,
}

impl<'a, 'b> PrefixPrinter<'a, 'b> {
    pub(crate) fn new(printer: &'a mut dyn Printer, prefix: &'b str) -> Self {
        Self {
            inner: printer,
            prefix,
        }
    }
}

impl Printer for PrefixPrinter<'_, '_> {
    fn write(&mut self, s: &str) -> FormattingResult<()> {
        self.inner.write(s)
    }

    fn newline(&mut self) -> FormattingResult<()> {
        self.inner.newline()?;
        self.inner.write(self.prefix)
    }
}

pub(crate) struct IndentedPrinter<'a> {
    inner: PrefixPrinter<'a, 'static>,
}

impl<'a> IndentedPrinter<'a> {
    pub(crate) fn new(printer: &'a mut dyn Printer) -> Self {
        Self {
            inner: PrefixPrinter::new(printer, "    "),
        }
    }
}

impl Printer for IndentedPrinter<'_> {
    fn write(&mut self, s: &str) -> FormattingResult<()> {
        self.inner.write(s)
    }

    fn newline(&mut self) -> FormattingResult<()> {
        self.inner.newline()
    }
}

pub(crate) struct CommentedPrinter<'a> {
    inner: PrefixPrinter<'a, 'static>,
}

impl<'a> CommentedPrinter<'a> {
    pub(crate) fn new(f: &'a mut dyn Printer) -> Self {
        Self {
            inner: PrefixPrinter::new(f, "// "),
        }
    }
}

impl Printer for CommentedPrinter<'_> {
    fn write(&mut self, s: &str) -> FormattingResult<()> {
        self.inner.write(s)
    }

    fn newline(&mut self) -> FormattingResult<()> {
        self.inner.newline()
    }
}

pub(crate) struct DoxygenPrinter<'a> {
    inner: PrefixPrinter<'a, 'static>,
}

impl<'a> DoxygenPrinter<'a> {
    pub(crate) fn new(printer: &'a mut dyn Printer) -> Self {
        Self {
            inner: PrefixPrinter::new(printer, "/// "),
        }
    }
}

impl Printer for DoxygenPrinter<'_> {
    fn write(&mut self, s: &str) -> FormattingResult<()> {
        self.inner.write(s)
    }

    fn newline(&mut self) -> FormattingResult<()> {
        self.inner.newline()
    }
}

pub(crate) fn indented<F, T>(f: &mut dyn Printer, cb: F) -> FormattingResult<T>
where
    F: FnOnce(&mut dyn Printer) -> FormattingResult<T>,
{
    let mut printer = IndentedPrinter::new(f);
    cb(&mut printer)
}

pub(crate) fn commented<F, T>(f: &mut dyn Printer, cb: F) -> FormattingResult<T>
where
    F: FnOnce(&mut dyn Printer) -> FormattingResult<T>,
{
    let mut printer = CommentedPrinter::new(f);
    cb(&mut printer)
}

pub(crate) fn doxygen<F, T>(f: &mut dyn Printer, cb: F) -> FormattingResult<T>
where
    F: FnOnce(&mut dyn Printer) -> FormattingResult<T>,
{
    let mut printer = DoxygenPrinter::new(f);
    cb(&mut printer)
}

pub(crate) fn blocked_open_close<F, T>(
    f: &mut dyn Printer,
    open: &str,
    close: &str,
    cb: F,
) -> FormattingResult<T>
where
    F: FnOnce(&mut dyn Printer) -> FormattingResult<T>,
{
    f.writeln(open)?;
    let result = indented(f, |f| cb(f))?;
    f.writeln(close)?;

    Ok(result)
}

pub(crate) fn blocked<F, T>(f: &mut dyn Printer, cb: F) -> FormattingResult<T>
where
    F: FnOnce(&mut dyn Printer) -> FormattingResult<T>,
{
    blocked_open_close(f, "{", "}", cb)
}
