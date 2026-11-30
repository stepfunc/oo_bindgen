use crate::backend::java::jni::conversion::JniSigType;
use crate::model::*;

/// Conversions from Rust to JNI types
///
/// Conversions assume that `_env: &mut jni::Env` is in scope and that they are in a function
/// returning `jni::errors::Result`.
pub(crate) trait MaybeConvertibleToJni {
    /// Possible conversion from Rust type to JNI type
    fn maybe_convert(&self, expr: &str) -> Option<String>;
}

/// trait to implement when the type always has a conversion
pub(crate) trait ConvertibleToJni {
    /// definite conversion from Rust type to JNI type
    fn convert(&self, expr: &str) -> String;
}

/// Blanket implementation for all types that have definite conversions
impl<T> MaybeConvertibleToJni for T
where
    T: ConvertibleToJni,
{
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        Some(self.convert(expr))
    }
}

impl ConvertibleToJni for DurationType {
    fn convert(&self, expr: &str) -> String {
        let method = match self {
            DurationType::Milliseconds => "from_rust_millis",
            DurationType::Seconds => "from_rust_seconds",
        };

        format!("crate::java::Duration::{method}(_env, {expr})?")
    }
}

impl<D> ConvertibleToJni for Handle<Enum<D>>
where
    D: DocReference,
{
    fn convert(&self, expr: &str) -> String {
        format!(
            "crate::enums::{}::to_jni(_env, {expr})?",
            self.name.camel_case()
        )
    }
}

impl ConvertibleToJni for StringType {
    fn convert(&self, expr: &str) -> String {
        format!("crate::util::string_to_jni(_env, {expr})?")
    }
}

impl MaybeConvertibleToJni for Primitive {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::U8 | Self::U16 | Self::U32 | Self::U64 => Some(self.convert_to_object(expr)),
            // JNI primitives are the Rust types
            Self::Bool
            | Self::S8
            | Self::S16
            | Self::S32
            | Self::S64
            | Self::Float
            | Self::Double => None,
        }
    }
}

impl MaybeConvertibleToJni for BasicType {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Primitive(x) => x.maybe_convert(expr),
            Self::Duration(x) => x.maybe_convert(expr),
            Self::Enum(x) => x.maybe_convert(expr),
        }
    }
}

impl Primitive {
    /// conversion to the boxed type used where Java needs an object, e.g. in a `List`
    pub(crate) fn convert_to_object(&self, expr: &str) -> String {
        format!("{}::boxed(_env, {expr})?", self.boxed_sig_type().rust())
    }
}

/// conversion of a possibly null pointer to a possibly null reference
fn convert_pointer(expr: &str, convert: impl FnOnce(&str) -> String) -> String {
    format!(
        "match unsafe {{ {expr}.as_ref() }} {{ Some(x) => {}, None => Default::default() }}",
        convert("*x")
    )
}

impl<T> ConvertibleToJni for UniversalDeclarationOr<T>
where
    T: StructFieldType,
{
    fn convert(&self, expr: &str) -> String {
        let rust = self.sig_type().rust();
        convert_pointer(expr, |x| format!("{rust}::to_jni(_env, &{x})?"))
    }
}

impl ConvertibleToJni for ClassDeclarationHandle {
    fn convert(&self, expr: &str) -> String {
        format!("{}::to_jni(_env, {expr})?", self.sig_type().rust())
    }
}

impl<D> ConvertibleToJni for Handle<AbstractIterator<D>>
where
    D: DocReference,
{
    fn convert(&self, expr: &str) -> String {
        format!("crate::iterators::{}(_env, {expr})?", self.iter_class.name)
    }
}

impl<T, D> ConvertibleToJni for Handle<Struct<T, D>>
where
    D: DocReference,
    T: StructFieldType,
{
    fn convert(&self, expr: &str) -> String {
        format!(
            "crate::structs::{}::to_jni(_env, &{expr})?",
            self.declaration.name().camel_case()
        )
    }
}

impl<T> ConvertibleToJni for UniversalOr<T>
where
    T: StructFieldType,
{
    fn convert(&self, expr: &str) -> String {
        match self {
            UniversalOr::Specific(x) => x.convert(expr),
            UniversalOr::Universal(x) => x.convert(expr),
        }
    }
}

impl MaybeConvertibleToJni for FunctionReturnStructField {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Basic(x) => x.maybe_convert(expr),
            Self::ClassRef(x) => x.maybe_convert(expr),
            Self::Struct(x) => x.maybe_convert(expr),
            Self::Iterator(x) => x.maybe_convert(expr),
        }
    }
}

impl MaybeConvertibleToJni for CallbackArgStructField {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Basic(x) => x.maybe_convert(expr),
            Self::Iterator(x) => x.maybe_convert(expr),
            Self::Struct(x) => x.maybe_convert(expr),
            Self::String(x) => x.maybe_convert(expr),
        }
    }
}

impl MaybeConvertibleToJni for UniversalStructField {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Basic(x) => x.maybe_convert(expr),
            Self::Struct(x) => x.maybe_convert(expr),
            Self::String(x) => x.maybe_convert(expr),
        }
    }
}

impl MaybeConvertibleToJni for CallbackArgument {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Basic(x) => x.maybe_convert(expr),
            Self::String(x) => x.maybe_convert(expr),
            Self::Iterator(x) => x.maybe_convert(expr),
            Self::Struct(x) => x.maybe_convert(expr),
            Self::Class(x) => x.maybe_convert(expr),
        }
    }
}

impl ConvertibleToJni for PrimitiveRef {
    fn convert(&self, expr: &str) -> String {
        convert_pointer(expr, |x| self.inner.convert_to_object(x))
    }
}

impl MaybeConvertibleToJni for FunctionReturnValue {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Basic(x) => x.maybe_convert(expr),
            Self::String(x) => x.maybe_convert(expr),
            Self::ClassRef(x) => x.maybe_convert(expr),
            Self::Struct(x) => x.maybe_convert(expr),
            Self::StructRef(x) => x.maybe_convert(expr),
            Self::PrimitiveRef(x) => x.maybe_convert(expr),
        }
    }
}

impl ConvertibleToJni for IteratorItemType {
    fn convert(&self, expr: &str) -> String {
        match self {
            IteratorItemType::Struct(x) => x.convert(expr),
            // list items are objects
            IteratorItemType::Primitive(x) => x.convert_to_object(expr),
        }
    }
}

impl MaybeConvertibleToJni for CallbackReturnValue {
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self {
            Self::Basic(x) => x.maybe_convert(expr),
            Self::Struct(x) => x.maybe_convert(expr),
        }
    }
}

impl<T, D> MaybeConvertibleToJni for OptionalReturnType<T, D>
where
    D: DocReference,
    T: Clone + MaybeConvertibleToJni,
{
    fn maybe_convert(&self, expr: &str) -> Option<String> {
        match self.get_value() {
            None => None,
            Some(return_type) => return_type.maybe_convert(expr),
        }
    }
}
