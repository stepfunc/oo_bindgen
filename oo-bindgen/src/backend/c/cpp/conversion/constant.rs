use crate::backend::c::cpp::conversion::CoreCppType;
use crate::model::*;

/// C++ expression of a callback's default or fallback value, `None` if it's void
///
/// `namespace` qualifies the library's own types: empty inside the library's namespace,
/// `::foo::` outside it
pub(crate) fn callback_value_cpp(
    value: &DefaultCallbackReturnValue,
    namespace: &str,
) -> Option<String> {
    match value {
        DefaultCallbackReturnValue::Void => None,
        DefaultCallbackReturnValue::Basic(x) => Some(basic_value(x, namespace)),
        DefaultCallbackReturnValue::InitializedStruct(x) => Some(struct_value(x, namespace)),
    }
}

/// C expression of a basic callback fallback, in the callback's C return type `c_type`
///
/// The value is written as the C type directly rather than converted from its C++ type, so that
/// returning it can't fail or overflow, e.g. a duration that `std::chrono` can't represent.
pub(crate) fn basic_fallback_c(value: &BasicValue, c_type: &str) -> String {
    match value {
        BasicValue::Primitive(x) => primitive_value(x),
        BasicValue::Duration(DurationValue::Milliseconds(x) | DurationValue::Seconds(x)) => {
            format!("{x}ull")
        }
        BasicValue::Enum(x) => format!("static_cast<{c_type}>({})", x.variant.value),
    }
}

fn basic_value(value: &BasicValue, namespace: &str) -> String {
    match value {
        BasicValue::Primitive(x) => primitive_value(x),
        BasicValue::Duration(DurationValue::Milliseconds(x)) => {
            format!("std::chrono::milliseconds({x})")
        }
        BasicValue::Duration(DurationValue::Seconds(x)) => format!("std::chrono::seconds({x})"),
        BasicValue::Enum(x) => format!(
            "{namespace}{}::{}",
            x.handle.core_cpp_type(),
            x.variant.name
        ),
    }
}

/// a literal of the primitive's C and C++ type, written so that compilers don't warn about it
fn primitive_value(value: &PrimitiveValue) -> String {
    match *value {
        PrimitiveValue::Bool(x) => x.to_string(),
        PrimitiveValue::U8(x) => x.to_string(),
        PrimitiveValue::S8(x) => x.to_string(),
        PrimitiveValue::U16(x) => x.to_string(),
        PrimitiveValue::S16(x) => x.to_string(),
        PrimitiveValue::U32(x) => format!("{x}u"),
        // the magnitude of the minimum doesn't fit the type, so negating a literal can't spell it
        PrimitiveValue::S32(i32::MIN) => "INT32_MIN".to_string(),
        PrimitiveValue::S32(x) => x.to_string(),
        PrimitiveValue::U64(x) => format!("{x}ull"),
        PrimitiveValue::S64(i64::MIN) => "INT64_MIN".to_string(),
        PrimitiveValue::S64(x) => format!("{x}ll"),
        PrimitiveValue::Float(x) => float_value(f64::from(x), "float", "f"),
        PrimitiveValue::Double(x) => float_value(x, "double", ""),
    }
}

fn float_value(x: f64, ty: &str, suffix: &str) -> String {
    if x.is_nan() {
        format!("std::numeric_limits<{ty}>::quiet_NaN()")
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "-" } else { "" };
        format!("{sign}std::numeric_limits<{ty}>::infinity()")
    } else {
        // Debug keeps an exponent and a decimal point, while Display spells 1e300 as an integer
        format!("{x:?}{suffix}")
    }
}

fn struct_value(value: &ZeroParameterStructInitializer, namespace: &str) -> String {
    match value.initializer.initializer_type {
        InitializerType::Normal => format!("{namespace}{}()", value.handle.core_cpp_type()),
        InitializerType::Static => format!(
            "{namespace}{}::{}()",
            value.handle.core_cpp_type(),
            value.initializer.name
        ),
    }
}
