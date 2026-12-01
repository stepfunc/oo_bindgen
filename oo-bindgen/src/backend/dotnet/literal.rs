//! Literals of schema numbers and durations in C#
//!
//! Every value is written so that it compiles to the declared value, including the integer
//! extremes, NaN and infinity.

use std::fmt::Display;

use crate::model::*;

/// a literal of the number's C# type
pub(crate) fn number_literal(value: &NumberValue) -> String {
    match *value {
        NumberValue::U8(x) => x.to_string(),
        NumberValue::S8(x) => x.to_string(),
        NumberValue::U16(x) => x.to_string(),
        NumberValue::S16(x) => x.to_string(),
        NumberValue::U32(x) => x.to_string(),
        NumberValue::S32(x) => x.to_string(),
        NumberValue::U64(x) => x.to_string(),
        NumberValue::S64(x) => x.to_string(),
        // formatted at their own width, since a widened f32 like 12.34 prints as 12.34000015258789
        NumberValue::Float(x) => float_literal(f64::from(x), &format!("{x:?}"), "float", "F"),
        NumberValue::Double(x) => float_literal(x, &format!("{x:?}"), "double", "D"),
    }
}

/// a literal of the primitive's managed C# type
pub(crate) fn primitive_literal(value: &PrimitiveValue) -> String {
    match value.number() {
        Ok(x) => number_literal(&x),
        Err(x) => x.to_string(),
    }
}

/// a `TimeSpan` of `count` units
pub(crate) fn duration_literal(unit: DurationType, count: impl Display) -> String {
    match unit {
        DurationType::Milliseconds => format!("TimeSpan.FromMilliseconds({count})"),
        DurationType::Seconds => format!("TimeSpan.FromSeconds({count})"),
    }
}

fn float_literal(x: f64, debug: &str, ty: &str, suffix: &str) -> String {
    if x.is_nan() {
        format!("{ty}.NaN")
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "Negative" } else { "Positive" };
        format!("{ty}.{sign}Infinity")
    } else {
        // Debug keeps an exponent rather than spelling 1e300 as an integer, and the suffix
        // keeps a fraction like 1.5 from being a double that doesn't convert to float
        format!("{debug}{suffix}")
    }
}
