use crate::backend::dotnet::ENUM_CHECK_CLASSNAME;
use crate::model::*;

/// Checks that a value can be converted to native, which the application could have given a null
/// reference or an integer cast to an enum
pub(crate) trait Checks {
    /// C# statements that throw if the value `from`, or anything inside it, is null or an
    /// undefined enum value. A struct is checked before its fields, so no statement dereferences a
    /// null
    ///
    /// An exception takes its parameter name from the checked expression, such as
    /// `config.Password`.
    fn checks(&self, from: &str, lib: &Library) -> Vec<String>;
}

fn null_check(value: &str) -> String {
    format!("global::System.ArgumentNullException.ThrowIfNull({value});")
}

impl Checks for BasicType {
    fn checks(&self, from: &str, _lib: &Library) -> Vec<String> {
        match self {
            BasicType::Primitive(_) | BasicType::Duration(_) => Vec::new(),
            BasicType::Enum(_) => {
                vec![format!("{ENUM_CHECK_CLASSNAME}.ThrowIfUndefined({from});")]
            }
        }
    }
}

impl<D> Checks for Handle<Interface<D>>
where
    D: DocReference,
{
    fn checks(&self, from: &str, _lib: &Library) -> Vec<String> {
        match self.mode {
            InterfaceCategory::Synchronous | InterfaceCategory::Asynchronous => {
                vec![null_check(from)]
            }
            // the generated method creates it
            InterfaceCategory::Future => Vec::new(),
        }
    }
}

impl Checks for FunctionArgStructField {
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            FunctionArgStructField::Basic(x) => x.checks(from, lib),
            FunctionArgStructField::String(_) => vec![null_check(from)],
            FunctionArgStructField::Interface(x) => x.inner.checks(from, lib),
            FunctionArgStructField::Struct(x) => x.checks(from, lib),
        }
    }
}

impl Checks for UniversalStructField {
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            UniversalStructField::Basic(x) => x.checks(from, lib),
            UniversalStructField::String(_) => vec![null_check(from)],
            UniversalStructField::Struct(x) => x.checks(from, lib),
        }
    }
}

impl Checks for UniversalOr<FunctionArgStructField> {
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            UniversalOr::Specific(x) => x.checks(from, lib),
            UniversalOr::Universal(x) => x.checks(from, lib),
        }
    }
}

impl<T, D> Checks for Handle<Struct<T, D>>
where
    D: DocReference,
    T: StructFieldType + Checks,
{
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        let fields = self.fields().flat_map(|field| {
            let field_name = format!("{from}.{}", field.name.camel_case());
            field.field_type.checks(&field_name, lib)
        });
        std::iter::once(null_check(from)).chain(fields).collect()
    }
}

impl Checks for StructDeclarationHandle {
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        match lib.structs().find(|x| x.declaration() == *self) {
            Some(StructType::FunctionArg(x)) => x.checks(from, lib),
            Some(StructType::Universal(x)) => x.checks(from, lib),
            // never function arguments
            Some(StructType::FunctionReturn(_) | StructType::CallbackArg(_)) | None => {
                vec![null_check(from)]
            }
        }
    }
}

impl Checks for FunctionArgument {
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            FunctionArgument::Basic(x) => x.checks(from, lib),
            FunctionArgument::String(_)
            | FunctionArgument::Collection(_)
            | FunctionArgument::ClassRef(_) => vec![null_check(from)],
            FunctionArgument::Struct(x) => x.checks(from, lib),
            FunctionArgument::StructRef(x) => x.inner.checks(from, lib),
            FunctionArgument::Interface(x) => x.checks(from, lib),
        }
    }
}

impl Checks for CallbackReturnValue {
    fn checks(&self, from: &str, lib: &Library) -> Vec<String> {
        match self {
            CallbackReturnValue::Basic(x) => x.checks(from, lib),
            CallbackReturnValue::Struct(x) => x.checks(from, lib),
        }
    }
}
