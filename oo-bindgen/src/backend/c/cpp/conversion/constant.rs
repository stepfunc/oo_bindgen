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

fn primitive_value(value: &PrimitiveValue) -> String {
    match value {
        PrimitiveValue::Bool(x) => x.to_string(),
        PrimitiveValue::U8(x) => x.to_string(),
        PrimitiveValue::S8(x) => x.to_string(),
        PrimitiveValue::U16(x) => x.to_string(),
        PrimitiveValue::S16(x) => x.to_string(),
        PrimitiveValue::U32(x) => x.to_string(),
        PrimitiveValue::S32(x) => x.to_string(),
        PrimitiveValue::U64(x) => x.to_string(),
        PrimitiveValue::S64(x) => x.to_string(),
        // Debug keeps an exponent, while Display spells 1e300 as an integer too large for C++
        PrimitiveValue::Float(x) => format!("{x:?}"),
        PrimitiveValue::Double(x) => format!("{x:?}"),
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
