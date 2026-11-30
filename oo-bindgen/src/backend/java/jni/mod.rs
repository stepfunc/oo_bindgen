use crate::backend::*;
use crate::model::*;

use crate::backend::java::jni::binding::Bindings;
use crate::backend::java::jni::conversion::*;

use std::path::Path;

mod binding;
mod classes;
mod conversion;
mod enums;
mod exceptions;
mod interface;
mod java;
mod structs;

/// Configuration for JNI (Rust) generation
pub struct JniBindgenConfig<'a> {
    /// Maven group id (e.g. io.stepfunc)
    pub group_id: &'a str,
    /// Name of the FFI target
    pub ffi_name: &'a str,
}

impl JniBindgenConfig<'_> {
    /// Java package of the library, e.g. `io.stepfunc.foo`
    fn java_package(&self, libname: &str) -> String {
        format!("{}.{libname}", self.group_id)
    }
}

fn module<F>(name: &str, f: &mut dyn Printer, write: F) -> FormattingResult<()>
where
    F: FnOnce(&mut dyn Printer) -> FormattingResult<()>,
{
    f.newline()?;
    f.writeln(&format!("pub(crate) mod {name} {{"))?;
    indented(f, write)?;
    f.writeln("}")?;
    Ok(())
}

/// Generate all of the JNI (Rust) source code that glues the Java and FFI together
///
/// This function is typically called from a build.rs script in a target that builds
/// the JNI shared library
pub fn generate_jni(path: &Path, lib: &Library, config: &JniBindgenConfig) -> FormattingResult<()> {
    let mut f = FilePrinter::new(path)?;
    let package = config.java_package(&lib.settings.name);
    let mut bindings = Bindings::new();

    module("java", &mut f, |f| java::generate(f, &mut bindings))?;
    module("enums", &mut f, |f| {
        enums::generate(f, lib, &package, &mut bindings)
    })?;
    module("classes", &mut f, |f| {
        classes::generate(f, lib, config, &package, &mut bindings)
    })?;
    module("structs", &mut f, |f| {
        structs::generate(f, lib, config, &package, &mut bindings)
    })?;
    module("interfaces", &mut f, |f| {
        interface::generate(f, lib, config, &package, &mut bindings)
    })?;
    module("exceptions", &mut f, |f| {
        exceptions::generate(f, lib, &package, &mut bindings)
    })?;
    module("functions", &mut f, |f| {
        write_functions(f, lib, config, &package)
    })?;
    module("collections", &mut f, |f| {
        for col in lib.collections() {
            write_collection_guard(f, config, col)?;
        }
        Ok(())
    })?;
    module("iterators", &mut f, |f| {
        for iter in lib.iterators() {
            write_iterator_conversion(f, config, iter)?;
        }
        Ok(())
    })?;
    module("util", &mut f, |f| {
        for line in include_str!("copy/util.rs").lines() {
            f.writeln(line)?;
        }
        Ok(())
    })?;

    bindings.write_on_load(
        &mut f,
        &format!("{}/NativeFunctions", package.replace('.', "/")),
    )
}

/// convert a native iterator into a Java list
fn write_iterator_conversion(
    f: &mut dyn Printer,
    config: &JniBindgenConfig,
    iter: &Handle<AbstractIterator<Validated>>,
) -> FormattingResult<()> {
    f.newline()?;
    f.writeln(&format!(
        "pub(crate) fn {}<'local>(_env: &mut jni::Env<'local>, iter: {}) -> jni::errors::Result<crate::java::List<'local>> {{",
        iter.name(),
        iter.iter_class.get_rust_type(config.ffi_name)
    ))?;
    indented(f, |f| {
        f.writeln("let list = crate::java::ArrayList::new(_env)?;")?;
        f.writeln(&format!(
            "while let Some(next) = unsafe {{ {}::ffi::{}_{}(iter).as_ref() }} {{",
            config.ffi_name, iter.iter_class.settings.c_ffi_prefix, iter.next_function.name
        ))?;
        indented(f, |f| {
            f.writeln("_env.with_local_frame(1, |_env| -> jni::errors::Result<()> {")?;
            indented(f, |f| {
                f.writeln(&format!("let next = {};", iter.item_type.convert("*next")))?;
                f.writeln("list.add(_env, &next)?;")?;
                f.writeln("Ok(())")
            })?;
            f.writeln("})?;")
        })?;
        f.writeln("}")?;
        f.writeln("Ok(list.into())")
    })?;
    f.writeln("}")
}

