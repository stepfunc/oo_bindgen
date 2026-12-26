use crate::model::*;

/// Types that can be used as a callback argument struct
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum CallbackArgStructField {
    Basic(BasicType),
    String(StringType),
    Iterator(AbstractIteratorHandle),
    Struct(UniversalOr<CallbackArgStructField>),
}

pub type CallbackArgStructHandle = Handle<Struct<CallbackArgStructField, Unvalidated>>;

impl StructFieldType for CallbackArgStructField {
    fn is_same_argument_type(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Basic(x), Self::Basic(y)) => x.is_same_argument_type(y),
            _ => self == other,
        }
    }

    fn create_struct_type(
        v: Handle<Struct<CallbackArgStructField, Unvalidated>>,
    ) -> StructType<Unvalidated> {
        StructType::CallbackArg(v)
    }
}

impl InitializerValidator for CallbackArgStructField {
    fn validate_default_value(
        &self,
        value: &InitializerDefault,
    ) -> BindResult<ValidatedDefaultValue> {
        match self {
            CallbackArgStructField::Basic(x) => x.validate_default_value(value),
            CallbackArgStructField::Iterator(x) => x.validate_default_value(value),
            CallbackArgStructField::Struct(x) => match x {
                UniversalOr::Specific(x) => x.validate_default_value(value),
                UniversalOr::Universal(x) => x.validate_default_value(value),
            },
            CallbackArgStructField::String(x) => x.validate_default_value(value),
        }
    }
}

impl From<Primitive> for CallbackArgStructField {
    fn from(x: Primitive) -> Self {
        Self::Basic(x.into())
    }
}

impl From<BasicType> for CallbackArgStructField {
    fn from(x: BasicType) -> Self {
        CallbackArgStructField::Basic(x)
    }
}

impl From<StringType> for CallbackArgStructField {
    fn from(x: StringType) -> Self {
        Self::String(x)
    }
}

impl From<Handle<Enum<Unvalidated>>> for CallbackArgStructField {
    fn from(x: Handle<Enum<Unvalidated>>) -> Self {
        CallbackArgStructField::Basic(BasicType::Enum(x))
    }
}

impl From<DurationType> for CallbackArgStructField {
    fn from(x: DurationType) -> Self {
        CallbackArgStructField::Basic(BasicType::Duration(x))
    }
}

impl From<AbstractIteratorHandle> for CallbackArgStructField {
    fn from(x: AbstractIteratorHandle) -> Self {
        CallbackArgStructField::Iterator(x)
    }
}

impl From<CallbackArgStructHandle> for CallbackArgStructField {
    fn from(x: CallbackArgStructHandle) -> Self {
        CallbackArgStructField::Struct(x.into())
    }
}
