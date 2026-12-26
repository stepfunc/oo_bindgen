use crate::backend::dotnet::formatting::namespaced;
use crate::backend::dotnet::*;

pub(crate) fn generate_collection_helpers(
    f: &mut dyn Printer,
    coll: &Handle<Collection<Validated>>,
    lib: &Library,
) -> FormattingResult<()> {
    print_license(f, &lib.info.license_description)?;
    print_imports(f)?;
    f.newline()?;

    namespaced(f, &lib.settings.name, |f| {
        f.writeln(&format!(
            "internal static class {}Helpers",
            coll.name().camel_case()
        ))?;
        blocked(f, |f| {
            // ToNative function
            f.writeln(&format!(
                "internal static IntPtr ToNative(System.Collections.Generic.ICollection<{}> value)",
                coll.item_type.get_dotnet_type()
            ))?;
            blocked(f, |f| {
                if coll.has_reserve {
                    f.writeln(&format!(
                        "var builder = {}.{}((uint)value.Count);",
                        NATIVE_FUNCTIONS_CLASSNAME,
                        coll.create_func.name.camel_case()
                    ))?;
                } else {
                    f.writeln(&format!(
                        "var builder = {}.{}();",
                        NATIVE_FUNCTIONS_CLASSNAME,
                        coll.create_func.name.camel_case()
                    ))?;
                }

                // enumerating the application's collection can throw, as can converting an item
                f.writeln("try")?;
                blocked(f, |f| {
                    f.writeln("foreach (var item in value)")?;
                    blocked(f, |f| {
                        write_null_checks(f, &coll.item_type, "item", lib)?;

                        let conversion = coll
                            .item_type
                            .convert_to_native("item")
                            .unwrap_or_else(|| "item".to_string());
                        f.writeln(&format!("var convertedItem = {conversion};"))?;

                        f.writeln(&format!(
                            "{}.{}(builder, convertedItem);",
                            NATIVE_FUNCTIONS_CLASSNAME,
                            coll.add_func.name.camel_case()
                        ))?;

                        if let Some(cleanup) = &coll.item_type.cleanup_native("convertedItem") {
                            f.writeln(cleanup)?;
                        }

                        Ok(())
                    })?;

                    f.writeln("return builder;")
                })?;
                f.writeln("catch")?;
                blocked(f, |f| {
                    f.writeln("Cleanup(builder);")?;
                    f.writeln("throw;")
                })
            })?;

            // Cleanup function
            f.writeln("internal static void Cleanup(IntPtr value)")?;
            blocked(f, |f| {
                // zero if an earlier argument failed to convert
                f.writeln("if (value != IntPtr.Zero)")?;
                blocked(f, |f| {
                    f.writeln(&format!(
                        "{}.{}(value);",
                        NATIVE_FUNCTIONS_CLASSNAME,
                        coll.delete_func.name.camel_case()
                    ))
                })
            })?;

            Ok(())
        })
    })
}

pub(crate) fn generate_iterator_helpers(
    f: &mut dyn Printer,
    iter: &Handle<AbstractIterator<Validated>>,
    lib: &Library,
) -> FormattingResult<()> {
    print_license(f, &lib.info.license_description)?;
    print_imports(f)?;
    f.newline()?;

    namespaced(f, &lib.settings.name, |f| {
        f.writeln(&format!(
            "internal static class {}Helpers",
            iter.name().camel_case()
        ))?;
        blocked(f, |f| {
            let value_type = match &iter.item_type {
                IteratorItemType::Primitive(x) => x.get_dotnet_type(),
                IteratorItemType::Struct(x) => x.get_dotnet_type(),
            };

            // ToNative function
            f.writeln(&format!("internal static System.Collections.Generic.ICollection<{value_type}> FromNative(IntPtr value)"))?;
            blocked(f, |f| {
                let next_call = format!(
                    "{}.{}(value)",
                    NATIVE_FUNCTIONS_CLASSNAME,
                    iter.next_function.name.camel_case()
                );

                f.writeln(&format!(
                    "var builder = ImmutableArray.CreateBuilder<{value_type}>();"
                ))?;
                f.writeln(&format!(
                    "for (var itRawValue = {next_call}; itRawValue != IntPtr.Zero; itRawValue = {next_call})"
                ))?;
                blocked(f, |f| {
                    // convert the value
                    match &iter.item_type {
                        IteratorItemType::Primitive(x) => f.writeln(&format!(
                            "builder.Add({});",
                            PrimitiveRef::new(*x)
                                .convert_to_dotnet("itRawValue")
                                .unwrap()
                        )),
                        IteratorItemType::Struct(x) => {
                            let conversion = x
                                .declaration()
                                .convert_to_dotnet("itRawValue")
                                .unwrap_or_else(|| "itRawValue".to_string());
                            f.writeln(&format!("builder.Add({conversion});"))
                        }
                    }
                })?;
                f.writeln("return builder.ToImmutable();")
            })
        })
    })
}

