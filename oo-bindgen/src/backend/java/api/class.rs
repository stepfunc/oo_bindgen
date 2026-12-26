use super::doc::*;
use super::*;
use heck::ToUpperCamelCase;

pub(crate) fn generate(
    f: &mut dyn Printer,
    class: &Handle<Class<Validated>>,
) -> FormattingResult<()> {
    let classname = class.name().camel_case();

    // Documentation
    documentation(f, |f| javadoc_print(f, &class.doc))?;

    // Class definition
    f.writeln(&format!("public final class {classname}"))?;

    blocked(f, |f| {
        f.writeln("final private long self;")?;

        f.newline()?;

        // JNI wraps the instances that native code hands over with this constructor, and destroys
        // the instance itself if the constructor throws
        f.writeln(&format!("private {classname}(long self)"))?;
        blocked(f, |f| {
            f.writeln("this.self = self;")?;
            if class.destructor.is_some() {
                f.writeln(&format!("{REGISTER_CLEANUP};"))?;
            }
            Ok(())
        })?;

        f.newline()?;

        if let Some(constructor) = &class.constructor {
            generate_constructor(f, &classname, constructor, class.destructor.as_ref())?;
            f.newline()?;
        }

        if let Some(destructor) = &class.destructor {
            generate_cleanup(f, destructor)?;
            f.newline()?;
        }

        for method in &class.methods {
            generate_method(f, method)?;
            f.newline()?;
        }

        for method in &class.future_methods {
            generate_async_method(f, method)?;
            f.newline()?;
        }

        let mut adapted = std::collections::HashSet::new();
        for method in &class.future_methods {
            if adapted.insert(method.future.interface.name.clone()) {
                generate_future_adapter(f, method)?;
                f.newline()?;
            }
        }

        for method in &class.static_methods {
            generate_static_method(f, method)?;
            f.newline()?;
        }

        Ok(())
    })
}

pub(crate) fn generate_static(
    f: &mut dyn Printer,
    class: &Handle<StaticClass<Validated>>,
) -> FormattingResult<()> {
    let classname = class.name.camel_case();

    // Documentation
    documentation(f, |f| javadoc_print(f, &class.doc))?;

    // Class definition
    f.writeln(&format!("public final class {classname}"))?;

    blocked(f, |f| {
        // Private constructor to make it static
        f.writeln(&format!("private {classname}() {{ }}"))?;
        f.newline()?;

        for method in &class.static_methods {
            generate_static_method(f, method)?;
            f.newline()?;
        }

        Ok(())
    })
}

/// Register the destruction of the instance with the library's cleaner, as the last step that can
/// throw before the wrapper owns the instance
const REGISTER_CLEANUP: &str =
    "NativeFunctions.CLEANER.register(this, new OoBindgenCleanup(this.self))";

