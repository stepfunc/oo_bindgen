use crate::model::*;

/// Rust expression of the value a callback returns to native code when the Java call fails
pub(crate) fn fallback_value(value: &DefaultCallbackReturnValue, ffi_name: &str) -> String {
    match value {
        DefaultCallbackReturnValue::Void => "()".to_string(),
        DefaultCallbackReturnValue::Basic(x) => basic_value(x),
        DefaultCallbackReturnValue::InitializedStruct(x) => {
            struct_value(&x.handle, &x.initializer, ffi_name)
        }
    }
}

fn basic_value(value: &BasicValue) -> String {
    match value {
        BasicValue::Primitive(x) => primitive_value(x),
        BasicValue::Duration(DurationValue::Milliseconds(x) | DurationValue::Seconds(x)) => {
            format!("{x}u64")
        }
        BasicValue::Enum(x) => x.variant.value.to_string(),
    }
}

fn primitive_value(value: &PrimitiveValue) -> String {
    match value {
        PrimitiveValue::Bool(x) => x.to_string(),
        PrimitiveValue::U8(x) => format!("{x}u8"),
        PrimitiveValue::S8(x) => format!("{x}i8"),
        PrimitiveValue::U16(x) => format!("{x}u16"),
        PrimitiveValue::S16(x) => format!("{x}i16"),
        PrimitiveValue::U32(x) => format!("{x}u32"),
        PrimitiveValue::S32(x) => format!("{x}i32"),
        PrimitiveValue::U64(x) => format!("{x}u64"),
        PrimitiveValue::S64(x) => format!("{x}i64"),
        PrimitiveValue::Float(x) => float_value(f64::from(*x), "f32"),
        PrimitiveValue::Double(x) => float_value(*x, "f64"),
    }
}

fn number_value(value: &NumberValue) -> String {
    match value {
        NumberValue::U8(x) => format!("{x}u8"),
        NumberValue::S8(x) => format!("{x}i8"),
        NumberValue::U16(x) => format!("{x}u16"),
        NumberValue::S16(x) => format!("{x}i16"),
        NumberValue::U32(x) => format!("{x}u32"),
        NumberValue::S32(x) => format!("{x}i32"),
        NumberValue::U64(x) => format!("{x}u64"),
        NumberValue::S64(x) => format!("{x}i64"),
        NumberValue::Float(x) => float_value(f64::from(*x), "f32"),
        NumberValue::Double(x) => float_value(*x, "f64"),
    }
}

fn float_value(x: f64, ty: &str) -> String {
    if x.is_nan() {
        format!("{ty}::NAN")
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "NEG_" } else { "" };
        format!("{ty}::{sign}INFINITY")
    } else {
        format!("{x:?}{ty}")
    }
}

/// the native struct a zero-parameter initializer creates
fn struct_value<D: DocReference>(
    handle: &UniversalStructHandle,
    initializer: &Handle<Initializer<D>>,
    ffi_name: &str,
) -> String {
    let fields = handle
        .fields
        .iter()
        .filter_map(|field| {
            let value = initializer.values.iter().find(|x| x.name == field.name)?;
            Some(format!(
                "{}: {}",
                field.name,
                default_value(&value.value, ffi_name)
            ))
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{ffi_name}::ffi::{} {{ {fields} }}",
        handle.name().camel_case()
    )
}

fn default_value(value: &ValidatedDefaultValue, ffi_name: &str) -> String {
    match value {
        ValidatedDefaultValue::Bool(x) => x.to_string(),
        ValidatedDefaultValue::Number(x) => number_value(x),
        ValidatedDefaultValue::Duration(DurationType::Milliseconds, x) => {
            format!("{}u64", x.as_millis())
        }
        ValidatedDefaultValue::Duration(DurationType::Seconds, x) => {
            format!("{}u64", x.as_secs())
        }
        ValidatedDefaultValue::Enum(handle, variant) => handle
            .variants
            .iter()
            .find(|x| &x.name == variant)
            .map(|x| x.value.to_string())
            .unwrap_or_default(),
        ValidatedDefaultValue::String(x) => {
            format!("concat!({x:?}, \"\\0\").as_ptr().cast::<std::os::raw::c_char>()")
        }
        ValidatedDefaultValue::DefaultStruct(StructType::Universal(handle), _, name) => {
            match handle.initializers.iter().find(|x| &x.name == name) {
                Some(initializer) => struct_value(handle, initializer, ffi_name),
                None => String::new(),
            }
        }
        // only universal structs have zero-parameter initializers used as callback values
        ValidatedDefaultValue::DefaultStruct(_, _, _) => String::new(),
    }
}
