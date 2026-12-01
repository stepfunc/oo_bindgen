use crate::model::*;

/// Trait used for converting types from JNI to Rust
///
/// Conversion happens in two phases:
///
/// 1) `to_rust` is called to do a primary conversion from the JNI type to the Rust type. If a
///    conversion is required, it will frequently be used to shadow the variable.
///
/// 2) `call_site` is called to do a secondary conversion to extract the final type passed to
///    the native function. This is generally used to get an inner type from some RAII type, e.g.
///    a string guard.
///
/// Conversions assume that `_env: &mut jni::Env` is in scope and that they are in a function
/// returning `jni::errors::Result`.
pub(crate) trait ConvertibleToRust {
    /// Optionally, convert an expression (variable) to a primary type
    /// This usually takes the form of a shadowed variable
    ///
    /// **note:** primitives are unboxed, unlike the items of a Java list
    fn to_rust(&self, expr: &str) -> Option<String>;

    /// Convert an expression to the type passed to the native function
    fn call_site(&self, expr: &str) -> String {
        expr.to_string()
    }
}

/// conversion of a bound Java type with a `to_rust` method
fn bound_to_rust(expr: &str) -> Option<String> {
    Some(format!("{expr}.to_rust(_env)?"))
}

impl ConvertibleToRust for StringType {
    fn to_rust(&self, expr: &str) -> Option<String> {
        Some(format!("crate::util::string_to_rust(_env, &{expr})?"))
    }

    fn call_site(&self, expr: &str) -> String {
        format!("{expr}.as_ptr()")
    }
}

impl ConvertibleToRust for Primitive {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            Primitive::U8 | Primitive::U16 | Primitive::U32 | Primitive::U64 => {
                Some(format!("{expr}.unbox(_env)?"))
            }
            // JNI primitives are the Rust types
            Primitive::Bool
            | Primitive::S8
            | Primitive::S16
            | Primitive::S32
            | Primitive::S64
            | Primitive::Float
            | Primitive::Double => None,
        }
    }
}

impl ConvertibleToRust for DurationType {
    fn to_rust(&self, expr: &str) -> Option<String> {
        Some(match self {
            DurationType::Milliseconds => format!("{expr}.to_rust_millis(_env)?"),
            DurationType::Seconds => format!("{expr}.to_rust_seconds(_env)?"),
        })
    }
}

impl ConvertibleToRust for Handle<Enum<Unvalidated>> {
    fn to_rust(&self, expr: &str) -> Option<String> {
        bound_to_rust(expr)
    }
}

impl ConvertibleToRust for BasicType {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            BasicType::Primitive(x) => x.to_rust(expr),
            BasicType::Duration(x) => x.to_rust(expr),
            BasicType::Enum(x) => x.to_rust(expr),
        }
    }

    fn call_site(&self, expr: &str) -> String {
        match self {
            BasicType::Primitive(x) => x.call_site(expr),
            BasicType::Duration(x) => x.call_site(expr),
            BasicType::Enum(x) => x.call_site(expr),
        }
    }
}

impl ConvertibleToRust for CollectionHandle {
    fn to_rust(&self, expr: &str) -> Option<String> {
        // the guard of the native collection, filled from the list
        Some(format!(
            "crate::collections::{}(_env, &{expr})?",
            self.collection_class.name,
        ))
    }

    fn call_site(&self, expr: &str) -> String {
        // use the inner native collection type for the function call
        format!("*{expr}")
    }
}

impl ConvertibleToRust for AsynchronousInterface {
    fn to_rust(&self, expr: &str) -> Option<String> {
        self.inner.to_rust(expr)
    }

    fn call_site(&self, expr: &str) -> String {
        self.inner.call_site(expr)
    }
}

impl ConvertibleToRust for InterfaceHandle {
    fn to_rust(&self, expr: &str) -> Option<String> {
        bound_to_rust(expr)
    }
}

impl ConvertibleToRust for FunctionArgStructDeclaration {
    fn to_rust(&self, expr: &str) -> Option<String> {
        bound_to_rust(expr)
    }

