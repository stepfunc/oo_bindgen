//! Literals of schema numbers and durations in Java
//!
//! Every value is written so that it compiles to the declared value, including values beyond
//! the range of `int` and `long`, NaN and infinity. Narrow types are cast because Java doesn't
//! narrow a constant passed as a method argument.

use std::fmt::Display;

use crate::model::*;

/// an expression of the number's Java type
pub(crate) fn number_literal(value: &NumberValue) -> String {
    match *value {
        NumberValue::U8(x) => format!("UByte.valueOf({x})"),
        NumberValue::S8(x) => format!("(byte) {x}"),
        NumberValue::U16(x) => format!("UShort.valueOf({x})"),
        NumberValue::S16(x) => format!("(short) {x}"),
        // values above the range of int and long need a wider literal
        NumberValue::U32(x) => format!("UInteger.valueOf({x}L)"),
        NumberValue::S32(x) => x.to_string(),
        NumberValue::U64(x) => format!("ULong.valueOf(\"{x}\")"),
        NumberValue::S64(x) => format!("{x}L"),
        // formatted at their own width, since a widened f32 like 12.34 prints as 12.34000015258789
        NumberValue::Float(x) => float_literal(f64::from(x), &format!("{x:?}"), "Float", "f"),
        NumberValue::Double(x) => float_literal(x, &format!("{x:?}"), "Double", ""),
    }
}

/// an expression of the primitive's Java type
pub(crate) fn primitive_literal(value: &PrimitiveValue) -> String {
    match value.number() {
        Ok(x) => number_literal(&x),
        Err(x) => x.to_string(),
    }
}

/// a `java.time.Duration` of `count` units
pub(crate) fn duration_literal(unit: DurationType, count: impl Display) -> String {
    match unit {
        DurationType::Milliseconds => format!("java.time.Duration.ofMillis({count}L)"),
        DurationType::Seconds => format!("java.time.Duration.ofSeconds({count}L)"),
    }
}

fn float_literal(x: f64, debug: &str, ty: &str, suffix: &str) -> String {
    if x.is_nan() {
        format!("{ty}.NaN")
    } else if x.is_infinite() {
        let sign = if x < 0.0 { "NEGATIVE" } else { "POSITIVE" };
        format!("{ty}.{sign}_INFINITY")
    } else {
        // Debug keeps an exponent rather than spelling 1e300 as an integer, and the suffix
        // keeps a fraction like 1.5 from being a double that doesn't convert to float
        format!("{debug}{suffix}")
    }
}
