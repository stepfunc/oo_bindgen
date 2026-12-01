use crate::backend::FormattingResult;
use crate::model::*;

/// Rust expression of the value a callback returns to native code when the Java call fails
pub(crate) fn fallback_value(
    value: &DefaultCallbackReturnValue,
    ffi_name: &str,
) -> FormattingResult<String> {
    match value {
        DefaultCallbackReturnValue::Void => Ok("()".to_string()),
        DefaultCallbackReturnValue::Basic(x) => Ok(basic_value(x)),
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
    match value.number() {
        Ok(x) => number_value(&x),
        Err(x) => x.to_string(),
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
        // formatted at their own width, since a widened f32 like 12.34 prints as 12.34000015258789
        NumberValue::Float(x) => float_value(f64::from(*x), &format!("{x:?}"), "f32"),
        NumberValue::Double(x) => float_value(*x, &format!("{x:?}"), "f64"),
    }
}

fn float_value(x: f64, debug: &str, ty: &str) -> String {
    if x.is_nan() {
        format!("{ty}::NAN")
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "NEG_" } else { "" };
        format!("{ty}::{sign}INFINITY")
    } else {
        // `{:?}` keeps the sign of negative zero and always has a decimal point
        format!("{debug}{ty}")
    }
}

/// the native struct a zero-parameter initializer creates
fn struct_value<D: DocReference>(
    handle: &UniversalStructHandle,
    initializer: &Handle<Initializer<D>>,
    ffi_name: &str,
) -> FormattingResult<String> {
    // a zero-parameter initializer has a value for every field
    let fields = initializer
        .values
        .iter()
        .map(|x| {
            Ok(format!(
                "{}: {}",
                x.name,
                default_value(&x.value, ffi_name)?
            ))
        })
        .collect::<FormattingResult<Vec<_>>>()?
        .join(", ");
    Ok(format!(
        "{ffi_name}::ffi::{} {{ {fields} }}",
        handle.name().camel_case()
    ))
}

fn default_value(value: &ValidatedDefaultValue, ffi_name: &str) -> FormattingResult<String> {
    match value {
        ValidatedDefaultValue::Bool(x) => Ok(x.to_string()),
        ValidatedDefaultValue::Number(x) => Ok(number_value(x)),
        ValidatedDefaultValue::Duration(t, x) => Ok(format!("{}u64", t.get_value_string(*x))),
        ValidatedDefaultValue::Enum(handle, variant) => {
            match handle.variants.iter().find(|x| &x.name == variant) {
                Some(x) => Ok(x.value.to_string()),
                None => Err(format!("{variant} is not a variant of {}", handle.name).into()),
            }
        }
        // the model rejects callbacks that return a struct with a string
        ValidatedDefaultValue::String(_) => {
            Err("a callback's fallback can't contain a string".into())
        }
        ValidatedDefaultValue::DefaultStruct(StructType::Universal(handle), _, name) => {
            match handle.initializers.iter().find(|x| &x.name == name) {
                Some(initializer) => struct_value(handle, initializer, ffi_name),
                None => Err(format!("{} has no initializer {name}", handle.name()).into()),
            }
        }
        ValidatedDefaultValue::DefaultStruct(x, _, _) => Err(format!(
            "{} is not a universal struct, so it can't be the field of a callback's fallback",
            x.name()
        )
        .into()),
    }
}