    fn call_site(&self, expr: &str) -> String {
        // borrow the converted struct, there is an implicit conversion to *mut
        format!("&{expr}.1")
    }
}

impl<T> ConvertibleToRust for Handle<Struct<T, Unvalidated>>
where
    T: StructFieldType,
{
    fn to_rust(&self, expr: &str) -> Option<String> {
        bound_to_rust(expr)
    }

    fn call_site(&self, expr: &str) -> String {
        format!("{expr}.1")
    }
}

impl ConvertibleToRust for UniversalOr<FunctionArgStructField> {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            UniversalOr::Specific(x) => x.to_rust(expr),
            UniversalOr::Universal(x) => x.to_rust(expr),
        }
    }

    fn call_site(&self, expr: &str) -> String {
        match self {
            UniversalOr::Specific(x) => x.call_site(expr),
            UniversalOr::Universal(x) => x.call_site(expr),
        }
    }
}

impl ConvertibleToRust for ClassDeclarationHandle {
    fn to_rust(&self, expr: &str) -> Option<String> {
        Some(format!("{expr}.pointer(_env)? as *mut _"))
    }
}

impl ConvertibleToRust for FunctionArgument {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            FunctionArgument::Basic(x) => x.to_rust(expr),
            FunctionArgument::String(x) => x.to_rust(expr),
            FunctionArgument::Collection(x) => x.to_rust(expr),
            FunctionArgument::Struct(x) => x.to_rust(expr),
            FunctionArgument::StructRef(x) => x.to_rust(expr),
            FunctionArgument::ClassRef(x) => x.to_rust(expr),
            FunctionArgument::Interface(x) => x.to_rust(expr),
        }
    }

    fn call_site(&self, expr: &str) -> String {
        match self {
            FunctionArgument::Basic(x) => x.call_site(expr),
            FunctionArgument::String(x) => x.call_site(expr),
            FunctionArgument::Collection(x) => x.call_site(expr),
            FunctionArgument::Struct(x) => x.call_site(expr),
            FunctionArgument::StructRef(x) => x.call_site(expr),
            FunctionArgument::ClassRef(x) => x.call_site(expr),
            FunctionArgument::Interface(x) => x.call_site(expr),
        }
    }
}

impl ConvertibleToRust for CallbackReturnValue {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            CallbackReturnValue::Basic(x) => x.to_rust(expr),
            CallbackReturnValue::Struct(x) => x.to_rust(expr),
        }
    }

    fn call_site(&self, expr: &str) -> String {
        match self {
            CallbackReturnValue::Basic(x) => x.call_site(expr),
            CallbackReturnValue::Struct(x) => x.call_site(expr),
        }
    }
}

impl ConvertibleToRust for FunctionArgStructField {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            FunctionArgStructField::Basic(x) => x.to_rust(expr),
            FunctionArgStructField::String(x) => x.to_rust(expr),
            FunctionArgStructField::Interface(x) => x.to_rust(expr),
            FunctionArgStructField::Struct(x) => x.to_rust(expr),
        }
    }

    fn call_site(&self, expr: &str) -> String {
        match self {
            FunctionArgStructField::Basic(x) => x.call_site(expr),
            FunctionArgStructField::String(x) => x.call_site(expr),
            FunctionArgStructField::Interface(x) => x.call_site(expr),
            FunctionArgStructField::Struct(x) => x.call_site(expr),
        }
    }
}

impl ConvertibleToRust for UniversalStructField {
    fn to_rust(&self, expr: &str) -> Option<String> {
        match self {
            UniversalStructField::Basic(x) => x.to_rust(expr),
            UniversalStructField::Struct(x) => x.to_rust(expr),
            UniversalStructField::String(x) => x.to_rust(expr),
        }
    }

    fn call_site(&self, expr: &str) -> String {
        match self {
            UniversalStructField::Basic(x) => x.call_site(expr),
            UniversalStructField::Struct(x) => x.call_site(expr),
            UniversalStructField::String(x) => x.call_site(expr),
        }
    }
}
