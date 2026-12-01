use crate::backend::c::cpp::conversion::CoreCppType;
use crate::backend::c::literal::cpp_primitive;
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
        BasicValue::Primitive(x) => cpp_primitive(x),
        BasicValue::Duration(DurationValue::Milliseconds(x) | DurationValue::Seconds(x)) => {
            format!("{x}ull")
        }
        BasicValue::Enum(x) => format!("static_cast<{c_type}>({})", x.variant.value),
    }
}

fn basic_value(value: &BasicValue, namespace: &str) -> String {
    match value {
        BasicValue::Primitive(x) => cpp_primitive(x),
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