/// guard that builds the native collection from a Java list
fn write_collection_guard(
    f: &mut dyn Printer,
    config: &JniBindgenConfig,
    col: &Handle<Collection<Validated>>,
) -> FormattingResult<()> {
    let collection_name = col.collection_class.name.camel_case();
    let c_ffi_prefix = col.collection_class.settings.c_ffi_prefix.clone();
    let native_type = format!("*mut {}::{}", config.ffi_name, collection_name);

    f.newline()?;
    f.writeln("/// Guard that builds the native collection from a Java list")?;
    f.writeln(&format!("pub(crate) struct {collection_name} {{"))?;
    indented(f, |f| f.writeln(&format!("inner: {native_type},")))?;
    f.writeln("}")?;

    f.newline()?;
    f.writeln(&format!("impl std::ops::Deref for {collection_name} {{"))?;
    indented(f, |f| {
        f.writeln(&format!("type Target = {native_type};"))?;
        f.newline()?;
        f.writeln("fn deref(&self) -> &Self::Target {")?;
        indented(f, |f| f.writeln("&self.inner"))?;
        f.writeln("}")
    })?;
    f.writeln("}")?;

    f.newline()?;
    f.writeln(&format!("impl {collection_name} {{"))?;
    indented(f, |f| {
        f.writeln("pub(crate) fn new(_env: &mut jni::Env, list: &crate::java::List) -> jni::errors::Result<Self> {")?;
        indented(f, |f| {
            let size = if col.has_reserve {
                f.writeln("let size = list.size(_env)? as u32;")?;
                "size"
            } else {
                ""
            };
            f.writeln(&format!(
                "let col = Self {{ inner: unsafe {{ {}::ffi::{}_{}({}) }} }};",
                config.ffi_name, c_ffi_prefix, col.create_func.name, size
            ))?;
            f.writeln("let it = list.iterator(_env)?;")?;
            f.writeln("while it.has_next(_env)? {")?;
            indented(f, |f| {
                f.writeln("_env.with_local_frame(1, |_env| -> jni::errors::Result<()> {")?;
                indented(f, |f| {
                    // list items are objects
                    let item_type = match &col.item_type {
                        FunctionArgument::Basic(BasicType::Primitive(x)) => x.boxed_sig_type(),
                        x => x.sig_type(),
                    };
                    f.writeln("let next = it.next(_env)?;")?;
                    f.writeln(&format!(
                        "let next = _env.cast_local::<{}>(next)?;",
                        item_type.rust_path()
                    ))?;
                    if let Some(converted) = col.item_type.to_rust_from_object("next") {
                        f.writeln(&format!("let next = {converted};"))?;
                    }
                    let arg = col
                        .item_type
                        .call_site("next")
                        .unwrap_or_else(|| "next".to_string());
                    f.writeln(&format!(
                        "unsafe {{ {}::ffi::{}_{}(col.inner, {}) }};",
                        config.ffi_name, c_ffi_prefix, col.add_func.name, arg
                    ))?;
                    f.writeln("Ok(())")
                })?;
                f.writeln("})?;")
            })?;
            f.writeln("}")?;
            f.writeln("Ok(col)")
        })?;
        f.writeln("}")
    })?;
    f.writeln("}")?;

    f.newline()?;
    f.writeln("/// Destroy the native collection on drop")?;
    f.writeln(&format!("impl Drop for {collection_name} {{"))?;
    indented(f, |f| {
        f.writeln("fn drop(&mut self) {")?;
        indented(f, |f| {
            f.writeln(&format!(
                "unsafe {{ {}::ffi::{}_{}(self.inner) }}",
                config.ffi_name, c_ffi_prefix, col.delete_func.name
            ))
        })?;
        f.writeln("}")
    })?;
    f.writeln("}")
}

fn write_functions(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig,
    package: &str,
) -> FormattingResult<()> {
    fn skip(c: FunctionCategory) -> bool {
        match c {
            FunctionCategory::Native => false,
            // these all get used internally to the JNI and
            // don't need external wrappers accessed from Java
            FunctionCategory::CollectionCreate => true,
            FunctionCategory::CollectionDestroy => true,
            FunctionCategory::CollectionAdd => true,
            FunctionCategory::IteratorNext => true,
        }
    }

    for handle in lib.functions().filter(|f| !skip(f.category)) {
        write_native_method(f, package, handle)?;
        write_function(f, lib, config, handle)?;
    }
    Ok(())
}

/// export the function that implements a method of the library's `NativeFunctions` class
fn write_native_method(
    f: &mut dyn Printer,
    package: &str,
    handle: &Handle<Function<Validated>>,
) -> FormattingResult<()> {
    let mut types = TypeMap::new(package);
    let params = handle
        .arguments
        .iter()
        // positional, so that names can't collide with the macro's own identifiers
        .map(|param| types.add(&param.arg_type.sig_type()))
        .collect::<Vec<_>>()
        .join(", ");
    let returns = match handle.return_type.get_value() {
        None => "void".to_string(),
        Some(x) => types.add(&x.sig_type()),
    };

    f.newline()?;
    f.writeln("// the ABI check that `native_method!` emits calls `AtomicBool::fetch_update`")?;
    f.writeln("#[allow(deprecated)]")?;
    f.writeln("const _: jni::NativeMethod = jni::native_method! {")?;
    indented(f, |f| {
        f.writeln(&format!("java_type = \"{package}.NativeFunctions\","))?;
        types.write(f)?;
        f.writeln(&format!(
            "static fn {}({params}) -> {returns},",
            handle.name
        ))?;
        f.writeln(&format!("name = \"{}\",", handle.name))?;
        f.writeln(&format!(
            "export = \"Java_{}_NativeFunctions_{}\",",
            jni_mangle(package),
            jni_mangle(&handle.name),
        ))
    })?;
    f.writeln("};")
}