/// Throw `ArgumentNullException` if a value to convert, or a reference inside it, is null
///
/// The exception takes its parameter name from the expression, such as `config.Password`.
fn write_null_checks(
    f: &mut dyn Printer,
    value_type: &FunctionArgument,
    name: &str,
    lib: &Library,
) -> FormattingResult<()> {
    for value in value_type.nullable_values(name, lib) {
        f.writeln(&format!(
            "global::System.ArgumentNullException.ThrowIfNull({value});"
        ))?;
    }
    Ok(())
}

/// Check the arguments for null, convert them, call the native function and convert its result
///
/// Every check comes before the first conversion, so a null argument never leaves anything
/// allocated.
pub(crate) fn call_native_function(
    f: &mut dyn Printer,
    method: &Function<Validated>,
    return_destination: &str,
    first_param_is_self: Option<String>,
    is_constructor: bool,
    lib: &Library,
) -> FormattingResult<()> {
    // `this` is never null
    let num_self = usize::from(first_param_is_self.is_some());
    for param in method.arguments.iter().skip(num_self) {
        write_null_checks(f, &param.arg_type, &param.name.mixed_case(), lib)?;
    }

    let has_cleanup = method
        .arguments
        .iter()
        .any(|param| param.arg_type.cleanup_native("temp").is_some());

    if !has_cleanup {
        write_conversions(f, method, first_param_is_self)?;
        return write_native_call(f, method, return_destination, is_constructor);
    }

    // What needs cleanup starts out empty, which its cleanup accepts, so that a conversion that
    // throws still frees the ones before it
    for param in &method.arguments {
        if param.arg_type.cleanup_native("temp").is_some() {
            f.writeln(&format!(
                "{} _{} = default;",
                param.arg_type.get_native_type(),
                param.name.mixed_case()
            ))?;
        }
    }

    f.writeln("try")?;
    blocked(f, |f| {
        write_conversions(f, method, first_param_is_self)?;
        write_native_call(f, method, return_destination, is_constructor)
    })?;
    f.writeln("finally")?;
    blocked(f, |f| {
        for param in &method.arguments {
            if let Some(cleanup) = param
                .arg_type
                .cleanup_native(&format!("_{}", param.name.mixed_case()))
            {
                f.writeln(&cleanup)?;
            }
        }
        Ok(())
    })
}

/// Convert each argument to native, assigning the ones that need cleanup to the variables that
/// `call_native_function` declares for them
fn write_conversions(
    f: &mut dyn Printer,
    method: &Function<Validated>,
    first_param_is_self: Option<String>,
) -> FormattingResult<()> {
    let mut arguments: Vec<_> = method.arguments.iter().enumerate().collect();
    arguments.sort_by_key(|(_, param)| param.arg_type.conversion_order());
    for (idx, param) in arguments {
        let mut param_name = param.name.mixed_case();
        if idx == 0 {
            if let Some(first_param) = first_param_is_self.clone() {
                param_name = first_param;
            }
        }

        let conversion = param
            .arg_type
            .convert_to_native(&param_name)
            .unwrap_or(param_name);
        let declaration = match param.arg_type.cleanup_native("temp") {
            Some(_) => "",
            None => "var ",
        };
        f.writeln(&format!(
            "{declaration}_{} = {conversion};",
            param.name.mixed_case()
        ))?;
    }

    Ok(())
}

