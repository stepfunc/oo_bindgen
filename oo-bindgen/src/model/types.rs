use std::time::Duration;

use crate::model::*;

/// Marker class used to denote the String type with conversions to more specialized types
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct StringType;

/// Durations may be represented in multiple ways in the underlying C API
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd)]
pub enum DurationType {
    /// Duration is represented as a count of milliseconds in a u64 value
    Milliseconds,
    /// Duration is represented as a count of seconds in a u64 value
    Seconds,
}

/// Same as DurationType but with an associated value
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd)]
pub enum DurationValue {
    /// Duration is represented as a count of milliseconds in a u64 value
    Milliseconds(u64),
    /// Duration is represented as a count of seconds in a u64 value
    Seconds(u64),
}

/// The longest default that every language can hold: C++ counts nanoseconds in an `i64`, which is
/// the narrowest of its `std::chrono` duration, C#'s `TimeSpan` and Java's `Duration`
const MAX_DEFAULT_DURATION: Duration = Duration::from_nanos(i64::MAX.unsigned_abs());

/// check that a default, which each binding writes as its language's own type, fits in that type
pub(crate) fn check_default_duration(value: Duration) -> BindResult<()> {
    if value > MAX_DEFAULT_DURATION {
        return Err(BindingErrorVariant::DefaultDurationTooLong {
            value,
            max: MAX_DEFAULT_DURATION,
        }
        .into());
    }
    Ok(())
}

impl From<DurationValue> for Duration {
    fn from(x: DurationValue) -> Self {
        match x {
            DurationValue::Milliseconds(x) => Duration::from_millis(x),
            DurationValue::Seconds(x) => Duration::from_secs(x),
        }
    }
}

impl From<DurationValue> for DurationType {
    fn from(x: DurationValue) -> Self {
        match x {
            DurationValue::Milliseconds(_) => DurationType::Milliseconds,
            DurationValue::Seconds(_) => DurationType::Seconds,
        }
    }
}

impl DurationType {
    pub fn unit(&self) -> &'static str {
        match self {
            DurationType::Milliseconds => "milliseconds",
            DurationType::Seconds => "seconds",
        }
    }

    pub fn get_value_string(&self, duration: Duration) -> String {
        match self {
            DurationType::Milliseconds => {
                format!("{}", duration.as_millis())
            }
            DurationType::Seconds => {
                format!("{}", duration.as_secs())
            }
        }
    }
}

impl From<DurationType> for BasicType {
    fn from(x: DurationType) -> Self {
        BasicType::Duration(x)
    }
}

#[derive(Debug, Clone)]
pub struct Arg<T, D>
where
    T: Clone,
    D: DocReference,
{
    pub(crate) arg_type: T,
    pub(crate) name: Name,
    pub(crate) doc: DocString<D>,
}

impl<T> Arg<T, Unvalidated>
where
    T: Clone,
{
    pub(crate) fn validate(&self, lib: &LibraryFields) -> BindResult<Arg<T, Validated>> {
        Ok(Arg {
            arg_type: self.arg_type.clone(),
            name: self.name.clone(),
            doc: self.doc.validate(&self.name, lib)?,
        })
    }
}

impl<T, D> Arg<T, D>
where
    T: Clone,
    D: DocReference,
{
    pub(crate) fn new(arg_type: T, name: Name, doc: DocString<D>) -> Self {
        Self {
            arg_type,
            name,
            doc,
        }
    }
}

/// primitive types in most languages
#[non_exhaustive]
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Primitive {
    Bool,
    U8,
    S8,
    U16,
    S16,
    U32,
    S32,
    U64,
    S64,
    Float,
    Double,
}

/// same as primitive, but with a value
#[non_exhaustive]
#[derive(Debug, Copy, Clone)]
pub enum PrimitiveValue {
    Bool(bool),
    U8(u8),
    S8(i8),
    U16(u16),
    S16(i16),
    U32(u32),
    S32(i32),
    U64(u64),
    S64(i64),
    Float(f32),
    Double(f64),
}

impl From<PrimitiveValue> for Primitive {
    fn from(x: PrimitiveValue) -> Self {
        match x {
            PrimitiveValue::Bool(_) => Primitive::Bool,
            PrimitiveValue::U8(_) => Primitive::U8,
            PrimitiveValue::S8(_) => Primitive::S8,
            PrimitiveValue::U16(_) => Primitive::U16,
            PrimitiveValue::S16(_) => Primitive::S16,
            PrimitiveValue::U32(_) => Primitive::U32,
            PrimitiveValue::S32(_) => Primitive::S32,
            PrimitiveValue::U64(_) => Primitive::U64,
            PrimitiveValue::S64(_) => Primitive::S64,
            PrimitiveValue::Float(_) => Primitive::Float,
            PrimitiveValue::Double(_) => Primitive::Double,
        }
    }
}

impl PrimitiveValue {
    /// the number this value holds, or the bool it holds if it isn't a number
    pub(crate) fn number(self) -> Result<NumberValue, bool> {
        match self {
            PrimitiveValue::Bool(x) => Err(x),
            PrimitiveValue::U8(x) => Ok(NumberValue::U8(x)),
            PrimitiveValue::S8(x) => Ok(NumberValue::S8(x)),
            PrimitiveValue::U16(x) => Ok(NumberValue::U16(x)),
            PrimitiveValue::S16(x) => Ok(NumberValue::S16(x)),
            PrimitiveValue::U32(x) => Ok(NumberValue::U32(x)),
            PrimitiveValue::S32(x) => Ok(NumberValue::S32(x)),
            PrimitiveValue::U64(x) => Ok(NumberValue::U64(x)),
            PrimitiveValue::S64(x) => Ok(NumberValue::S64(x)),
            PrimitiveValue::Float(x) => Ok(NumberValue::Float(x)),
            PrimitiveValue::Double(x) => Ok(NumberValue::Double(x)),
        }
    }
}

