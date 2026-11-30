use std::collections::BTreeMap;

use crate::backend::*;
use crate::model::*;

/// A type as it appears in the signatures given to `bind_java_type!` and `native_method!`
pub(crate) enum SigType {
    /// JNI primitive, e.g. `jint`
    Primitive(&'static str),
    /// reference type that the `jni` crate binds itself, e.g. `JString`
    Builtin(&'static str),
    /// Java type that the generated `java` module binds
    Java {
        rust: &'static str,
        java: &'static str,
    },
    /// type defined by the library, bound in the named module of the generated code
    Library { module: &'static str, name: Name },
}

impl SigType {
    fn library(module: &'static str, name: &Name) -> Self {
        Self::Library {
            module,
            name: name.clone(),
        }
    }

    pub(crate) fn is_primitive(&self) -> bool {
        matches!(self, Self::Primitive(_))
    }

    /// path of the Rust type in generated code outside of macro signatures
    pub(crate) fn rust_path(&self) -> String {
        match self {
            Self::Primitive(x) => format!("jni::sys::{x}"),
            Self::Builtin(x) => format!("jni::objects::{x}"),
            _ => self.rust(),
        }
    }

    /// Rust type in the signatures of `bind_java_type!` and `native_method!`
    pub(crate) fn rust(&self) -> String {
        match self {
            Self::Primitive(x) | Self::Builtin(x) => x.to_string(),
            Self::Java { rust, .. } => format!("crate::java::{rust}"),
            Self::Library { module, name } => format!("crate::{module}::{}", name.camel_case()),
        }
    }

    /// Java class that the Rust type must be mapped to with a `type_map`
    fn mapping(&self, package: &str) -> Option<String> {
        match self {
            Self::Primitive(_) | Self::Builtin(_) => None,
            Self::Java { java, .. } => Some(java.to_string()),
            Self::Library { name, .. } => Some(format!("{package}.{}", name.camel_case())),
        }
    }
}

/// The `type_map` of a binding: each Rust type it uses mapped to its Java class
pub(crate) struct TypeMap<'a> {
    package: &'a str,
    /// path of the bound type, which the macro maps itself
    own: String,
    entries: BTreeMap<String, String>,
}

impl<'a> TypeMap<'a> {
    pub(crate) fn new(package: &'a str, own: String) -> Self {
        Self {
            package,
            own,
            entries: BTreeMap::new(),
        }
    }

    /// record that the binding uses the type, returning the type's Rust path
    pub(crate) fn add(&mut self, sig: &SigType) -> String {
        let rust = sig.rust();
        if rust == self.own {
            // the macro maps the bound type by its bare name
            return match rust.rsplit_once("::") {
                Some((_, name)) => name.to_string(),
                None => rust,
            };
        }
        if let Some(java) = sig.mapping(self.package) {
            self.entries.insert(rust.clone(), java);
        }
        rust
    }

    pub(crate) fn write(&self, f: &mut dyn Printer) -> FormattingResult<()> {
        if self.entries.is_empty() {
            return Ok(());
        }
        f.writeln("type_map = {")?;
        indented(f, |f| {
            for (rust, java) in &self.entries {
                f.writeln(&format!("{rust} => \"{java}\","))?;
            }
            Ok(())
        })?;
        f.writeln("},")
    }
}

pub(crate) trait JniSigType {
    fn sig_type(&self) -> SigType;
}

impl Primitive {
    /// Rust and Java names of the boxed type used where Java needs an object, e.g. in a `List`
    pub(crate) fn boxed_java_type(&self) -> (&'static str, &'static str) {
        match self {
            Self::Bool => ("Boolean", "java.lang.Boolean"),
            Self::S8 => ("Byte", "java.lang.Byte"),
            Self::S16 => ("Short", "java.lang.Short"),
            Self::S32 => ("Integer", "java.lang.Integer"),
            Self::S64 => ("Long", "java.lang.Long"),
            Self::Float => ("Float", "java.lang.Float"),
            Self::Double => ("Double", "java.lang.Double"),
            Self::U8 => ("UByte", "org.joou.UByte"),
            Self::U16 => ("UShort", "org.joou.UShort"),
            Self::U32 => ("UInteger", "org.joou.UInteger"),
            Self::U64 => ("ULong", "org.joou.ULong"),
        }
    }

    pub(crate) fn boxed_sig_type(&self) -> SigType {
        let (rust, java) = self.boxed_java_type();
        SigType::Java { rust, java }
    }
}

impl JniSigType for Primitive {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Bool => SigType::Primitive("jboolean"),
            Self::S8 => SigType::Primitive("jbyte"),
            Self::S16 => SigType::Primitive("jshort"),
            Self::S32 => SigType::Primitive("jint"),
            Self::S64 => SigType::Primitive("jlong"),
            Self::Float => SigType::Primitive("jfloat"),
            Self::Double => SigType::Primitive("jdouble"),
            Self::U8 | Self::U16 | Self::U32 | Self::U64 => self.boxed_sig_type(),
        }
    }
}

