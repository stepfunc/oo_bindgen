use crate::backend::java::jni::binding::{Binding, Bindings};
use crate::backend::java::jni::conversion::SigType;
use crate::backend::java::jni::JniBindgenConfig;
use crate::backend::*;
use crate::model::Library;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig<'_>,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    for class in lib.classes() {
        // a Java class holds its native instance in a `long` field named `self`, and its `(J)V`
        // constructor registers the cleanup of a class with a destructor
        let mut binding = Binding::library("classes", class.name(), package);
        binding.constructor("new", vec![SigType::Primitive("jlong")]);
        binding.field("pointer", "self", SigType::Primitive("jlong"));
        bindings.write(f, binding)?;

        let name = class.name().camel_case();
        let signature = format!(
            "pub(crate) fn adopt<'local>(_env: &mut jni::Env<'local>, instance: *mut {}::{name}) -> jni::errors::Result<{name}<'local>> {{",
            config.ffi_name
        );
        f.newline()?;
        f.writeln(&format!("impl {name}<'_> {{"))?;
        indented(f, |f| {
            match &class.destructor {
                Some(destructor) => {
                    f.writeln("/// wrap an instance that native code hands over, destroying it if wrapping fails")?;
                    f.writeln(&signature)?;
                    indented(f, |f| {
                        f.writeln(&format!(
                            "crate::util::Owned::new(instance, {}::ffi::{}_{}).adopt(|x| {name}::new(_env, x))",
                            config.ffi_name, lib.settings.c_ffi_prefix, destructor.function.name
                        ))
                    })?;
                }
                None => {
                    f.writeln("/// wrap an instance that native code lends")?;
                    f.writeln(&signature)?;
                    indented(f, |f| {
                        f.writeln(&format!("{name}::new(_env, instance as jni::sys::jlong)"))
                    })?;
                }
            }
            f.writeln("}")
        })?;
        f.writeln("}")?;
    }

    Ok(())
}
