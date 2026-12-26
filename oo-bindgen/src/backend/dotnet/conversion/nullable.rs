use crate::model::*;

/// The references that converting a value to native dereferences
pub(crate) trait NullableValues {
    /// C# expressions for each reference in the value `from`, including `from` itself, that the
    /// application could have left null. A struct comes before its fields, so that checking the
    /// expressions in order never dereferences a null
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String>;
}

impl<D> NullableValues for Handle<Interface<D>>
where
    D: DocReference,
{
    fn nullable_values(&self, from: &str, _lib: &Library) -> Vec<String> {
        match self.mode {
            InterfaceCategory::Synchronous | InterfaceCategory::Asynchronous => {
                vec![from.to_string()]
            }
            // the generated method creates it
            InterfaceCategory::Future => Vec::new(),
        }
    }
}

impl NullableValues for FunctionArgStructField {
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            FunctionArgStructField::Basic(_) => Vec::new(),
            FunctionArgStructField::String(_) => vec![from.to_string()],
            FunctionArgStructField::Interface(x) => x.inner.nullable_values(from, lib),
            FunctionArgStructField::Struct(x) => x.nullable_values(from, lib),
        }
    }
}

impl NullableValues for UniversalStructField {
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            UniversalStructField::Basic(_) => Vec::new(),
            UniversalStructField::String(_) => vec![from.to_string()],
            UniversalStructField::Struct(x) => x.nullable_values(from, lib),
        }
    }
}

impl NullableValues for UniversalOr<FunctionArgStructField> {
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            UniversalOr::Specific(x) => x.nullable_values(from, lib),
            UniversalOr::Universal(x) => x.nullable_values(from, lib),
        }
    }
}

impl<T, D> NullableValues for Handle<Struct<T, D>>
where
    D: DocReference,
    T: StructFieldType + NullableValues,
{
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String> {
        let fields = self.fields().flat_map(|field| {
            let field_name = format!("{from}.{}", field.name.camel_case());
            field.field_type.nullable_values(&field_name, lib)
        });
        std::iter::once(from.to_string()).chain(fields).collect()
    }
}

impl NullableValues for StructDeclarationHandle {
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String> {
        match lib.structs().find(|x| x.declaration() == *self) {
            Some(StructType::FunctionArg(x)) => x.nullable_values(from, lib),
            Some(StructType::Universal(x)) => x.nullable_values(from, lib),
            // never function arguments
            Some(StructType::FunctionReturn(_) | StructType::CallbackArg(_)) | None => {
                vec![from.to_string()]
            }
        }
    }
}

impl NullableValues for FunctionArgument {
    fn nullable_values(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            FunctionArgument::Basic(_) => Vec::new(),
            FunctionArgument::String(_)
            | FunctionArgument::Collection(_)
            | FunctionArgument::ClassRef(_) => vec![from.to_string()],
            FunctionArgument::Struct(x) => x.nullable_values(from, lib),
            FunctionArgument::StructRef(x) => x.inner.nullable_values(from, lib),
            FunctionArgument::Interface(x) => x.nullable_values(from, lib),
        }
    }
}