fn generate_constructor(
    f: &mut dyn Printer,
    classname: &str,
    constructor: &ClassConstructor<Validated>,
    destructor: Option<&ClassDestructor<Validated>>,
) -> FormattingResult<()> {
    documentation(f, |f| {
        // Print top-level documentation
        javadoc_print(f, &constructor.function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in constructor.function.arguments.iter() {
            f.writeln(&format!("@param {} ", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
        }

        // Print exception
        if let Some(error) = &constructor.function.error_type.get() {
            f.writeln(&format!(
                "@throws {} {}",
                error.exception_name.camel_case(),
                error.inner.name.camel_case()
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
                    param.arg_type.as_java_primitive(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    // the native function returns the address of the instance, which this constructor destroys if
    // it can't register the instance's cleanup
    blocked(f, |f| {
        call_native_function(f, &constructor.function, "this.self = ", false)?;
        if let Some(destructor) = destructor {
            f.writeln("try")?;
            blocked(f, |f| f.writeln(&format!("{REGISTER_CLEANUP};")))?;
            f.writeln("catch (Throwable ooBindgenException)")?;
            blocked(f, |f| {
                f.writeln(&format!(
                    "{NATIVE_FUNCTIONS_CLASSNAME}.Wrapped.{}(this.self);",
                    destructor.function.name
                ))?;
                f.writeln("throw ooBindgenException;")
            })?;
        }
        Ok(())
    })
}

/// The cleanup that destroys an instance once its wrapper is unreachable. It holds only the
/// address, so it doesn't keep the wrapper reachable.
fn generate_cleanup(
    f: &mut dyn Printer,
    destructor: &ClassDestructor<Validated>,
) -> FormattingResult<()> {
    f.writeln("private static final class OoBindgenCleanup implements Runnable")?;
    blocked(f, |f| {
        f.writeln("private final long self;")?;
        f.newline()?;
        f.writeln("OoBindgenCleanup(long self)")?;
        blocked(f, |f| f.writeln("this.self = self;"))?;
        f.newline()?;
        f.writeln("@Override")?;
        f.writeln("public void run()")?;
        blocked(f, |f| {
            f.writeln(&format!(
                "{NATIVE_FUNCTIONS_CLASSNAME}.Wrapped.{}(this.self);",
                destructor.function.name
            ))
        })
    })
}

fn generate_method(f: &mut dyn Printer, method: &Method<Validated>) -> FormattingResult<()> {
    documentation(f, |f| {
        // Print top-level documentation
        javadoc_print(f, &method.native_function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in method.native_function.arguments.iter().skip(1) {
            f.writeln(&format!("@param {} ", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
        }

        // Print return value
        if let Some(doc) = &method.native_function.return_type.get_doc() {
            f.writeln("@return ")?;
            docstring_print(f, doc)?;
        }

        // Print exception
        if let Some(error) = &method.native_function.error_type.get() {
            f.writeln(&format!(
                "@throws {} {}",
                error.exception_name.camel_case(),
                error.inner.name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!(
        "public {} {}(",
        method.native_function.return_type.as_java_primitive(),
        method.name.mixed_case()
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
                    param.arg_type.as_java_primitive(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    if let Some(error) = method.native_function.error_type.get() {
        if error.exception_type == ExceptionType::CheckedException {
            f.write(&format!(" throws {}", error.exception_name.camel_case()))?;
        }
    }

    blocked(f, |f| {
        call_native_function(f, &method.native_function, "return ", true)
    })
}

fn generate_static_method(
    f: &mut dyn Printer,
    method: &StaticMethod<Validated>,
) -> FormattingResult<()> {
    documentation(f, |f| {
        // Print top-level documentation
        javadoc_print(f, &method.native_function.doc)?;
        f.newline()?;

        // Print each parameter value
        for param in method.native_function.arguments.iter() {
            f.writeln(&format!("@param {} ", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
        }

        // Print return value
        if let Some(doc) = &method.native_function.return_type.get_doc() {
            f.writeln("@return ")?;
            docstring_print(f, doc)?;
        }

        // Print exception
        if let Some(error) = &method.native_function.error_type.get() {
            f.writeln(&format!(
                "@throws {} {}",
                error.exception_name.camel_case(),
                error.inner.name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!(
        "public static {} {}(",
        method.native_function.return_type.as_java_primitive(),
        method.name.mixed_case()
    ))?;
    f.write(
        &method
            .native_function
            .arguments
            .iter()
            .map(|param| {
                format!(
                    "{} {}",
                    param.arg_type.as_java_primitive(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    if let Some(error) = method.native_function.error_type.get() {
        if error.exception_type == ExceptionType::CheckedException {
            f.write(&format!(" throws {}", error.exception_name.camel_case()))?;
        }
    }

    blocked(f, |f| {
        call_native_function(f, &method.native_function, "return ", false)
    })
}

fn generate_async_method(
    f: &mut dyn Printer,
    method: &FutureMethod<Validated>,
) -> FormattingResult<()> {
    let value_type = method.future.value_type.as_java_object();
    let settings = method.future.interface.settings.clone();
    let interface_name = method.future.interface.name.camel_case();
    let callback_param_name = settings
        .future
        .async_method_callback_parameter_name
        .mixed_case();

    let future_type = format!("java.util.concurrent.CompletableFuture<{value_type}>");

    // Documentation
    documentation(f, |f| {
        // Print top-level documentation
        javadoc_print(f, &method.native_function.doc)?;
        f.newline()?;
        f.writeln("<p>")?;
        indented(f, |f| {
            f.writeln(&format!(
                "The returned future may fail exceptionally with {{@link {}}}. It completes on its default executor, normally the common pool. Cancelling or completing it doesn't stop the operation.",
                method
                    .future
                    .error_type
                    .exception_name
                    .to_upper_camel_case()
            ))
        })?;
        f.writeln("</p>")?;
        f.newline()?;

        // Print each parameter value
        for param in method.arguments_without_callback() {
            f.writeln(&format!("@param {} ", param.name.mixed_case()))?;
            docstring_print(f, &param.doc)?;
        }

        // Print return value
        f.writeln("@return {@link java.util.concurrent.CompletableFuture} containing: ")?;
        docstring_print(f, &method.future.value_type_doc)?;

        // Print exception
        if let Some(error) = &method.native_function.error_type.get() {
            f.writeln(&format!(
                "@throws {} {}",
                error.exception_name.camel_case(),
                error.inner.name.camel_case()
            ))?;
        }

        Ok(())
    })?;

    f.writeln(&format!(
        "public {future_type} {}(",
        method.name.mixed_case()
    ))?;
    f.write(
        &method
            .arguments_without_callback()
            .map(|param| {
                format!(
                    "{} {}",
                    param.arg_type.as_java_primitive(),
                    param.name.mixed_case()
                )
            })
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(")")?;

    if let Some(error) = method.native_function.error_type.get() {
        if error.exception_type == ExceptionType::CheckedException {
            f.write(&format!(" throws {}", error.exception_name.camel_case()))?;
        }
    }

    blocked(f, |f| {
        f.writeln(&format!("{future_type} _future = new {future_type}();"))?;
        f.writeln(&format!(
            "{interface_name} {callback_param_name} = {}(_future);",
            future_adapter_name(method)
        ))?;
        call_native_function(f, &method.native_function, "return ", true)?;
        f.writeln("return _future;")
    })
}

fn future_adapter_name(method: &FutureMethod<Validated>) -> String {
    format!("ooBindgen{}", method.future.interface.name.camel_case())
}

/// Completes a future from the callback of a native request. It's created in a static method, so
/// that a pending request doesn't keep the instance it was made on reachable.
///
/// The future completes on its default executor. Completing it on the thread of the callback would
/// run what the caller chained to it there, and block native code for as long as that takes.
fn generate_future_adapter(
    f: &mut dyn Printer,
    method: &FutureMethod<Validated>,
) -> FormattingResult<()> {
    let value_type = method.future.value_type.as_java_object();
    let settings = method.future.interface.settings.clone();
    let interface_name = method.future.interface.name.camel_case();
    let future_type = format!("java.util.concurrent.CompletableFuture<{value_type}>");

    f.writeln(&format!(
        "private static {interface_name} {}({future_type} _future)",
        future_adapter_name(method)
    ))?;
    blocked(f, |f| {
        f.writeln(&format!("return new {interface_name}() {{"))?;
        indented(f, |f| {
            f.writeln(&format!(
                "public void {}({} value)",
                settings.future.success_callback_method_name.mixed_case(),
                value_type
            ))?;
            blocked(f, |f| f.writeln("_future.completeAsync(() -> value);"))?;

            f.newline()?;
            f.writeln(&format!(
                "public void {}({} error)",
                settings.future.failure_callback_method_name.mixed_case(),
                method.future.error_type.inner.name.camel_case()
            ))?;
            blocked(f, |f| {
                f.writeln(&format!(
                    "_future.defaultExecutor().execute(() -> _future.completeExceptionally(new {}(error)));",
                    method.future.error_type.exception_name.camel_case()
                ))
            })?;

            Ok(())
        })?;
        f.writeln("};")
    })
}