/// Basic types are trivially copyable. They can be used
/// in almost any context within the API model
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BasicType {
    Primitive(Primitive),
    Duration(DurationType),
    Enum(Handle<Enum<Unvalidated>>),
}

impl From<Primitive> for BasicType {
    fn from(x: Primitive) -> Self {
        BasicType::Primitive(x)
    }
}

impl InitializerValidator for Primitive {
    fn validate_default_value(
        &self,
        value: &InitializerDefault,
    ) -> BindResult<ValidatedDefaultValue> {
        match self {
            Self::U8 => match value {
                InitializerDefault::Numeric(NumberValue::U8(x)) => Ok(NumberValue::U8(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "u8".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::S8 => match value {
                InitializerDefault::Numeric(NumberValue::S8(x)) => Ok(NumberValue::S8(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "i8".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::U16 => match value {
                InitializerDefault::Numeric(NumberValue::U16(x)) => Ok(NumberValue::U16(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "u16".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::S16 => match value {
                InitializerDefault::Numeric(NumberValue::S16(x)) => Ok(NumberValue::S16(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "i16".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::U32 => match value {
                InitializerDefault::Numeric(NumberValue::U32(x)) => Ok(NumberValue::U32(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "u32".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::S32 => match value {
                InitializerDefault::Numeric(NumberValue::S32(x)) => Ok(NumberValue::S32(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "i32".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::U64 => match value {
                InitializerDefault::Numeric(NumberValue::U64(x)) => Ok(NumberValue::U64(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "u64".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::S64 => match value {
                InitializerDefault::Numeric(NumberValue::S64(x)) => Ok(NumberValue::S64(*x).into()),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "i64".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::Float => match value {
                InitializerDefault::Numeric(NumberValue::Float(x)) => {
                    Ok(NumberValue::Float(*x).into())
                }
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "f32".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Self::Double => match value {
                InitializerDefault::Numeric(NumberValue::Double(x)) => {
                    Ok(NumberValue::Double(*x).into())
                }
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "f64".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            Primitive::Bool => match value {
                InitializerDefault::Bool(x) => Ok(ValidatedDefaultValue::Bool(*x)),
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "bool".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
        }
    }
}

impl InitializerValidator for BasicType {
    fn validate_default_value(
        &self,
        value: &InitializerDefault,
    ) -> BindResult<ValidatedDefaultValue> {
        match self {
            BasicType::Primitive(x) => x.validate_default_value(value),
            BasicType::Duration(dt) => match value {
                InitializerDefault::Duration(x) => {
                    check_default_duration(*x)?;
                    Ok(ValidatedDefaultValue::Duration(*dt, *x))
                }
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "Duration".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
            BasicType::Enum(handle) => match value {
                InitializerDefault::Enum(value) => {
                    handle.validate_contains_variant_name(value)?;
                    Ok(ValidatedDefaultValue::Enum(
                        handle.clone(),
                        Name::create(value)?,
                    ))
                }
                _ => Err(BindingErrorVariant::StructInitializerBadValueForType {
                    field_type: "Enum".to_string(),
                    value: value.clone(),
                }
                .into()),
            },
        }
    }
}

impl Primitive {
    /// get the string representation of the type used in the Rust for the C FFI
    pub(crate) fn get_c_rust_type(&self) -> &str {
        match self {
            Self::Bool => "bool",
            Self::U8 => "u8",
            Self::S8 => "i8",
            Self::U16 => "u16",
            Self::S16 => "i16",
            Self::U32 => "u32",
            Self::S32 => "i32",
            Self::U64 => "u64",
            Self::S64 => "i64",
            Self::Float => "f32",
            Self::Double => "f64",
        }
    }
}

impl BasicType {
    /// Both kinds of duration have the same type everywhere but in C
    pub(crate) fn is_same_argument_type(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Duration(_), Self::Duration(_)) => true,
            _ => self == other,
        }
    }

    /// get the string representation of the type used in the Rust for the C FFI
    pub(crate) fn get_c_rust_type(&self) -> &str {
        match self {
            Self::Primitive(x) => x.get_c_rust_type(),
            Self::Duration(_) => "u64",
            Self::Enum(_) => "std::os::raw::c_int",
        }
    }
}

pub(crate) trait TypeExtractor {
    fn get_basic_type(&self) -> Option<&BasicType>;

    fn get_duration_type(&self) -> Option<DurationType> {
        match self.get_basic_type() {
            Some(BasicType::Duration(x)) => Some(*x),
            _ => None,
        }
    }
}

impl TypeExtractor for FunctionArgStructField {
    fn get_basic_type(&self) -> Option<&BasicType> {
        match self {
            Self::Basic(x) => Some(x),
            _ => None,
        }
    }
}

impl TypeExtractor for FunctionReturnStructField {
    fn get_basic_type(&self) -> Option<&BasicType> {
        match self {
            Self::Basic(x) => Some(x),
            _ => None,
        }
    }
}

impl TypeExtractor for CallbackArgStructField {
    fn get_basic_type(&self) -> Option<&BasicType> {
        match self {
            Self::Basic(x) => Some(x),
            _ => None,
        }
    }
}

impl TypeExtractor for UniversalStructField {
    fn get_basic_type(&self) -> Option<&BasicType> {
        match self {
            Self::Basic(x) => Some(x),
            _ => None,
        }
    }
}
