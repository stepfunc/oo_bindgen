use crate::backend::*;
use crate::model::*;

use crate::backend::java::jni::binding::{Binding, Bindings};
use crate::backend::java::jni::conversion::*;

use std::path::Path;

mod binding;
mod classes;
mod conversion;
mod enums;
mod exceptions;
mod interface;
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

/// write source code that doesn't depend on the schema
fn copy(f: &mut dyn Printer, source: &str) -> FormattingResult<()> {
    for line in source.lines() {
        f.writeln(line)?;
    }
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

    module("java", &mut f, |f| copy(f, include_str!("copy/java.rs")))?;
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
        write_functions(f, lib, config, &package, &mut bindings)
    })?;
    module("collections", &mut f, |f| {
        for col in lib.collections() {
            write_collection_conversion(f, config, col)?;
        }
        Ok(())
    })?;
    module("iterators", &mut f, |f| {
        for iter in lib.iterators() {
            write_iterator_conversion(f, config, iter)?;
        }
        Ok(())
    })?;
    module("util", &mut f, |f| copy(f, include_str!("copy/util.rs")))?;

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
        "pub(crate) fn {}<'local>(_env: &mut jni::Env<'local>, _iter: {}) -> jni::errors::Result<crate::java::List<'local>> {{",
        iter.name(),
        iter.iter_class.get_rust_type(config.ffi_name)
    ))?;
    // list items are objects
    let converted = match &iter.item_type {
        IteratorItemType::Primitive(x) => x.convert_to_object("*_item"),
        IteratorItemType::Struct(x) => format!("{}::to_jni(_env, _item)?", x.sig_type().rust()),
    };
    indented(f, |f| {
        f.writeln(&format!(
            "crate::util::to_list(_env, _iter, {}::ffi::{}_{}, |_env, _item| Ok({converted}.into()))",
            config.ffi_name, iter.iter_class.settings.c_ffi_prefix, iter.next_function.name,
        ))
    })?;
    f.writeln("}")
}

/// build the native collection from a Java list
fn write_collection_conversion(
    f: &mut dyn Printer,
    config: &JniBindgenConfig,
    col: &Handle<Collection<Validated>>,
) -> FormattingResult<()> {
    let ffi = format!(
        "{}::ffi::{}",
        config.ffi_name, col.collection_class.settings.c_ffi_prefix
    );
    let create = if col.has_reserve {
        "WithReserve"
    } else {
        "Empty"
    };
    // list items are objects
    let (item_type, converted) = match &col.item_type {
        FunctionArgument::Basic(BasicType::Primitive(x)) => {
            (x.boxed_sig_type(), Some("_item.unbox(_env)?".to_string()))
        }
        x => (x.sig_type(), x.to_rust("_item")),
    };

    f.newline()?;
    f.writeln(&format!(
        "pub(crate) fn {}(_env: &mut jni::Env, _list: &crate::java::List) -> jni::errors::Result<crate::util::NativeCollection<{}::{}>> {{",
        col.collection_class.name,
        config.ffi_name,
        col.collection_class.name.camel_case()
    ))?;
    indented(f, |f| {
        f.writeln(&format!(
            "let _create = crate::util::Create::{create}({ffi}_{});",
            col.create_func.name
        ))?;
        f.writeln("crate::util::from_list(_env, _list, _create, |_env, _collection, _item| {")?;
        indented(f, |f| {
            f.writeln(&format!(
                "let _item = _env.cast_local::<{}>(_item)?;",
                item_type.rust_path()
            ))?;
            if let Some(converted) = converted {
                f.writeln(&format!("let _item = {converted};"))?;
            }
            let arg = col
                .item_type
                .call_site("_item")
                .unwrap_or_else(|| "_item".to_string());
            f.writeln(&format!(
                "unsafe {{ {ffi}_{}(_collection, {arg}) }};",
                col.add_func.name
            ))?;
            f.writeln("Ok(())")
        })?;
        f.writeln(&format!("}}, {ffi}_{})", col.delete_func.name))
    })?;
    f.writeln("}")
}

fn write_functions(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    // jni-rs #846: the ABI check of a native method calls `AtomicBool::fetch_update`, which is
    // deprecated, and an `allow` on the macro call doesn't reach it
    f.writeln("#![allow(deprecated)]")?;

    let mut binding = Binding::new(
        "functions",
        "NativeFunctions".to_string(),
        format!("{package}.NativeFunctions"),
        package,
    );
    for handle in lib.native_functions() {
        binding.static_native_method(
            &handle.name,
            handle
                .arguments
                .iter()
                .map(|param| param.arg_type.sig_type())
                .collect(),
            handle.return_type.get_value().map(|x| x.sig_type()),
            &format!(
                "Java_{}_NativeFunctions_{}",
                jni_mangle(package),
                jni_mangle(&handle.name)
            ),
            &format!("crate::functions::{}", handle.name),
        );
        write_function(f, lib, config, handle)?;
    }
    bindings.write(f, binding)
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
