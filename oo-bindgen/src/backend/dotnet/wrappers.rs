use crate::backend::dotnet::*;

pub(crate) fn generate_native_functions_class(
    f: &mut dyn Printer,
    lib: &Library,
    config: &DotnetBindgenConfig,
) -> FormattingResult<()> {
    print_license(f, &lib.info.license_description)?;
    print_imports(f)?;
    f.newline()?;

    // Doxygen main page, in a block comment because C# only attaches `///` comments to declarations
    f.writeln("/*!")?;
    f.writeln("@mainpage")?;
    f.newline()?;
    f.writeln(&escape_comment(&lib.info.description))?;
    f.newline()?;
    f.writeln(&format!(
        "For complete documentation, see @ref {} namespace",
        lib.settings.name
    ))?;
    f.newline()?;
    f.writeln("@section license License")?;
    f.newline()?;
    for line in &lib.info.license_description {
        f.writeln(&escape_comment(line))?;
    }
    f.writeln("*/")?;
    f.newline()?;

    let destructors = destructor_names(lib);

    // every native call is a source-generated P/Invoke, so the library works with trimming and NativeAOT
    f.writeln("[assembly: global::System.Runtime.CompilerServices.DisableRuntimeMarshalling]")?;
    f.newline()?;

    namespaced(f, &lib.settings.name, |f| {
        f.writeln(&format!(
            "internal static partial class {NATIVE_FUNCTIONS_CLASSNAME}"
        ))?;
        blocked(f, |f| {
            f.writeln(&format!("const string VERSION = \"{}\";", lib.version))?;

            // Static constructor used to verify the version
            f.writeln(&format!("static {NATIVE_FUNCTIONS_CLASSNAME}()"))?;
            blocked(f, |f| {
                f.writeln("var loadedVersion = Helpers.RustString.FromNative(Version());")?;
                f.writeln("if (loadedVersion != VERSION)")?;
                blocked(f, |f| {
                    f.writeln(&format!("throw new Exception(\"{} module version mismatch. Expected \" + VERSION + \" but loaded \" + loadedVersion);", lib.settings.name))
                })
            })?;

            for func in lib.functions() {
                f.newline()?;
                let native = NativeFunction::new(func, &destructors);
                match func.error_type.get() {
                    None => native.write_import(
                        f,
                        &lib.settings.c_ffi_prefix,
                        config,
                        "internal",
                        &func.name.camel_case(),
                    )?,
                    Some(err) => {
                        let import_name = format!("OoBindgen{}", func.name.camel_case());
                        native.write_import(
                            f,
                            &lib.settings.c_ffi_prefix,
                            config,
                            "private",
                            &import_name,
                        )?;
                        f.newline()?;
                        native.write_error_check(f, err, &import_name)?;
                    }
                }
            }

            Ok(())
        })
    })
}

/// text inside a block comment, which `*/` would end
fn escape_comment(text: &str) -> String {
    text.replace("*/", "*\\/")
}

/// A class's `ReleaseHandle` passes its raw pointer to the destructor: the handle can't be marshalled
/// while it is being released
fn destructor_names(lib: &Library) -> std::collections::HashSet<Name> {
    lib.classes()
        .filter_map(|class| class.destructor.as_ref())
        .map(|destructor| destructor.function.name.clone())
        .collect()
}

/// A native function as C# declares it
struct NativeFunction<'a> {
    func: &'a Handle<Function<Validated>>,
    /// each argument's native type and name
    params: Vec<(String, String)>,
}

impl<'a> NativeFunction<'a> {
    fn new(
        func: &'a Handle<Function<Validated>>,
        destructors: &std::collections::HashSet<Name>,
    ) -> Self {
        let is_destructor = destructors.contains(&func.name);
        let params = func
            .arguments
            .iter()
            .map(|param| {
                let native_type = if is_destructor {
                    INT_PTR_STRING.to_string()
                } else if let FunctionArgument::StructRef(_) = &param.arg_type {
                    // passes a pointer to the caller's struct
                    format!("in {}", param.arg_type.get_native_type())
                } else {
                    param.arg_type.get_native_type()
                };
                (native_type, param.name.to_string())
            })
            .collect();
        Self { func, params }
    }

    fn declared_params(&self) -> impl Iterator<Item = String> + '_ {
        self.params.iter().map(|(t, n)| format!("{t} {n}"))
    }

    fn arg_names(&self) -> String {
        self.params
            .iter()
            .map(|(_, n)| n.as_str())
            .collect::<Vec<&str>>()
            .join(", ")
    }

    /// the P/Invoke, which returns the error code and passes any value out for a function that can fail
    fn write_import(
        &self,
        f: &mut dyn Printer,
        prefix: &str,
        config: &DotnetBindgenConfig,
        visibility: &str,
        name: &str,
    ) -> FormattingResult<()> {
        f.writeln(&format!(
            "[LibraryImport(\"{}\", EntryPoint = \"{}_{}\")]",
            config.ffi_name, prefix, self.func.name
        ))?;
        f.writeln("[UnmanagedCallConv(CallConvs = new[] { typeof(global::System.Runtime.CompilerServices.CallConvCdecl) })]")?;
        let return_type = match self.func.error_type.get() {
            Some(err) => err.inner.get_native_type(),
            None => self.func.return_type.get_native_type(),
        };
        let mut params: Vec<String> = self.declared_params().collect();
        if let SignatureType::ErrorWithReturn(_, ret, _) = self.func.get_signature_type() {
            params.push(format!("out {} @out", ret.get_native_type()));
        }
        f.writeln(&format!(
            "{visibility} static partial {return_type} {name}({});",
            params.join(", ")
        ))
    }

    /// a wrapper that throws the function's exception if the call fails
    fn write_error_check(
        &self,
        f: &mut dyn Printer,
        err: &ErrorType<Validated>,
        import_name: &str,
    ) -> FormattingResult<()> {
        f.writeln(&format!(
            "internal static {} {}({})",
            self.func.return_type.get_native_type(),
            self.func.name.camel_case(),
            self.declared_params().collect::<Vec<String>>().join(", ")
        ))?;
        let args = self.arg_names();
        blocked(f, |f| {
            let out = match self.func.return_type.get() {
                Some(ret) => {
                    let sep = if args.is_empty() { "" } else { ", " };
                    format!("{sep}out {} _return_value", ret.value.get_native_type())
                }
                None => String::new(),
            };
            f.writeln(&format!("var _error_result = {import_name}({args}{out});"))?;
            f.writeln(&format!(
                "if (_error_result != {}.Ok)",
                err.inner.name.camel_case()
            ))?;
            blocked(f, |f| {
                f.writeln(&format!(
                    "throw new {}(_error_result);",
                    err.exception_name.camel_case()
                ))
            })?;
            if self.func.return_type.is_some() {
                f.writeln("return _return_value;")?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::escape_comment;

    #[test]
    fn metadata_cannot_end_the_main_page_comment() {
        assert_eq!(escape_comment("devices/*/status"), "devices/*\\/status");
        assert_eq!(escape_comment("no terminator"), "no terminator");
    }
}
