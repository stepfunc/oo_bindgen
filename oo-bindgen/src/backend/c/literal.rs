//! Literals of schema numbers in C and C++
//!
//! Every value is written so that it compiles to the declared value without warnings,
//! including the integer extremes, NaN and infinity.

use crate::model::*;

/// a literal of the number's C type, for the C header
pub(crate) fn c_number(value: &NumberValue) -> String {
    number(value, c_float)
}

/// a literal of the number's C++ type
pub(crate) fn cpp_number(value: &NumberValue) -> String {
    number(value, cpp_float)
}

/// a literal of the primitive's C++ type
pub(crate) fn cpp_primitive(value: &PrimitiveValue) -> String {
    match value.number() {
        Ok(x) => cpp_number(&x),
        Err(x) => x.to_string(),
    }
}

fn number(value: &NumberValue, float: fn(f64, &str, &str, &str) -> String) -> String {
    match *value {
        NumberValue::U8(x) => x.to_string(),
        NumberValue::S8(x) => x.to_string(),
        NumberValue::U16(x) => x.to_string(),
        NumberValue::S16(x) => x.to_string(),
        NumberValue::U32(x) => format!("{x}u"),
        // the magnitude of the minimum doesn't fit the type, so negating a literal can't spell it
        NumberValue::S32(i32::MIN) => "INT32_MIN".to_string(),
        NumberValue::S32(x) => x.to_string(),
        NumberValue::U64(x) => format!("{x}ull"),
        NumberValue::S64(i64::MIN) => "INT64_MIN".to_string(),
        NumberValue::S64(x) => format!("{x}ll"),
        // formatted at their own width, since a widened f32 like 12.34 prints as 12.34000015258789
        NumberValue::Float(x) => float(f64::from(x), &format!("{x:?}"), "float", "f"),
        NumberValue::Double(x) => float(x, &format!("{x:?}"), "double", ""),
    }
}

/// C has only the `<math.h>` macros, which are floats that convert to double unchanged
fn c_float(x: f64, debug: &str, _ty: &str, suffix: &str) -> String {
    if x.is_nan() {
        "NAN".to_string()
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "-" } else { "" };
        format!("{sign}INFINITY")
    } else {
        finite_float(debug, suffix)
    }
}

/// C++ uses `std::numeric_limits`, since some MSVC versions warn about the `<math.h>` macros
fn cpp_float(x: f64, debug: &str, ty: &str, suffix: &str) -> String {
    if x.is_nan() {
        format!("std::numeric_limits<{ty}>::quiet_NaN()")
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "-" } else { "" };
        format!("{sign}std::numeric_limits<{ty}>::infinity()")
    } else {
        finite_float(debug, suffix)
    }
}

fn finite_float(debug: &str, suffix: &str) -> String {
    // Debug keeps an exponent and a decimal point, while Display spells 1e300 as an integer
    // and 1.0 as 1, which a suffix turns into an invalid literal
    format!("{debug}{suffix}")
}
