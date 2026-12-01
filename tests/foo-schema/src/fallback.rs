use oo_bindgen::model::*;

/// fallbacks that a backend could render as code that doesn't compile or as another value
pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let e = lib
        .define_enum("fallback_enum")?
        .push("zero", "zero")?
        .push("nonzero", "not zero, so a zeroed fallback is wrong")?
        .doc("Enum whose fallback has a nonzero value")?
        .build()?;
    let iface = lib
        .define_interface(
            "fallback_values",
            "Callbacks whose fallbacks are hard to render in each language",
        )?
        .begin_callback("get_u64", "u64")?
        .returns(Primitive::U64, "v")?
        .fallback_on_failure(PrimitiveValue::U64(u64::MAX))?
        .end_callback()?
        .begin_callback("get_s64", "s64")?
        .returns(Primitive::S64, "v")?
        .fallback_on_failure(PrimitiveValue::S64(i64::MIN))?
        .end_callback()?
        .begin_callback("get_s32", "s32")?
        .returns(Primitive::S32, "v")?
        .fallback_on_failure(PrimitiveValue::S32(i32::MIN))?
        .end_callback()?
        .begin_callback("get_bool", "bool")?
        .returns(Primitive::Bool, "v")?
        .fallback_on_failure(PrimitiveValue::Bool(true))?
        .end_callback()?
        .begin_callback("get_ms", "ms")?
        .returns(DurationType::Milliseconds, "v")?
        .fallback_on_failure(DurationValue::Milliseconds(u64::MAX))?
        .end_callback()?
        .begin_callback("get_s", "s")?
        .returns(DurationType::Seconds, "v")?
        .fallback_on_failure(DurationValue::Seconds(10_000_000_000))?
        .end_callback()?
        .begin_callback("get_nan", "nan")?
        .returns(Primitive::Float, "v")?
        .fallback_on_failure(PrimitiveValue::Float(f32::NAN))?
        .end_callback()?
        .begin_callback("get_neg_inf", "-inf")?
        .returns(Primitive::Double, "v")?
        .fallback_on_failure(PrimitiveValue::Double(f64::NEG_INFINITY))?
        .end_callback()?
        .begin_callback("get_frac", "1.5f")?
        .returns(Primitive::Float, "v")?
        .fallback_on_failure(PrimitiveValue::Float(1.5))?
        .end_callback()?
        .begin_callback("get_enum", "enum")?
        .returns(e.clone(), "v")?
        .fallback_on_failure(e.value("nonzero")?)?
        .end_callback()?
        .begin_callback("get_default_nan", "default nan")?
        .returns_with_default(PrimitiveValue::Double(f64::NAN), "v")?
        .end_callback()?
        .begin_callback("get_default_u64", "default u64")?
        .returns_with_default(PrimitiveValue::U64(u64::MAX), "v")?
        .end_callback()?
        .build_sync()?;
    let f = lib
        .define_function("check_fallback_values")?
        .param("cb", iface, "cb")?
        .returns(
            Primitive::U32,
            "bitmask of the callbacks that returned something other than their fallback",
        )?
        .doc("Calls every callback and checks that it returns its fallback")?
        .build_static("check")?;
    lib.define_static_class("fallback_checker")?
        .doc("Checks the fallbacks of {interface:fallback_values}")?
        .static_method(f)?
        .build()?;
    Ok(())
}
