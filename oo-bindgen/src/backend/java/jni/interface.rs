use crate::backend::java::jni::binding::{Binding, Bindings, Param};
use crate::backend::java::jni::conversion::*;
use crate::backend::java::jni::JniBindgenConfig;
use crate::backend::*;
use crate::model::*;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    let ctx_variable_name = lib.settings.interface.context_variable_name.clone();
    let destroy_func_name = lib.settings.interface.destroy_func_name.clone();

    for interface in lib.untyped_interfaces() {
        let interface_name = interface.name.camel_case();

        let mut binding = Binding::library(&interface.name, package);
        for callback in &interface.callbacks {
            binding.method(
                callback.name.as_ref(),
                &callback.name.mixed_case(),
                callback
                    .arguments
                    .iter()
                    .map(|arg| Param {
                        name: arg.name.as_ref(),
                        sig: arg.arg_type.sig_type(),
                    })
                    .collect(),
                callback.return_type.get_value().map(|x| x.sig_type()),
            );
        }
        bindings.write(f, "interfaces", binding)?;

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
                        "{destroy_func_name}: Some({}_{destroy_func_name}),",
                        interface.name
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
            write_callback(f, config, interface, cb, &ctx_variable_name)?;
        }

        f.newline()?;
        f.writeln(&format!(
            "extern \"C\" fn {}_{destroy_func_name}({ctx_variable_name}: *mut std::ffi::c_void) {{",
            interface.name
        ))?;
        indented(f, |f| {
            f.writeln(
                "// safety: the native library calls this once, with the context of the interface",
            )?;
            f.writeln(&format!(
                "unsafe {{ crate::util::drop_context::<{interface_name}>({ctx_variable_name}) }}"
            ))
        })?;
        f.writeln("}")?;
    }

    Ok(())
}

/// write the native function that calls a Java callback
fn write_callback(
    f: &mut dyn Printer,
    config: &JniBindgenConfig,
    interface: &Handle<Interface<Validated>>,
    cb: &CallbackFunction<Validated>,
    ctx_variable_name: &Name,
) -> FormattingResult<()> {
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
        f.writeln(&format!(
            "crate::util::call_java(\"{}.{}\", {}, |_env| {{",
            interface.name.camel_case(),
            cb.name.mixed_case(),
            fallback_value(&cb.fallback, config.ffi_name)
        ))?;
        indented(f, |f| {
            f.writeln("// safety: the native library passes the context of the interface")?;
            f.writeln(&format!(
                "let _this = unsafe {{ crate::util::context::<{}>({ctx_variable_name}) }};",
                interface.name.camel_case()
            ))?;
            for arg in &cb.arguments {
                if let Some(conversion) = arg.arg_type.maybe_convert(&arg.name) {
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
            let invocation = format!("_this.{}(_env{args})", cb.name);

            match cb.return_type.get_value() {
                None => f.writeln(&invocation),
                Some(return_type) => match return_type.to_rust("_result") {
                    None => f.writeln(&invocation),
                    Some(converted) => {
                        f.writeln(&format!("let _result = {invocation}?;"))?;
                        f.writeln(&format!("let _result = {converted};"))?;
                        let value = return_type
                            .call_site("_result")
                            .unwrap_or_else(|| "_result".to_string());
                        f.writeln(&format!("Ok({value})"))
                    }
                },
            }
        })?;
        f.writeln("})")
    })?;
    f.writeln("}")
}
