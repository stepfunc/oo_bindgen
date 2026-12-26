use std::fmt::Formatter;
use std::time::Duration;

use thiserror::Error;

use crate::model::*;

pub type BindResult<T> = Result<T, BindingError>;

#[derive(Debug)]
pub struct BindingError {
    pub(crate) inner: BindingErrorVariant,
}

impl From<BindingErrorVariant> for BindingError {
    fn from(x: BindingErrorVariant) -> Self {
        BindingError { inner: x }
    }
}

impl std::fmt::Display for BindingError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.inner)
    }
}

impl std::error::Error for BindingError {}

#[derive(Error, Debug)]
pub(crate) enum BindingErrorVariant {
    // ---------------- global errors -----------------------------------
    #[error("Symbol '{}' already used in the library", name)]
    SymbolAlreadyUsed { name: Name },
    #[error("Item '{}' is not part of this library", name)]
    NotPartOfThisLibrary { name: Name },
    // ---------------- name errors -----------------------------------
    #[error("'{}'", err)]
    BadName { err: BadName },
    // ---------------- documentation errors --------------------------
    #[error("Documentation of '{}' was already defined", symbol_name)]
    DocAlreadyDefined { symbol_name: Name },
    #[error("Documentation of '{}' was not defined", symbol_name)]
    DocNotDefined { symbol_name: Name },
    #[error(
        "Documentation of '{}' contains an argument reference to '{}' which is not valid in this context",
        symbol_name,
        ref_name
    )]
    DocInvalidArgumentContext {
        symbol_name: String,
        ref_name: String,
    },
    #[error(
        "Documentation of '{}' references '{}' which does not exist",
        symbol_name,
        ref_name
    )]
    DocInvalidReference {
        symbol_name: String,
        ref_name: String,
    },
    #[error(
        "Documentation of '{}' contains '{}', which is not a valid reference",
        symbol_name,
        text
    )]
    DocMalformedReference { symbol_name: String, text: String },
    // Documentation error
    #[error("Invalid documentation string")]
    InvalidDocString,
    // ---------------- class definition errors -----------------------
    #[error("Class '{}' was already defined", handle.name)]
    ClassAlreadyDefined { handle: ClassDeclarationHandle },
    #[error("Constructor for class '{}' was already defined", handle.name)]
    ConstructorAlreadyDefined { handle: ClassDeclarationHandle },
    #[error("Destructor for class '{}' was already defined", handle.name)]
    DestructorAlreadyDefined { handle: ClassDeclarationHandle },
    #[error("Member '{}' is associated with class '{}' but was added to '{}'", name, declared.name, added_to.name)]
    ClassMemberWrongAssociatedClass {
        name: Name,
        declared: ClassDeclarationHandle,
        added_to: ClassDeclarationHandle,
    },
    #[error("Method name '{}' contains the name of the owning class '{}'", class.name, method_name)]
    BadMethodName {
        class: ClassDeclarationHandle,
        method_name: Name,
    },
    #[error(
        "Class '{}' has a constructor but no destructor, so nothing would free its instances",
        handle.name
    )]
    ConstructorWithoutDestructor { handle: ClassDeclarationHandle },
    // ----------------- constant definition errors -------------------
    #[error(
        "ConstantSet '{}' already contains constant name  '{}'",
        set_name,
        constant_name
    )]
    ConstantNameAlreadyUsed { set_name: Name, constant_name: Name },
    // ----------------- enum errors -------------------
    #[error("Enum '{}' does not contain a variant named '{}'", name, variant_name)]
    UnknownEnumVariant { name: Name, variant_name: String },
    #[error(
        "Enum '{}' already contains a variant with name '{}'",
        name,
        variant_name
    )]
    DuplicateEnumVariantName { name: Name, variant_name: String },
    #[error(
        "Enum '{}' already contains a variant with value '{}'",
        name,
        variant_value
    )]
    DuplicateEnumVariantValue { name: Name, variant_value: i32 },
    // ----------------- function errors -------------------
    #[error("Return type of native function '{}' was already defined", func_name)]
    ReturnTypeAlreadyDefined { func_name: Name },
    #[error(
        "Function '{}' already has an error type specified: '{}'",
        function,
        error_type
    )]
    ErrorTypeAlreadyDefined { function: Name, error_type: Name },
    #[error(
        "The error type of exception '{}' already has a null error, so '{}' can't be another",
        exception,
        null_error
    )]
    NullErrorAlreadyDefined { exception: Name, null_error: Name },
    // ----------------- interface errors -------------------
    #[error(
        "Symbol '{}' is reserved and cannot be used as an interface method name",
        name
    )]
    InterfaceMethodWithReservedName { name: Name },
    #[error(
        "Interface '{}' already has callback with the name '{}'",
        interface_name,
        callback_name
    )]
    InterfaceDuplicateCallbackName {
        interface_name: Name,
        callback_name: Name,
    },
    #[error(
        "Callback '{}' of interface '{}' returns a value but has no fallback; declare one with fallback_on_failure() or returns_with_default()",
        callback_name,
        interface_name
    )]
    CallbackWithoutFallback {
        interface_name: Name,
        callback_name: Name,
    },
    #[error(
        "Fallback of callback '{}' must have the callback's return type, declared beforehand",
        callback_name
    )]
    CallbackFallbackTypeMismatch { callback_name: Name },
    #[error(
        "Callback '{}' already has a fallback or a default return value",
        callback_name
    )]
    CallbackFallbackAlreadyDefined { callback_name: Name },
    #[error(
        "Callback '{}' can't return struct '{}', or a struct that contains it, since it has a string: nothing would own the string once the callback returns",
        callback_name,
        struct_name
    )]
    CallbackReturnsStructWithString {
        callback_name: Name,
        struct_name: Name,
    },
    #[error(
        "Callback '{}' can't return opaque struct '{}', or a struct that contains it, since bindings can't construct it as a default or fallback",
        callback_name,
        struct_name
    )]
    CallbackReturnsOpaqueStruct {
        callback_name: Name,
        struct_name: Name,
    },
    #[error(
        "Function '{}' can't return struct '{}' by reference: only an iterator's next function can",
        function_name,
        struct_name
    )]
    FunctionReturnsStructReference {
        function_name: Name,
        struct_name: Name,
    },
    #[error(
        "Function '{}' can't take struct '{}' by reference, since it holds a callback interface that nothing would release",
        function_name,
        struct_name
    )]
    StructReferenceHoldsInterface {
        function_name: Name,
        struct_name: Name,
    },
    #[error(
        "Symbol '{}' is reserved and cannot be used as a callback argument name",
        name
    )]
    CallbackMethodArgumentWithReservedName { name: Name },
    #[error(
        "Initializer '{}' does not exist within struct '{}'",
        name,
        struct_name
    )]
    InitializerDoesNotExist {
        name: &'static str,
        struct_name: Name,
    },
    #[error(
        "Initializer '{}' within struct '{}' is not parameterless",
        name,
        struct_name
    )]
    InitializerNotParameterless {
        name: &'static str,
        struct_name: Name,
    },

    // ----------------- struct errors -------------------
    #[error("Native struct '{}' was already defined", handle.name)]
    StructAlreadyDefined { handle: StructDeclarationHandle },
    #[error(
        "Struct '{}' has no fields, which C doesn't allow and C++ and Rust disagree on the size of",
        name
    )]
    StructHasNoFields { name: Name },
    #[error(
        "Initializer field type '{}' doesn't match value '{:?}",
        field_type,
        value
    )]
    StructInitializerBadValueForType {
        field_type: String,
        value: InitializerDefault,
    },
    #[error(
        "Default duration {:?} is longer than {:?}, the longest that std::chrono holds in nanoseconds",
        value,
        max
    )]
    DefaultDurationTooLong { value: Duration, max: Duration },
    #[error(
        "Initializer contains a default struct field but struct '{}' doesn't have a default initializer",
        struct_name
    )]
    StructInitializerStructFieldWithoutDefaultInitializer { struct_name: String },
    #[error("Native struct '{}' already contains field with name '{}'", handle.name, field_name)]
    StructFieldDuplicateName {
        handle: StructDeclarationHandle,
        field_name: Name,
    },
    #[error(
        "Struct '{}' already contains an initializer with the name '{}'",
        struct_name,
        initializer_name
    )]
    StructInitializerDuplicateName {
        struct_name: Name,
        initializer_name: Name,
    },
    #[error(
        "Initializer field '{}' doesn't exist within struct '{}",
        field_name,
        struct_name
    )]
    StructInitializerUnknownField { struct_name: Name, field_name: Name },
    #[error(
        "Duplicate initializer field default '{}' in struct '{}",
        field_name,
        struct_name
    )]
    StructInitializerDuplicateField { struct_name: Name, field_name: Name },
    #[error(
        "Struct ({}) initializer {} takes the same argument types as initializer {}, so their constructors would be the same",
        struct_name,
        this_initializer,
        other_initializer
    )]
    StructDuplicateInitializerArgs {
        struct_name: Name,
        this_initializer: Name,
        other_initializer: Name,
    },
}

impl From<BadName> for BindingError {
    fn from(err: BadName) -> Self {
        BindingErrorVariant::BadName { err }.into()
    }
}
