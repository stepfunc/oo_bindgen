use crate::backend::java::jni::binding::{Binding, Bindings};
use crate::backend::java::jni::conversion::*;
use crate::backend::java::jni::JniBindgenConfig;
use crate::backend::*;
use crate::model::*;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig<'_>,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    let ctx_variable_name = lib.settings.interface.context_variable_name.clone();
    let destroy_func_name = lib.settings.interface.destroy_func_name.clone();
    // the destructor of each class, which a callback that receives an instance must call if no
    // wrapper adopts it
    let destructors: std::collections::HashMap<Name, String> = lib
        .classes()
        .filter_map(|class| {
            let destructor = class.destructor.as_ref()?;
            Some((
                class.name().clone(),
                format!(
                    "{}::ffi::{}_{}",
                    config.ffi_name, lib.settings.c_ffi_prefix, destructor.function.name
                ),
            ))
        })
        .collect();

    for interface in lib.untyped_interfaces() {
        let interface_name = interface.name.camel_case();

        let mut binding = Binding::library("interfaces", &interface.name, package);
        for callback in &interface.callbacks {
            binding.method(
                &callback_method(callback),
                &callback.name.mixed_case(),
                callback
                    .arguments
                    .iter()
                    .map(|arg| arg.arg_type.sig_type())
                    .collect(),
                callback.return_type.get_value().map(|x| x.sig_type()),
            );
        }
        bindings.write(f, binding)?;

        let rust_struct_name = format!("{}::ffi::{}", config.ffi_name, interface_name);
        f.newline()?;
        f.writeln(&format!("impl {interface_name}<'_> {{"))?;
        indented(f, |f| {
            f.writeln(&format!("pub(crate) fn to_rust(&self, _env: &jni::Env) -> jni::errors::Result<{rust_struct_name}> {{"))?;
            indented(f, |f| {
                f.writeln(&format!("Ok({rust_struct_name} {{"))?;
                indented(f, |f| {
                    for cb in &interface.callbacks {
                        f.writeln(&format!(
                            "{}: Some({}_{}),",
                            cb.name, interface.name, cb.name
                        ))?;
                    }
                    f.writeln(&format!(
                        "{destroy_func_name}: Some(crate::util::drop_context),"
                    ))?;
                    f.writeln(&format!(
                        "{ctx_variable_name}: crate::util::new_context(_env, self)?,"
                    ))
                })?;
                f.writeln("})")
            })?;
            f.writeln("}")
        })?;
        f.writeln("}")?;

        for cb in &interface.callbacks {
            write_callback(f, config, interface, cb, &ctx_variable_name, &destructors)?;
        }
    }

    Ok(())
}

/// write the native function that calls a Java callback
fn write_callback(
    f: &mut dyn Printer,
    config: &JniBindgenConfig<'_>,
    interface: &Handle<Interface<Validated>>,
    cb: &CallbackFunction<Validated>,
    ctx_variable_name: &Name,
    destructors: &std::collections::HashMap<Name, String>,
) -> FormattingResult<()> {
    // instances handed over to the callback, with their destructors
    let owned: Vec<(&Name, &ClassDeclarationHandle, &String)> = cb
        .arguments
        .iter()
        .filter_map(|arg| match &arg.arg_type {
            CallbackArgument::Class(class) => {
                Some((&arg.name, class, destructors.get(&class.name)?))
            }
            CallbackArgument::Basic(_)
            | CallbackArgument::String(_)
            | CallbackArgument::Iterator(_)
            | CallbackArgument::Struct(_) => None,
        })
        .collect();

    let params = cb
        .arguments
        .iter()
        .map(|arg| {
            format!(
                "{}: {}",
                arg.name,
                arg.arg_type.get_rust_type(config.ffi_name)
            )
        })
        .chain(std::iter::once(format!(
            "{ctx_variable_name}: *mut std::ffi::c_void"
        )))
        .collect::<Vec<_>>()
        .join(", ");

    f.newline()?;
    let returns = match cb.return_type.get_value() {
        None => String::new(),
        Some(x) => format!(" -> {}", x.get_rust_type(config.ffi_name)),
    };
    f.writeln(&format!(
        "extern \"C\" fn {}_{}({params}){returns} {{",
        interface.name, cb.name,
    ))?;
    indented(f, |f| {
        // owned before anything can fail, so that an instance is destroyed if it isn't delivered
        for (name, _, destroy) in &owned {
            f.writeln(&format!(
                "let {name} = crate::util::Owned::new({name}, {destroy});"
            ))?;
        }
        f.writeln(&format!(
            "crate::util::call_java::<{}, _>(\"{}.{}\", {ctx_variable_name}, {}, |_env, _this| {{",
            interface.name.camel_case(),
            interface.name.camel_case(),
            cb.name.mixed_case(),
            fallback_value(&cb.fallback, config.ffi_name)?
        ))?;
        indented(f, |f| {
            for arg in &cb.arguments {
                if let Some((_, class, _)) = owned.iter().find(|(name, _, _)| **name == arg.name) {
                    f.writeln(&format!(
                        "let {} = {}.adopt(|x| {}::new(_env, x))?;",
                        arg.name,
                        arg.name,
                        class.sig_type().rust()
                    ))?;
                } else if let Some(conversion) = arg.arg_type.maybe_convert(&arg.name) {
                    f.writeln(&format!("let {} = {conversion};", arg.name))?;
                }
            }
            let args = cb
                .arguments
                .iter()
                .map(|arg| {
                    if arg.arg_type.sig_type().is_primitive() {
                        format!(", {}", arg.name)
                    } else {
                        format!(", &{}", arg.name)
                    }
                })
                .collect::<String>();
            let invocation = format!("_this.{}(_env{args})", callback_method(cb));
            // the invocation returns the Rust type unless the result needs converting
            let converted = cb.return_type.get_value().and_then(|x| {
                let converted = x.to_rust(&format!("{invocation}?"))?;
                Some(x.call_site(&converted))
            });
            match converted {
                None => f.writeln(&invocation),
                Some(x) => match x.strip_suffix('?') {
                    Some(result) => f.writeln(result),
                    None => f.writeln(&format!("Ok({x})")),
                },
            }
        })?;
        f.writeln("})")
    })?;
    f.writeln("}")
}

/// Rust name of the binding's method that calls a callback, prefixed so that it can't collide with
/// the helpers that the generator adds to bindings or the methods that `bind_java_type!` generates
fn callback_method(cb: &CallbackFunction<Validated>) -> String {
    format!("call_{}", cb.name)
}
