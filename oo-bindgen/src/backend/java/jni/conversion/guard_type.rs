use crate::model::*;

/// The value that keeps alive the data that a converted struct field points to
pub(crate) trait GuardType {
    /// type of the guard, if the field needs one
    fn guard_type(&self) -> Option<String> {
        None
    }

    /// the guard in the converted field `expr`
    fn guard_transform(&self, expr: &str) -> String {
        expr.to_string()
    }
}

/// name of the guard of a struct if any of its fields needs one
pub(crate) fn struct_guard<F, D>(structure: &Struct<F, D>) -> Option<String>
where
    F: StructFieldType + GuardType,
    D: DocReference,
{
    structure
        .fields
        .iter()
        .any(|x| x.field_type.guard_type().is_some())
        .then(|| format!("{}Guard", structure.name().camel_case()))
}

impl GuardType for BasicType {}

impl GuardType for AsynchronousInterface {}

impl GuardType for StringType {
    fn guard_type(&self) -> Option<String> {
        Some("jni::strings::JNIString".to_string())
    }
}

impl<T> GuardType for Handle<Struct<T, Unvalidated>>
where
    T: StructFieldType + GuardType,
{
    fn guard_type(&self) -> Option<String> {
        struct_guard(self)
    }

    fn guard_transform(&self, expr: &str) -> String {
        format!("{expr}.0")
    }
}

impl GuardType for UniversalOr<FunctionArgStructField> {
    fn guard_type(&self) -> Option<String> {
        match self {
            UniversalOr::Specific(x) => x.guard_type(),
            UniversalOr::Universal(x) => x.guard_type(),
        }
    }

    fn guard_transform(&self, expr: &str) -> String {
        match self {
            UniversalOr::Specific(x) => x.guard_transform(expr),
            UniversalOr::Universal(x) => x.guard_transform(expr),
        }
    }
}

impl GuardType for FunctionArgStructField {
    fn guard_type(&self) -> Option<String> {
        match self {
            FunctionArgStructField::Basic(x) => x.guard_type(),
            FunctionArgStructField::String(x) => x.guard_type(),
            FunctionArgStructField::Interface(x) => x.guard_type(),
            FunctionArgStructField::Struct(x) => x.guard_type(),
        }
    }

    fn guard_transform(&self, expr: &str) -> String {
        match self {
            FunctionArgStructField::Basic(x) => x.guard_transform(expr),
            FunctionArgStructField::String(x) => x.guard_transform(expr),
            FunctionArgStructField::Interface(x) => x.guard_transform(expr),
            FunctionArgStructField::Struct(x) => x.guard_transform(expr),
        }
    }
}

impl GuardType for UniversalStructField {
    fn guard_type(&self) -> Option<String> {
        match self {
            UniversalStructField::Basic(x) => x.guard_type(),
            UniversalStructField::Struct(x) => x.guard_type(),
            UniversalStructField::String(x) => x.guard_type(),
        }
    }

    fn guard_transform(&self, expr: &str) -> String {
        match self {
            UniversalStructField::Basic(x) => x.guard_transform(expr),
            UniversalStructField::Struct(x) => x.guard_transform(expr),
            UniversalStructField::String(x) => x.guard_transform(expr),
        }
    }
}