/// the implementation of a native method, which calls the native library
fn write_function(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig,
    handle: &Handle<Function<Validated>>,
) -> FormattingResult<()> {
    let args = handle
        .arguments
        .iter()
        .map(|param| {
            format!(
                ", {}: {}",
                param.name,
                local_type(param.arg_type.sig_type())
            )
        })
        .collect::<String>();
    let returns = match handle.return_type.get_value() {
        None => "()".to_string(),
        Some(x) => local_type(x.sig_type()),
    };

    f.newline()?;
    f.writeln(&format!(
        "fn {}<'local>(_env: &mut jni::Env<'local>, _class: jni::objects::JClass<'local>{}) -> jni::errors::Result<{}> {{",
        handle.name, args, returns
    ))?;
    indented(f, |f| {
        // Perform the primary conversion of the parameters if required
        for param in &handle.arguments {
            if let Some(converted) = param.arg_type.to_rust(&param.name) {
                f.writeln(&format!("let {} = {};", param.name, converted))?;
            }
        }

        let extra_param = match handle.get_signature_type() {
            SignatureType::ErrorWithReturn(_, _, _) => Some("_out.as_mut_ptr()".to_string()),
            _ => None,
        };

        // list of arguments in the invocation
        let args = handle
            .arguments
            .iter()
            .map(|param| {
                param
                    .arg_type
                    .call_site(&param.name)
                    .unwrap_or_else(|| param.name.to_string())
            })
            .chain(extra_param)
            .collect::<Vec<String>>()
            .join(", ");

        let invocation = format!(
            "unsafe {{ {}::ffi::{}_{}({}) }}",
            config.ffi_name, lib.settings.c_ffi_prefix, handle.name, args
        );

        let return_type = match handle.get_signature_type() {
            SignatureType::NoErrorNoReturn => {
                f.writeln(&format!("{invocation};"))?;
                None
            }
            SignatureType::NoErrorWithReturn(return_type, _) => {
                f.writeln(&format!("let _result = {invocation};"))?;
                Some(return_type)
            }
            SignatureType::ErrorNoReturn(error_type) => {
                f.writeln(&format!("let _result = {invocation};"))?;
                write_error_check(f, &error_type)?;
                None
            }
            SignatureType::ErrorWithReturn(error_type, return_type, _) => {
                f.writeln("let mut _out = std::mem::MaybeUninit::uninit();")?;
                f.writeln(&format!("let _result = {invocation};"))?;
                write_error_check(f, &error_type)?;
                f.writeln("let _result = unsafe { _out.assume_init() };")?;
                Some(return_type)
            }
        };

        match return_type {
            None => f.writeln("Ok(())"),
            Some(return_type) => {
                if let Some(conversion) = return_type.maybe_convert("_result") {
                    f.writeln(&format!("let _result = {conversion};"))?;
                }
                f.writeln("Ok(_result)")
            }
        }
    })?;
    f.writeln("}")
}

/// Rust type of a value in the native method's local reference frame
fn local_type(sig: SigType) -> String {
    match sig {
        SigType::Primitive(x) => format!("jni::sys::{x}"),
        x => format!("{}<'local>", x.rust_path()),
    }
}

/// throw the exception of a function's error type for a non-zero error code
fn write_error_check(
    f: &mut dyn Printer,
    error_type: &ErrorType<Validated>,
) -> FormattingResult<()> {
    f.writeln("if _result != 0 {")?;
    indented(f, |f| {
        f.writeln(&format!(
            "return crate::exceptions::{}::throw(_env, _result);",
            error_type.exception_name.camel_case()
        ))
    })?;
    f.writeln("}")
}

/// escape a Java package or method name for the short name of a native method's JNI symbol
fn jni_mangle(name: &str) -> String {
    let mut mangled = String::new();
    for c in name.chars() {
        match c {
            '.' => mangled.push('_'),
            '_' => mangled.push_str("_1"),
            ';' => mangled.push_str("_2"),
            '[' => mangled.push_str("_3"),
            c if c.is_ascii_alphanumeric() => mangled.push(c),
            c => {
                for unit in c.encode_utf16(&mut [0; 2]) {
                    mangled.push_str(&format!("_0{unit:04x}"));
                }
            }
        }
    }
    mangled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mangles_underscores_in_every_package_segment() {
        assert_eq!(jni_mangle("io.step_func.my_lib"), "io_step_1func_my_1lib");
    }

    #[test]
    fn mangles_non_ascii_characters_as_utf16() {
        assert_eq!(jni_mangle("caf\u{e9}.\u{1f600}"), "caf_000e9__0d83d_0de00");
    }
}
