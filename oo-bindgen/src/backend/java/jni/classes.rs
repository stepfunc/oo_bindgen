use crate::backend::java::jni::binding::{Access, Binding, Bindings, Param};
use crate::backend::java::jni::conversion::SigType;
use crate::backend::java::jni::JniBindgenConfig;
use crate::backend::*;
use crate::model::Library;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    for class in lib.classes() {
        let class_name = class.name().camel_case();
        let ffi_type = format!("*mut {}::{class_name}", config.ffi_name);

        // a Java class holds its native instance in a `long` field named `self`
        let mut binding = Binding::library(class.name(), package);
        binding.constructor(
            "new",
            vec![Param {
                name: "pointer",
                sig: SigType::Primitive("jlong"),
            }],
        );
        binding.field("pointer", "self", SigType::Primitive("jlong"), Access::Get);
        bindings.write(f, "classes", binding)?;

        f.newline()?;
        f.writeln(&format!("impl {class_name}<'_> {{"))?;
        indented(f, |f| {
            f.writeln(&format!("pub(crate) fn to_rust(&self, _env: &jni::Env) -> jni::errors::Result<{ffi_type}> {{"))?;
            indented(f, |f| f.writeln("Ok(self.pointer(_env)? as *mut _)"))?;
            f.writeln("}")?;
            f.newline()?;
            f.writeln(&format!("pub(crate) fn to_jni<'local>(_env: &mut jni::Env<'local>, value: {ffi_type}) -> jni::errors::Result<{class_name}<'local>> {{"))?;
            indented(f, |f| {
                f.writeln(&format!(
                    "{class_name}::new(_env, value as jni::sys::jlong)"
                ))
            })?;
            f.writeln("}")
        })?;
        f.writeln("}")?;
    }

    Ok(())
}
