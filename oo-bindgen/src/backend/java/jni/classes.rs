use crate::backend::java::jni::binding::{Access, Binding, Bindings};
use crate::backend::java::jni::conversion::SigType;
use crate::backend::*;
use crate::model::Library;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    for class in lib.classes() {
        // a Java class holds its native instance in a `long` field named `self`
        let mut binding = Binding::library("classes", class.name(), package);
        binding.constructor("new", vec![SigType::Primitive("jlong")]);
        binding.field("pointer", "self", SigType::Primitive("jlong"), Access::Get);
        bindings.write(f, binding)?;
    }

    Ok(())
}