impl JniSigType for DurationType {
    fn sig_type(&self) -> SigType {
        SigType::Java {
            rust: "Duration",
            java: "java.time.Duration",
        }
    }
}

const LIST: SigType = SigType::Java {
    rust: "List",
    java: "java.util.List",
};

impl<D> JniSigType for Handle<Enum<D>>
where
    D: DocReference,
{
    fn sig_type(&self) -> SigType {
        SigType::library("enums", &self.name)
    }
}

impl JniSigType for BasicType {
    fn sig_type(&self) -> SigType {
        match self {
            BasicType::Primitive(x) => x.sig_type(),
            BasicType::Duration(x) => x.sig_type(),
            BasicType::Enum(x) => x.sig_type(),
        }
    }
}

impl JniSigType for StringType {
    fn sig_type(&self) -> SigType {
        SigType::Builtin("JString")
    }
}

impl JniSigType for CollectionHandle {
    fn sig_type(&self) -> SigType {
        LIST
    }
}

impl JniSigType for AbstractIteratorHandle {
    fn sig_type(&self) -> SigType {
        LIST
    }
}

impl JniSigType for ClassDeclarationHandle {
    fn sig_type(&self) -> SigType {
        SigType::library("classes", &self.name)
    }
}

impl JniSigType for InterfaceHandle {
    fn sig_type(&self) -> SigType {
        SigType::library("interfaces", &self.name)
    }
}

impl JniSigType for AsynchronousInterface {
    fn sig_type(&self) -> SigType {
        self.inner.sig_type()
    }
}

impl<T> JniSigType for UniversalOr<T>
where
    T: StructFieldType,
{
    fn sig_type(&self) -> SigType {
        SigType::library("structs", self.name())
    }
}

impl<T, D> JniSigType for Handle<Struct<T, D>>
where
    T: StructFieldType,
    D: DocReference,
{
    fn sig_type(&self) -> SigType {
        SigType::library("structs", self.name())
    }
}

impl<T> JniSigType for TypedStructDeclaration<T> {
    fn sig_type(&self) -> SigType {
        SigType::library("structs", self.name())
    }
}

impl<T> JniSigType for UniversalDeclarationOr<T>
where
    T: StructFieldType,
{
    fn sig_type(&self) -> SigType {
        SigType::library("structs", &self.untyped().name)
    }
}

impl JniSigType for PrimitiveRef {
    fn sig_type(&self) -> SigType {
        self.inner.boxed_sig_type()
    }
}

impl JniSigType for FunctionArgument {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::String(x) => x.sig_type(),
            Self::Collection(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
            Self::StructRef(x) => x.sig_type(),
            Self::ClassRef(x) => x.sig_type(),
            Self::Interface(x) => x.sig_type(),
        }
    }
}

impl JniSigType for FunctionReturnValue {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::PrimitiveRef(x) => x.sig_type(),
            Self::String(x) => x.sig_type(),
            Self::ClassRef(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
            Self::StructRef(x) => x.sig_type(),
        }
    }
}

impl JniSigType for CallbackArgument {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::String(x) => x.sig_type(),
            Self::Iterator(x) => x.sig_type(),
            Self::Class(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
        }
    }
}

impl JniSigType for CallbackReturnValue {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
        }
    }
}

impl JniSigType for FunctionArgStructField {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::String(x) => x.sig_type(),
            Self::Interface(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
        }
    }
}

impl JniSigType for FunctionReturnStructField {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::ClassRef(x) => x.sig_type(),
            Self::Iterator(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
        }
    }
}

impl JniSigType for CallbackArgStructField {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::Iterator(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
            Self::String(x) => x.sig_type(),
        }
    }
}

impl JniSigType for UniversalStructField {
    fn sig_type(&self) -> SigType {
        match self {
            Self::Basic(x) => x.sig_type(),
            Self::Struct(x) => x.sig_type(),
            Self::String(x) => x.sig_type(),
        }
    }
}
