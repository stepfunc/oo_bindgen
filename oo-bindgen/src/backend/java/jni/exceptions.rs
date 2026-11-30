use crate::backend::java::jni::binding::{Binding, Bindings, Param};
use crate::backend::java::jni::conversion::{JniSigType, SigType};
use crate::backend::*;
use crate::model::Library;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    for error in lib.error_types() {
        let exception_name = error.exception_name.camel_case();

        let mut binding = Binding::library(&error.exception_name, package);
        binding.instance_of(SigType::Builtin("JThrowable"));
        binding.constructor(
            "new",
            vec![Param {
                name: "error",
                sig: error.inner.sig_type(),
            }],
        );
        bindings.write(f, "exceptions", binding)?;

        f.newline()?;
        f.writeln(&format!("impl {exception_name}<'_> {{"))?;
        indented(f, |f| {
            f.writeln("/// throw the exception for an error code, which always returns `Err`")?;
            f.writeln("pub(crate) fn throw<T>(_env: &mut jni::Env, error: std::os::raw::c_int) -> jni::errors::Result<T> {")?;
            indented(f, |f| {
                f.writeln(&format!(
                    "let error = crate::enums::{}::to_jni(_env, error)?;",
                    error.inner.name.camel_case()
                ))?;
                f.writeln(&format!(
                    "let exception = {exception_name}::new(_env, &error)?;"
                ))?;
                f.writeln("_env.throw(jni::objects::JThrowable::from(exception))?;")?;
                f.writeln("Err(jni::errors::Error::JavaException)")
            })?;
            f.writeln("}")
        })?;
        f.writeln("}")?;
    }

    Ok(())
}
