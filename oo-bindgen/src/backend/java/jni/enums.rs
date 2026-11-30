use crate::backend::java::jni::binding::{Access, Binding, Bindings};
use crate::backend::java::jni::conversion::{JniSigType, SigType};
use crate::backend::*;
use crate::model::{Library, Name};

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    for enumeration in lib.enums() {
        let enum_name = enumeration.name.camel_case();

        let mut binding = Binding::library("enums", &enumeration.name, package);
        binding.field("value", "value", SigType::Primitive("jint"), Access::Get);
        for variant in &enumeration.variants {
            binding.static_field(
                &variant_getter(&variant.name),
                &variant.name.capital_snake_case(),
                enumeration.sig_type(),
            );
        }
        bindings.write(f, binding)?;

        f.newline()?;
        f.writeln(&format!("impl {enum_name}<'_> {{"))?;
        indented(f, |f| {
            f.writeln("pub(crate) fn to_rust(&self, _env: &jni::Env) -> jni::errors::Result<std::os::raw::c_int> {")?;
            indented(f, |f| f.writeln("self.value(_env)"))?;
            f.writeln("}")?;
            f.newline()?;
            f.writeln(&format!("pub(crate) fn to_jni<'local>(_env: &mut jni::Env<'local>, value: std::os::raw::c_int) -> jni::errors::Result<{enum_name}<'local>> {{"))?;
            indented(f, |f| {
                f.writeln("match value {")?;
                indented(f, |f| {
                    for variant in &enumeration.variants {
                        f.writeln(&format!(
                            "{} => {enum_name}::{}(_env),",
                            variant.value,
                            variant_getter(&variant.name)
                        ))?;
                    }
                    f.writeln(&format!("_ => Err(jni::errors::Error::ParseFailed(format!(\"{{value}} is not a value of {enum_name}\"))),"))
                })?;
                f.writeln("}")
            })?;
            f.writeln("}")
        })?;
        f.writeln("}")?;
    }

    Ok(())
}

/// getter of the static field that holds a variant, kept apart from the `value` getter
fn variant_getter(variant: &Name) -> String {
    format!("variant_{variant}")
}
