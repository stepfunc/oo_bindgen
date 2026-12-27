use crate::backend::*;
use crate::model::*;

use crate::backend::java::jni::binding::{Binding, Bindings};
use crate::backend::java::jni::conversion::*;
use crate::backend::java::{Lifecycle, Raw};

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
pub fn generate_jni(
    path: &Path,
    lib: &Library,
    config: &JniBindgenConfig<'_>,
) -> FormattingResult<()> {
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
    )?;
    f.finish()
}

/// convert a native iterator into a Java list
fn write_iterator_conversion(
    f: &mut dyn Printer,
    config: &JniBindgenConfig<'_>,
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
    config: &JniBindgenConfig<'_>,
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
        x @ (FunctionArgument::Basic(BasicType::Duration(_) | BasicType::Enum(_))
        | FunctionArgument::String(_)
        | FunctionArgument::Collection(_)
        | FunctionArgument::Struct(_)
        | FunctionArgument::StructRef(_)
        | FunctionArgument::ClassRef(_)
        | FunctionArgument::Interface(_)) => (x.sig_type(), x.to_rust("_item")),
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
            let arg = col.item_type.call_site("_item");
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
    config: &JniBindgenConfig<'_>,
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
    let lifecycle = Lifecycle::new(lib);
    for handle in lib.native_functions() {
        let raw = lifecycle.raw(handle);
        binding.static_native_method(
            &handle.name,
            handle
                .arguments
                .iter()
                .map(|param| match raw {
                    Raw::Destructor => SigType::Primitive("jlong"),
                    Raw::No | Raw::Constructor => param.arg_type.sig_type(),
                })
                .collect(),
            handle.return_type.get_value().map(|x| match raw {
                Raw::Constructor => SigType::Primitive("jlong"),
                Raw::No | Raw::Destructor => x.sig_type(),
            }),
            &format!("crate::functions::{}", handle.name),
        );
        write_function(f, lib, config, handle, raw)?;
    }
    bindings.write(f, binding)
}

/// the implementation of a native method, which calls the native library
fn write_function(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig<'_>,
    handle: &Handle<Function<Validated>>,
    raw: Raw,
) -> FormattingResult<()> {
    let error_type = handle.error_type.get();
    let return_type = handle.return_type.get_value();

    let params = handle
        .arguments
        .iter()
        .map(|param| {
            let local = match raw {
                Raw::Destructor => "jni::sys::jlong".to_string(),
                Raw::No | Raw::Constructor => local_type(param.arg_type.sig_type()),
            };
            format!(", {}: {local}", param.name)
        })
        .collect::<String>();
    let returns = match return_type {
        None => "()".to_string(),
        Some(_) if raw == Raw::Constructor => "jni::sys::jlong".to_string(),
        Some(x) => local_type(x.sig_type()),
    };

    f.newline()?;
    f.writeln(&format!(
        "fn {}<'local>(_env: &mut jni::Env<'local>, _class: jni::objects::JClass<'local>{params}) -> jni::errors::Result<{returns}> {{",
        handle.name
    ))?;
    indented(f, |f| {
        for param in &handle.arguments {
            let converted = match raw {
                Raw::Destructor => Some(format!("{} as *mut _", param.name)),
                Raw::No | Raw::Constructor => param.arg_type.to_rust(&param.name),
            };
            if let Some(converted) = converted {
                f.writeln(&format!("let {} = {};", param.name, converted))?;
            }
        }

        // with an error, the native function returns the error code and writes the value to `_out`
        let out = error_type.is_some() && return_type.is_some();
        let args = handle
            .arguments
            .iter()
            .map(|param| param.arg_type.call_site(&param.name))
            .chain(out.then(|| "_out.as_mut_ptr()".to_string()))
            .collect::<Vec<String>>()
            .join(", ");
        let invocation = format!(
            "unsafe {{ {}::ffi::{}_{}({args}) }}",
            config.ffi_name, lib.settings.c_ffi_prefix, handle.name
        );

        if out {
            f.writeln("let mut _out = std::mem::MaybeUninit::uninit();")?;
        }
        let value = match error_type {
            None => invocation,
            Some(error_type) => {
                f.writeln(&format!("let _error = {invocation};"))?;
                f.writeln("if _error != 0 {")?;
                indented(f, |f| {
                    f.writeln(&format!(
                        "return crate::exceptions::{}::throw(_env, _error);",
                        error_type.exception_name.camel_case()
                    ))
                })?;
                f.writeln("}")?;
                "unsafe { _out.assume_init() }".to_string()
            }
        };

        let converted = return_type.map(|x| match raw {
            Raw::Constructor => Some("_result as jni::sys::jlong".to_string()),
            Raw::No | Raw::Destructor => x.maybe_convert("_result"),
        });
        match converted {
            None if error_type.is_some() => f.writeln("Ok(())"),
            None => {
                f.writeln(&format!("{value};"))?;
                f.writeln("Ok(())")
            }
            Some(converted) => match converted {
                None => f.writeln(&format!("Ok({value})")),
                Some(converted) => {
                    f.writeln(&format!("let _result = {value};"))?;
                    match converted.strip_suffix('?') {
                        Some(converted) => f.writeln(converted),
                        None => f.writeln(&format!("Ok({converted})")),
                    }
                }
            },
        }
    })?;
    f.writeln("}")
}

/// Rust type of a value in the native method's local reference frame
fn local_type(sig: SigType) -> String {
    match sig {
        SigType::Primitive(x) => format!("jni::sys::{x}"),
        x @ (SigType::Builtin(_) | SigType::Java { .. } | SigType::Library { .. }) => {
            format!("{}<'local>", x.rust_path())
        }
    }
}

#[cfg(test)]
mod tests {
    /// the generated bindings are primed by construction, but the copied ones are listed by hand
    #[test]
    fn primes_every_binding_of_the_copied_java_module() {
        let source = include_str!("copy/java.rs");
        let mut bound: Vec<&str> = source
            .split("jni::bind_java_type! {")
            .skip(1)
            .filter_map(|x| x.trim_start().strip_prefix("pub(crate) "))
            .filter_map(|x| x.split_whitespace().next())
            .collect();
        let mut primed: Vec<&str> = source
            .lines()
            .filter_map(|x| x.trim().strip_suffix("API::get(env, context)?;"))
            .collect();
        bound.sort_unstable();
        primed.sort_unstable();
        assert!(!bound.is_empty());
        assert_eq!(bound, primed);
    }
}