/// Call the native function with the converted arguments, and convert its result
fn write_native_call(
    f: &mut dyn Printer,
    method: &Function<Validated>,
    return_destination: &str,
    is_constructor: bool,
) -> FormattingResult<()> {
    // Call the native function
    f.newline()?;
    if !method.return_type.is_none() {
        f.write(&format!(
            "var _result = {}.{}(",
            NATIVE_FUNCTIONS_CLASSNAME,
            method.name.camel_case()
        ))?;
    } else {
        f.write(&format!(
            "{}.{}(",
            NATIVE_FUNCTIONS_CLASSNAME,
            method.name.camel_case()
        ))?;
    }

    f.write(
        &method
            .arguments
            .iter()
            .map(|param| format!("_{}", param.name.mixed_case()))
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(");")?;

    // Convert the result (if required)
    let return_name = if let Some(return_type) = &method.return_type.get_value() {
        let mut return_name = "_result";
        if let Some(conversion) = return_type.convert_to_dotnet("_result") {
            if !is_constructor {
                f.writeln(&format!("var __result = {conversion};"))?;
                return_name = "__result";
            }
        }

        return_name
    } else {
        ""
    };

    // A borrowed result is copied above, after P/Invoke has released its references, so each
    // class argument stays alive until the copy is done
    for param in method.arguments.iter() {
        if matches!(&param.arg_type, FunctionArgument::ClassRef(x) if has_native_handle(x)) {
            // qualified, so a schema type named `g_c` can't shadow it
            f.writeln(&format!(
                "global::System.GC.KeepAlive(_{});",
                param.name.mixed_case()
            ))?;
        }
    }

    // Return (if required)
    if !method.return_type.is_none() {
        f.writeln(&format!("{return_destination}{return_name};"))?;
    }

    Ok(())
}

pub(crate) fn call_dotnet_function(
    f: &mut dyn Printer,
    method: &CallbackFunction<Validated>,
    return_destination: &str,
) -> FormattingResult<()> {
    // Adopt owned class arguments before converting the others, so their handles free them if a
    // later conversion throws. Class pointers inside struct or iterator arguments aren't covered
    let (classes, others): (Vec<_>, Vec<_>) = method
        .arguments
        .iter()
        .partition(|arg| matches!(arg.arg_type, CallbackArgument::Class(_)));
    for arg in classes.into_iter().chain(others) {
        let conversion = arg
            .arg_type
            .convert_to_dotnet(&arg.name.mixed_case())
            .unwrap_or_else(|| arg.name.mixed_case());
        f.writeln(&format!("var _{} = {};", arg.name.mixed_case(), conversion))?;
    }

    // Call the .NET function
    f.newline()?;
    let method_name = method.name.camel_case();
    if let Some(return_type) = &method.return_type.get_value() {
        if return_type.convert_to_native("_result").is_some() {
            f.write(&format!("var _result = _impl.{method_name}("))?;
        } else {
            f.write(&format!("{return_destination}_impl.{method_name}("))?;
        }
    } else {
        f.write(&format!("_impl.{method_name}("))?;
    }

    f.write(
        &method
            .arguments
            .iter()
            .map(|arg| format!("_{}", arg.name.mixed_case()))
            .collect::<Vec<String>>()
            .join(", "),
    )?;
    f.write(");")?;

    // Convert the result (if required)
    if let Some(return_type) = &method.return_type.get_value() {
        if let Some(conversion) = return_type.convert_to_native("_result") {
            f.writeln(&format!("{return_destination}{conversion};"))?;
        }
    }

    Ok(())
}
