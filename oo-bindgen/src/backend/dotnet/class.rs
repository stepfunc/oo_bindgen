use super::helpers::call_native_function;
use super::*;
use heck::ToUpperCamelCase;

pub(crate) fn generate(
    f: &mut dyn Printer,
    class: &Handle<Class<Validated>>,
    lib: &Library,
) -> FormattingResult<()> {
    let classname = class.name().camel_case();

    print_license(f, &lib.info.license_description)?;
    print_imports(f)?;
    f.newline()?;

    namespaced(f, &lib.settings.name, |f| {
        documentation(f, |f| {
            // Print top-level documentation
            xmldoc_print(f, &class.doc)
        })?;

        f.writeln(&format!("public sealed class {classname}"))?;

        blocked(f, |f| {
            f.writeln("internal readonly OoBindgenHandle self;")?;
            f.newline()?;

            f.writeln(&format!("internal {classname}(OoBindgenHandle self)"))?;
            blocked(f, |f| f.writeln("this.self = self;"))?;
            f.newline()?;

            // adopting the pointer first means the handle frees it even if creating the wrapper fails
            f.writeln(&format!(
                "internal static {classname} FromNative(IntPtr self)"
            ))?;
            blocked(f, |f| {
                f.writeln("return FromNative(new OoBindgenHandle(self));")
            })?;
            f.newline()?;

            f.writeln(&format!(
                "internal static {classname} FromNative(OoBindgenHandle self)"
            ))?;
            blocked(f, |f| f.writeln(&format!("return new {classname}(self);")))?;
            f.newline()?;

            generate_native_handle(f, class.destructor.as_ref())?;
            f.newline()?;

            if let Some(constructor) = &class.constructor {
                generate_constructor(f, &classname, constructor, lib)?;
                f.newline()?;
            }

            for method in &class.methods {
                generate_method(f, method, lib)?;
                f.newline()?;
            }

            for method in &class.future_methods {
                generate_async_method(f, method, lib)?;
                f.newline()?;
            }

            for method in &class.static_methods {
                generate_static_method(f, method, lib)?;
                f.newline()?;
            }

            Ok(())
        })
    })
}

pub(crate) fn generate_static(
    f: &mut dyn Printer,
    class: &Handle<StaticClass<Validated>>,
    lib: &Library,
) -> FormattingResult<()> {
    let classname = class.name.camel_case();

    print_license(f, &lib.info.license_description)?;
    print_imports(f)?;
    f.newline()?;

    namespaced(f, &lib.settings.name, |f| {
        documentation(f, |f| {
            // Print top-level documentation
            xmldoc_print(f, &class.doc)
        })?;

        f.writeln(&format!("public static class {classname}"))?;

        blocked(f, |f| {
            for method in &class.static_methods {
                generate_static_method(f, method, lib)?;
                f.newline()?;
            }

            Ok(())
        })
    })
}

