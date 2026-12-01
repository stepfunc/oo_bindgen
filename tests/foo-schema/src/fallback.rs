use std::time::Duration;

use oo_bindgen::model::*;

/// fallbacks that a backend could render as code that doesn't compile or as another value
pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let e = lib
        .define_enum("fallback_enum")?
        .push("zero", "zero")?
        .push("nonzero", "not zero, so a zeroed fallback is wrong")?
        .doc("Enum whose fallback has a nonzero value")?
        .build()?;
    let fallback_struct = define_struct(lib, e.clone())?;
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
        .begin_callback("get_default_with_fallback", "default true, fallback false")?
        .returns_with_default(PrimitiveValue::Bool(true), "v")?
        .fallback_on_failure(PrimitiveValue::Bool(false))?
        .end_callback()?
        .begin_callback("get_struct", "struct")?
        .returns(fallback_struct.clone(), "v")?
        .fallback_on_failure(fallback_struct.zero_parameter_initializer("special")?)?
        .end_callback()?
        .build_sync()?;
    let f = lib
        .define_function("check_fallback_values")?
        .param("cb", iface, "cb")?
        .returns(
            Primitive::U32,
            "bitmask of the values that differ from their fallback",
        )?
        .doc("Calls every callback and checks that it returns its fallback")?
        .build_static("check")?;
    lib.define_static_class("fallback_checker")?
        .doc("Checks the fallbacks of {interface:fallback_values}")?
        .static_method(f)?
        .build()?;
    Ok(())
}

/// a struct whose fallback is a static initializer, distinct from its normal one, that sets the
/// fields in another order than they're declared, to values the host types can't all represent
fn define_struct(lib: &mut LibraryBuilder, e: EnumHandle) -> BackTraced<UniversalStructHandle> {
    let value = Name::create("value")?;
    let inner = lib.declare_universal_struct("fallback_inner")?;
    let inner = lib
        .define_universal_struct(inner)?
        .doc("Struct nested in {struct:fallback_struct}")?
        .add(value.clone(), Primitive::S32, "value")?
        .end_fields()?
        .begin_initializer(
            "init",
            InitializerType::Normal,
            "nonzero, so a zeroed struct is wrong",
        )?
        .default(&value, NumberValue::S32(7))?
        .end_initializer()?
        .build()?;

    let inner_field = Name::create("inner")?;
    let delay = Name::create("delay")?;
    let nan = Name::create("nan")?;
    let neg_inf = Name::create("neg_inf")?;
    let min = Name::create("min")?;
    let max = Name::create("max")?;
    let choice = Name::create("choice")?;
    let flag = Name::create("flag")?;
    let millis = Name::create("millis")?;
    let small = Name::create("small")?;

    let outer = lib.declare_universal_struct("fallback_struct")?;
    let outer = lib
        .define_universal_struct(outer)?
        .doc("Struct whose fallback is hard to render in each language")?
        .add(inner_field.clone(), inner, "nested struct")?
        .add(delay.clone(), DurationType::Seconds, "duration")?
        .add(nan.clone(), Primitive::Float, "NaN")?
        .add(neg_inf.clone(), Primitive::Double, "negative infinity")?
        .add(min.clone(), Primitive::S64, "minimum")?
        .add(max.clone(), Primitive::U64, "maximum")?
        .add(choice.clone(), e, "nonzero enum")?
        .add(flag.clone(), Primitive::Bool, "true")?
        .add(
            millis.clone(),
            DurationType::Milliseconds,
            "duration in milliseconds",
        )?
        .add(small.clone(), Primitive::S8, "negative byte")?
        .end_fields()?
        .begin_initializer("init", InitializerType::Normal, "ordinary values")?
        .default_struct(&inner_field)?
        .default(&delay, Duration::from_secs(0))?
        .default(&nan, NumberValue::Float(0.0))?
        .default(&neg_inf, NumberValue::Double(0.0))?
        .default(&min, NumberValue::S64(0))?
        .default(&max, NumberValue::U64(0))?
        .default_variant(&choice, "zero")?
        .default(&flag, false)?
        .default(&millis, Duration::from_millis(0))?
        .default(&small, NumberValue::S8(0))?
        .end_initializer()?
        .begin_initializer(
            "special",
            InitializerType::Static,
            "values that std::chrono, TimeSpan or a literal can't represent, set in reverse order",
        )?
        .default(&small, NumberValue::S8(-1))?
        .default(&millis, Duration::from_millis(1_000_000_000_000_000))?
        .default(&flag, true)?
        .default_variant(&choice, "nonzero")?
        .default(&max, NumberValue::U64(u64::MAX))?
        .default(&min, NumberValue::S64(i64::MIN))?
        .default(&neg_inf, NumberValue::Double(f64::NEG_INFINITY))?
        .default(&nan, NumberValue::Float(f32::NAN))?
        .default(&delay, Duration::from_secs(1_000_000_000_000))?
        .default_struct(&inner_field)?
        .end_initializer()?
        .build()?;
    Ok(outer)
}
