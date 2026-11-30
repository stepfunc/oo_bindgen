use crate::backend::java::jni::binding::{Binding, Bindings, Param};
use crate::backend::java::jni::conversion::{JniSigType, SigType};
use crate::backend::*;
use crate::model::{DurationType, Primitive};

const MODULE: &str = "java";

/// bind the JDK and joou types the generated code uses
pub(crate) fn generate(f: &mut dyn Printer, bindings: &mut Bindings) -> FormattingResult<()> {
    for primitive in [
        Primitive::Bool,
        Primitive::S8,
        Primitive::S16,
        Primitive::S32,
        Primitive::S64,
        Primitive::Float,
        Primitive::Double,
        Primitive::U8,
        Primitive::U16,
        Primitive::U32,
        Primitive::U64,
    ] {
        write_boxed(f, bindings, primitive)?;
    }

    let mut duration = Binding::new("Duration", "java.time.Duration", "");
    for (rust, java) in [("of_millis", "ofMillis"), ("of_seconds", "ofSeconds")] {
        duration.static_method(
            rust,
            java,
            vec![param("value", "jlong")],
            Some(DurationType::Milliseconds.sig_type()),
        );
    }
    for (rust, java) in [("to_millis", "toMillis"), ("get_seconds", "getSeconds")] {
        duration.method(rust, java, vec![], Some(SigType::Primitive("jlong")));
    }
    bindings.write(f, MODULE, duration)?;

    let mut iterator = Binding::new("Iterator", "java.util.Iterator", "");
    iterator.method(
        "has_next",
        "hasNext",
        vec![],
        Some(SigType::Primitive("jboolean")),
    );
    iterator.method("next", "next", vec![], Some(SigType::Builtin("JObject")));
    bindings.write(f, MODULE, iterator)?;

    let mut list = Binding::new("List", "java.util.List", "");
    list.method("size", "size", vec![], Some(SigType::Primitive("jint")));
    list.method(
        "iterator",
        "iterator",
        vec![],
        Some(SigType::Java {
            rust: "Iterator",
            java: "java.util.Iterator",
        }),
    );
    bindings.write(f, MODULE, list)?;

    let mut array_list = Binding::new("ArrayList", "java.util.ArrayList", "");
    array_list.instance_of(LIST);
    array_list.constructor("new", vec![]);
    array_list.method(
        "add",
        "add",
        vec![Param {
            name: "item",
            sig: SigType::Builtin("JObject"),
        }],
        Some(SigType::Primitive("jboolean")),
    );
    bindings.write(f, MODULE, array_list)?;

    for line in include_str!("copy/java.rs").lines() {
        f.writeln(line)?;
    }
    Ok(())
}

fn param(name: &'static str, primitive: &'static str) -> Param<'static> {
    Param {
        name,
        sig: SigType::Primitive(primitive),
    }
}

const LIST: SigType = SigType::Java {
    rust: "List",
    java: "java.util.List",
};

const JLONG_FROM: &str = "jni::sys::jlong::from(x)";

/// Bind the boxed type of a primitive with conversions to and from the Rust type
fn write_boxed(
    f: &mut dyn Printer,
    bindings: &mut Bindings,
    primitive: Primitive,
) -> FormattingResult<()> {
    let (rust, java) = primitive.boxed_java_type();

    // value method, its JNI type, valueOf's JNI type and the conversions between those and Rust
    let (value_method, value_type, of_type, from_value, to_of) = match primitive {
        Primitive::Bool => ("booleanValue", "jboolean", "jboolean", "x", "x"),
        Primitive::S8 => ("byteValue", "jbyte", "jbyte", "x", "x"),
        Primitive::S16 => ("shortValue", "jshort", "jshort", "x", "x"),
        Primitive::S32 => ("intValue", "jint", "jint", "x", "x"),
        Primitive::S64 => ("longValue", "jlong", "jlong", "x", "x"),
        Primitive::Float => ("floatValue", "jfloat", "jfloat", "x", "x"),
        Primitive::Double => ("doubleValue", "jdouble", "jdouble", "x", "x"),
        Primitive::U8 => ("longValue", "jlong", "jlong", "x as u8", JLONG_FROM),
        Primitive::U16 => (
            "longValue",
            "jlong",
            "jint",
            "x as u16",
            "jni::sys::jint::from(x)",
        ),
        Primitive::U32 => ("longValue", "jlong", "jlong", "x as u32", JLONG_FROM),
        Primitive::U64 => (
            "longValue",
            "jlong",
            "jlong",
            "x as u64",
            "x as jni::sys::jlong",
        ),
    };

    let mut binding = Binding::new(rust, java, "");
    binding.static_method(
        "value_of",
        "valueOf",
        vec![param("value", of_type)],
        Some(primitive.boxed_sig_type()),
    );
    binding.method(
        "value",
        value_method,
        vec![],
        Some(SigType::Primitive(value_type)),
    );
    bindings.write(f, MODULE, binding)?;

    let rust_type = primitive.get_c_rust_type();
    f.newline()?;
    f.writeln(&format!("impl<'local> {rust}<'local> {{"))?;
    indented(f, |f| {
        f.writeln(&format!(
            "pub(crate) fn unbox(&self, env: &jni::Env) -> jni::errors::Result<{rust_type}> {{"
        ))?;
        indented(f, |f| {
            f.writeln("let x = self.value(env)?;")?;
            f.writeln(&format!("Ok({from_value})"))
        })?;
        f.writeln("}")?;
        f.newline()?;
        f.writeln(&format!("pub(crate) fn boxed(env: &mut jni::Env<'local>, x: {rust_type}) -> jni::errors::Result<Self> {{"))?;
        indented(f, |f| f.writeln(&format!("Self::value_of(env, {to_of})")))?;
        f.writeln("}")
    })?;
    f.writeln("}")
}