fn generate_constructor(
    f: &mut dyn Printer,
    classname: &str,
    constructor: &ClassConstructor<Validated>,
    lib: &Library,
) -> FormattingResult<()> {
    documentation(f, |f| {
        // Print top-level documentation
        xmldoc_print(f, &constructor.function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in &constructor.function.arguments {
            f.writeln(&format!("<param name=\"{}\">", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
            f.write("</param>")?;
        }

        // Print exception
        if let Some(error) = &constructor.function.error_type.get() {
            f.writeln(&format!(
                "<exception cref=\"{}\"></exception>",
                error.exception_name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!("public {classname}("))?;
    f.write(
        &constructor
            .function
            .arguments
            .iter()
            .map(|param| {
                format!(
                    "{} {}",
                    param.arg_type.get_dotnet_type(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    blocked(f, |f| {
        call_native_function(f, &constructor.function, "this.self = ", None, true, lib)
    })
}

/// The handle P/Invoke marshals for this class. The marshaller holds a reference to it for the
/// length of each call, and the runtime releases it once, after any ordinary finalizer, by calling
/// the destructor. A class without one, such as a pointer borrowed for the length of a callback,
/// doesn't own its pointer, so it registers no finalizer at all.
fn generate_native_handle(
    f: &mut dyn Printer,
    destructor: Option<&ClassDestructor<Validated>>,
) -> FormattingResult<()> {
    // no schema name can contain "oo_bindgen", and the base type is qualified so a schema class
    // named `safe_handle` can't shadow it
    f.writeln(
        "internal sealed class OoBindgenHandle : global::System.Runtime.InteropServices.SafeHandle",
    )?;
    let owns_handle = destructor.is_some();
    blocked(f, |f| {
        // the marshaller creates the handle for a returned pointer through this constructor
        f.writeln(&format!(
            "public OoBindgenHandle() : base(global::System.IntPtr.Zero, {owns_handle}) {{}}"
        ))?;
        f.newline()?;
        f.writeln(&format!(
            "internal OoBindgenHandle(IntPtr self) : base(IntPtr.Zero, {owns_handle})"
        ))?;
        blocked(f, |f| f.writeln("SetHandle(self);"))?;
        f.newline()?;
        f.writeln("public override bool IsInvalid => handle == IntPtr.Zero;")?;
        f.newline()?;
        f.writeln("protected override bool ReleaseHandle()")?;
        blocked(f, |f| {
            if let Some(destructor) = destructor {
                f.writeln(&format!(
                    "{}.{}(handle);",
                    NATIVE_FUNCTIONS_CLASSNAME,
                    destructor.function.name.camel_case()
                ))?;
            }
            f.writeln("return true;")
        })
    })
}

fn generate_method(
    f: &mut dyn Printer,
    method: &Method<Validated>,
    lib: &Library,
) -> FormattingResult<()> {
    documentation(f, |f| {
        // Print top-level documentation
        xmldoc_print(f, &method.native_function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in method.native_function.arguments.iter().skip(1) {
            f.writeln(&format!("<param name=\"{}\">", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
            f.write("</param>")?;
        }

        // Print return value
        if let Some(doc) = &method.native_function.return_type.get_doc() {
            f.writeln("<returns>")?;
            docstring_print(f, doc)?;
            f.write("</returns>")?;
        }

        // Print exception
        if let Some(error) = &method.native_function.error_type.get() {
            f.writeln(&format!(
                "<exception cref=\"{}\"></exception>",
                error.exception_name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!(
        "public {} {}(",
        method.native_function.return_type.get_dotnet_type(),
        method.name.camel_case()
    ))?;
    f.write(
        &method
            .native_function
            .arguments
            .iter()
            .skip(1)
            .map(|param| {
                format!(
                    "{} {}",
                    param.arg_type.get_dotnet_type(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    blocked(f, |f| {
        call_native_function(
            f,
            &method.native_function,
            "return ",
            Some("this".to_string()),
            false,
            lib,
        )
    })
}

fn generate_static_method(
    f: &mut dyn Printer,
    method: &StaticMethod<Validated>,
    lib: &Library,
) -> FormattingResult<()> {
    documentation(f, |f| {
        // Print top-level documentation
        xmldoc_print(f, &method.native_function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in &method.native_function.arguments {
            f.writeln(&format!("<param name=\"{}\">", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
            f.write("</param>")?;
        }

        // Print return value
        if let Some(doc) = &method.native_function.return_type.get_doc() {
            f.writeln("<returns>")?;
            docstring_print(f, doc)?;
            f.write("</returns>")?;
        }

        // Print exception
        if let Some(error) = &method.native_function.error_type.get() {
            f.writeln(&format!(
                "<exception cref=\"{}\"></exception>",
                error.exception_name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!(
        "public static {} {}(",
        method.native_function.return_type.get_dotnet_type(),
        method.name.camel_case()
    ))?;
    f.write(
        &method
            .native_function
            .arguments
            .iter()
            .map(|param| {
                format!(
                    "{} {}",
                    param.arg_type.get_dotnet_type(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    blocked(f, |f| {
        call_native_function(f, &method.native_function, "return ", None, false, lib)
    })
}

fn generate_async_method(
    f: &mut dyn Printer,
    method: &FutureMethod<Validated>,
    lib: &Library,
) -> FormattingResult<()> {
    let callback_success_type = method.future.value_type.get_dotnet_type();

    // Documentation
    documentation(f, |f| {
        // Print top-level documentation
        xmldoc_print(f, &method.native_function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in method.arguments_without_callback() {
            f.writeln(&format!("<param name=\"{}\">", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
            f.write("</param>")?;
        }

        // Print return value
        f.writeln("<returns>")?;
        indented(f, |f| {
            f.writeln("<see cref=\"System.Threading.Tasks.Task\"/> containing: ")?;
            docstring_print(f, &method.future.value_type_doc)?;
            f.writeln("<para>")?;
            indented(f, |f| {
                f.writeln(&format!(
                    "The returned Task may fail exceptionally with <see cref=\"{}\" />",
                    method
                        .future
                        .error_type
                        .exception_name
                        .to_upper_camel_case()
                ))
            })?;
            f.writeln("</para>")
        })?;
        f.writeln("</returns>")?;

        // Print exception
        if let Some(error) = &method.native_function.error_type.get() {
            f.writeln(&format!(
                "<exception cref=\"{}\"></exception>",
                error.exception_name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!(
        "public Task<{}> {}(",
        callback_success_type,
        method.name.camel_case()
    ))?;
    f.write(
        &method
            .arguments_without_callback()
            .map(|param| {
                format!(
                    "{} {}",
                    param.arg_type.get_dotnet_type(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    let tcs_var_name = "_oo_bindgen_tcs";

    blocked(f, |f| {
        f.writeln(&format!(
            "var {tcs_var_name} = new TaskCompletionSource<{callback_success_type}>();"
        ))?;
        f.writeln(&format!(
            "var callback = new {}({});",
            method.future.interface.name.camel_case(),
            tcs_var_name
        ))?;
        call_native_function(
            f,
            &method.native_function,
            "return ",
            Some("this".to_string()),
            false,
            lib,
        )?;
        f.writeln(&format!("return {tcs_var_name}.Task;"))
    })
}
