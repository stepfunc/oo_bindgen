use crate::backend::c::cpp::conversion::CoreCppType;
use crate::backend::c::header::initializer_function;
use crate::backend::c::literal::cpp_primitive;
use crate::model::*;

/// C++ expression of a callback's default value inside the library's namespace, `None` if it's
/// void
pub(crate) fn callback_value_cpp(value: &DefaultCallbackReturnValue) -> Option<String> {
    match value {
        DefaultCallbackReturnValue::Void => None,
        DefaultCallbackReturnValue::Basic(x) => Some(basic_value(x)),
        DefaultCallbackReturnValue::InitializedStruct(x) => Some(struct_value(x)),
    }
}

/// C expression of a callback's fallback in its C return type `c_type`, `None` if it's void
///
/// The value is written as the C type directly rather than converted from its C++ type, so that
/// returning it can't fail or overflow, e.g. a duration that `std::chrono` can't represent.
pub(crate) fn callback_fallback_c(
    value: &DefaultCallbackReturnValue,
    c_type: &str,
) -> Option<String> {
    match value {
        DefaultCallbackReturnValue::Void => None,
        DefaultCallbackReturnValue::Basic(x) => Some(basic_fallback_c(x, c_type)),
        // the C header defines a function for each initializer of a public struct
        DefaultCallbackReturnValue::InitializedStruct(x) => Some(format!(
            "::{}()",
            initializer_function(x.handle.settings(), x.handle.name(), &x.initializer.name)
        )),
    }
}

fn basic_fallback_c(value: &BasicValue, c_type: &str) -> String {
    match value {
        BasicValue::Primitive(x) => cpp_primitive(x),
        BasicValue::Duration(DurationValue::Milliseconds(x) | DurationValue::Seconds(x)) => {
            format!("{x}ull")
        }
        BasicValue::Enum(x) => format!("static_cast<{c_type}>({})", x.variant.value),
    }
}

fn basic_value(value: &BasicValue) -> String {
    match value {
        BasicValue::Primitive(x) => cpp_primitive(x),
        BasicValue::Duration(DurationValue::Milliseconds(x)) => {
            format!("std::chrono::milliseconds({x})")
        }
        BasicValue::Duration(DurationValue::Seconds(x)) => format!("std::chrono::seconds({x})"),
        BasicValue::Enum(x) => format!("{}::{}", x.handle.core_cpp_type(), x.variant.name),
    }
}

fn struct_value(value: &ZeroParameterStructInitializer) -> String {
    match value.initializer.initializer_type {
        InitializerType::Normal => format!("{}()", value.handle.core_cpp_type()),
        InitializerType::Static => format!(
            "{}::{}()",
            value.handle.core_cpp_type(),
            value.initializer.name
        ),
    }
}
