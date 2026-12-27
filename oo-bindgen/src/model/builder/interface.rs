use std::collections::HashSet;

use crate::model::*;

pub struct InterfaceBuilder<'a> {
    lib: &'a mut LibraryBuilder,
    name: Name,
    callbacks: Vec<CallbackFunction<Unvalidated>>,
    callback_names: HashSet<String>,
    doc: Doc<Unvalidated>,
}

impl<'a> InterfaceBuilder<'a> {
    pub(crate) fn new(lib: &'a mut LibraryBuilder, name: Name, doc: Doc<Unvalidated>) -> Self {
        Self {
            lib,
            name,
            callbacks: Vec::new(),
            callback_names: Default::default(),
            doc,
        }
    }

    pub fn begin_callback<T: IntoName, D: Into<Doc<Unvalidated>>>(
        mut self,
        name: T,
        doc: D,
    ) -> BindResult<CallbackFunctionBuilder<'a>> {
        let name = name.into_name()?;
        self.check_unique_callback_name(&name)?;
        Ok(CallbackFunctionBuilder::new(self, name, doc.into()))
    }

    /// Build the interface and mark it as only used in a synchronous context.
    ///
    /// A synchronous interface is one that is invoked only during a function call which
    /// takes it as an argument. The Rust backend will NOT generate `Send` and `Sync`
    /// implementations so that it be cannot be transferred across thread boundaries.
    pub fn build_sync(self) -> BindResult<SynchronousInterface> {
        let (handle, lib) = self.build(InterfaceCategory::Synchronous);
        lib.add_statement(Statement::InterfaceDefinition(InterfaceType::Synchronous(
            handle.clone(),
        )))?;
        Ok(SynchronousInterface { inner: handle })
    }

    /// Build the interface and mark it as used in an asynchronous context.
    ///
    /// An asynchronous interface is one that is invoked some time after it is
    /// passed as a function argument. The Rust backend will mark the C representation
    /// of this interface as `Send` and `Sync` so that it be transferred across thread
    /// boundaries.
    pub fn build_async(self) -> BindResult<AsynchronousInterface> {
        let (handle, lib) = self.build(InterfaceCategory::Asynchronous);
        lib.add_statement(Statement::InterfaceDefinition(InterfaceType::Asynchronous(
            handle.clone(),
        )))?;
        Ok(AsynchronousInterface { inner: handle })
    }

    pub(crate) fn build(
        self,
        mode: InterfaceCategory,
    ) -> (InterfaceHandle, &'a mut LibraryBuilder) {
        let handle = Handle::new(Interface {
            name: self.name,
            mode,
            callbacks: self.callbacks,
            doc: self.doc,
            settings: self.lib.clone_settings(),
        });

        (handle, self.lib)
    }

    fn check_unique_callback_name(&mut self, name: &Name) -> BindResult<()> {
        if name == &self.lib.settings().interface.destroy_func_name {
            return Err(BindingErrorVariant::InterfaceMethodWithReservedName {
                name: self.lib.settings().interface.destroy_func_name.clone(),
            }
            .into());
        }

        if name == &self.lib.settings().interface.context_variable_name.clone() {
            return Err(BindingErrorVariant::InterfaceMethodWithReservedName {
                name: self.lib.settings().interface.context_variable_name.clone(),
            }
            .into());
        }

        if self.callback_names.insert(name.to_string()) {
            Ok(())
        } else {
            Err(BindingErrorVariant::InterfaceDuplicateCallbackName {
                interface_name: self.name.clone(),
                callback_name: name.clone(),
            }
            .into())
        }
    }
}

pub struct CallbackFunctionBuilder<'a> {
    builder: InterfaceBuilder<'a>,
    name: Name,
    functional_transform: FunctionalTransform,
    return_type: OptionalReturnType<CallbackReturnValue, Unvalidated>,
    default_implementation: Option<DefaultCallbackReturnValue>,
    fallback: Option<DefaultCallbackReturnValue>,
    arguments: Vec<Arg<CallbackArgument, Unvalidated>>,
    doc: Doc<Unvalidated>,
}

impl<'a> CallbackFunctionBuilder<'a> {
    pub(crate) fn new(builder: InterfaceBuilder<'a>, name: Name, doc: Doc<Unvalidated>) -> Self {
        Self {
            builder,
            name,
            functional_transform: FunctionalTransform::No,
            return_type: OptionalReturnType::new(),
            default_implementation: None,
            fallback: None,
            arguments: Vec::new(),
            doc,
        }
    }

    #[must_use]
    pub fn enable_functional_transform(mut self) -> Self {
        self.functional_transform = FunctionalTransform::Yes;
        self
    }

    pub fn param<S: IntoName, D: Into<DocString<Unvalidated>>, P: Into<CallbackArgument>>(
        mut self,
        name: S,
        arg_type: P,
        doc: D,
    ) -> BindResult<Self> {
        let arg_type = arg_type.into();
        let name = name.into_name()?;

        if name == self.builder.lib.settings().interface.context_variable_name {
            return Err(
                BindingErrorVariant::CallbackMethodArgumentWithReservedName {
                    name: self
                        .builder
                        .lib
                        .settings()
                        .interface
                        .context_variable_name
                        .clone(),
                }
                .into(),
            );
        }

        self.arguments.push(Arg::new(arg_type, name, doc.into()));
        Ok(self)
    }

    pub fn returns<T: Into<CallbackReturnValue>, D: Into<DocString<Unvalidated>>>(
        mut self,
        t: T,
        d: D,
    ) -> BindResult<Self> {
        // a default that returns nothing already declared the callback void
        if self.default_implementation.is_some() {
            return Err(BindingErrorVariant::ReturnTypeAlreadyDefined {
                func_name: self.name,
            }
            .into());
        }
        let t = t.into();
        if let CallbackReturnValue::Struct(x) = &t {
            check_returned_struct(&self.name, x)?;
        }
        self.return_type.set(&self.name, t, d.into())?;
        Ok(self)
    }

    pub fn returns_with_default<
        T: Into<DefaultCallbackReturnValue>,
        D: Into<DocString<Unvalidated>>,
    >(
        self,
        t: T,
        d: D,
    ) -> BindResult<Self> {
        let default: DefaultCallbackReturnValue = t.into();

        let Some(return_type) = default.get_callback_return_value() else {
            return self.returns_nothing_by_default();
        };
        if let DefaultCallbackReturnValue::Basic(BasicValue::Duration(x)) = default {
            check_default_duration(x.into())?;
        }
        // first, try to set the return type to ensure it hasn't previously been set
        let mut ret = self.returns(return_type, d)?;
        ret.default_implementation = Some(default);
        Ok(ret)
    }

    pub fn returns_nothing_by_default(mut self) -> BindResult<Self> {
        // return type should not already be defined
        if self.return_type.is_some() {
            return Err(BindingErrorVariant::ReturnTypeAlreadyDefined {
                func_name: self.name,
            }
            .into());
        }

        self.default_implementation = Some(DefaultCallbackReturnValue::Void);

        Ok(self)
    }

    /// Declare the value that a backend returns to native code when the user's implementation
    /// of this callback fails, e.g. by throwing an exception.
    ///
    /// Must be called after the return type is declared with [Self::returns] or
    /// [Self::returns_with_default], and the value must have that type. It doesn't give the
    /// callback a default implementation, so without [Self::returns_with_default] users must
    /// still implement it.
    ///
    /// Every callback that returns a value needs a fallback. A default from
    /// [Self::returns_with_default] serves as the fallback unless one is declared here, which
    /// matters when the default grants something that a failure shouldn't, such as permission.
    pub fn fallback_on_failure<T: Into<DefaultCallbackReturnValue>>(
        mut self,
        value: T,
    ) -> BindResult<Self> {
        if self.fallback.is_some() {
            return Err(BindingErrorVariant::CallbackFallbackAlreadyDefined {
                callback_name: self.name,
            }
            .into());
        }

        let value: DefaultCallbackReturnValue = value.into();
        let declared = self.return_type.get_value();
        if declared.is_none() || value.get_callback_return_value().as_ref() != declared {
            return Err(BindingErrorVariant::CallbackFallbackTypeMismatch {
                callback_name: self.name,
            }
            .into());
        }

        self.fallback = Some(value);
        Ok(self)
    }

    pub fn end_callback(mut self) -> BindResult<InterfaceBuilder<'a>> {
        // the builder methods keep the return type, the default and the fallback consistent
        let fallback = match self
            .fallback
            .or_else(|| self.default_implementation.clone())
        {
            Some(x) => x,
            None if self.return_type.is_none() => DefaultCallbackReturnValue::Void,
            None => {
                return Err(BindingErrorVariant::CallbackWithoutFallback {
                    interface_name: self.builder.name,
                    callback_name: self.name,
                }
                .into());
            }
        };

        let cb = CallbackFunction {
            name: self.name,
            functional_transform: self.functional_transform,
            return_type: self.return_type,
            default_implementation: self.default_implementation,
            fallback,
            arguments: self.arguments,
            doc: self.doc,
        };

        self.builder.callbacks.push(cb);
        Ok(self.builder)
    }
}

/// check that native code can use a struct that a callback returns, at any depth
///
/// Native code reads the struct after the callback returns, when nothing owns a string the
/// callback put in it, and bindings construct defaults and fallbacks, which an opaque struct
/// doesn't let them do. The error names the struct that is opaque or holds the string.
fn check_returned_struct(callback: &Name, handle: &UniversalStructHandle) -> BindResult<()> {
    if matches!(handle.visibility, Visibility::Private) {
        return Err(BindingErrorVariant::CallbackReturnsOpaqueStruct {
            callback_name: callback.clone(),
            struct_name: handle.name().clone(),
        }
        .into());
    }
    for field in &handle.fields {
        match &field.field_type {
            UniversalStructField::Basic(_) => {}
            UniversalStructField::String(_) => {
                return Err(BindingErrorVariant::CallbackReturnsStructWithString {
                    callback_name: callback.clone(),
                    struct_name: handle.name().clone(),
                }
                .into());
            }
            UniversalStructField::Struct(x) => check_returned_struct(callback, x)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::builder::test_support::library;

    fn callback(lib: &mut LibraryBuilder) -> CallbackFunctionBuilder<'_> {
        lib.define_interface("listener", "listener")
            .unwrap()
            .begin_callback("on_value", "value callback")
            .unwrap()
            .returns(Primitive::U32, "value")
            .unwrap()
    }

    #[test]
    fn rejects_a_value_returning_callback_without_fallback() {
        let mut lib = library();
        let err = callback(&mut lib).end_callback().err().unwrap();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::CallbackWithoutFallback { .. }
        ));
    }

    #[test]
    fn rejects_a_fallback_of_another_type() {
        let mut lib = library();
        let err = callback(&mut lib)
            .fallback_on_failure(PrimitiveValue::S32(0))
            .err()
            .unwrap();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::CallbackFallbackTypeMismatch { .. }
        ));
    }

    fn begin_callback(lib: &mut LibraryBuilder) -> CallbackFunctionBuilder<'_> {
        lib.define_interface("listener", "listener")
            .unwrap()
            .begin_callback("on_value", "value callback")
            .unwrap()
    }

    #[test]
    fn rejects_a_fallback_declared_before_the_return_type() {
        let mut lib = library();
        let err = begin_callback(&mut lib)
            .fallback_on_failure(DefaultCallbackReturnValue::Void)
            .err()
            .unwrap();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::CallbackFallbackTypeMismatch { .. }
        ));
    }

    #[test]
    fn rejects_a_return_type_after_a_void_default() {
        let mut lib = library();
        let err = begin_callback(&mut lib)
            .returns_nothing_by_default()
            .unwrap()
            .returns(Primitive::U32, "value")
            .err()
            .unwrap();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::ReturnTypeAlreadyDefined { .. }
        ));
    }

    #[test]
    fn rejects_a_void_default_after_the_return_type() {
        let mut lib = library();
        let err = callback(&mut lib)
            .fallback_on_failure(PrimitiveValue::U32(42))
            .unwrap()
            .returns_with_default(DefaultCallbackReturnValue::Void, "nothing")
            .err()
            .unwrap();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::ReturnTypeAlreadyDefined { .. }
        ));
    }

    #[test]
    fn rejects_a_second_fallback() {
        let mut lib = library();
        let err = callback(&mut lib)
            .fallback_on_failure(PrimitiveValue::U32(42))
            .unwrap()
            .fallback_on_failure(PrimitiveValue::U32(43))
            .err()
            .unwrap();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::CallbackFallbackAlreadyDefined { .. }
        ));
    }

    // catches a builder that rejects a fallback after a default, or an end_callback that prefers
    // the default to the declared fallback
    #[test]
    fn uses_a_declared_fallback_over_the_default() {
        let mut lib = library();
        let interface = begin_callback(&mut lib)
            .returns_with_default(PrimitiveValue::Bool(true), "allowed")
            .unwrap()
            .fallback_on_failure(PrimitiveValue::Bool(false))
            .unwrap()
            .end_callback()
            .unwrap();
        assert!(matches!(
            interface.callbacks[0].fallback,
            DefaultCallbackReturnValue::Basic(BasicValue::Primitive(PrimitiveValue::Bool(false)))
        ));
        assert!(matches!(
            interface.callbacks[0].default_implementation,
            Some(DefaultCallbackReturnValue::Basic(BasicValue::Primitive(
                PrimitiveValue::Bool(true)
            )))
        ));
    }

    #[test]
    fn uses_the_default_return_value_as_fallback() {
        let mut lib = library();
        let interface = lib
            .define_interface("listener", "listener")
            .unwrap()
            .begin_callback("on_value", "value callback")
            .unwrap()
            .returns_with_default(PrimitiveValue::U32(42), "value")
            .unwrap()
            .end_callback()
            .unwrap();
        assert!(matches!(
            interface.callbacks[0].fallback,
            DefaultCallbackReturnValue::Basic(BasicValue::Primitive(PrimitiveValue::U32(42)))
        ));
    }

    // the longest that std::chrono holds in nanoseconds
    #[test]
    fn accepts_the_longest_default_duration_and_rejects_longer_ones() {
        for longest in [
            DurationValue::Seconds(9_223_372_036),
            DurationValue::Milliseconds(9_223_372_036_854),
        ] {
            begin_callback(&mut library())
                .returns_with_default(longest, "value")
                .unwrap();
        }
        for too_long in [
            DurationValue::Seconds(9_223_372_037),
            DurationValue::Milliseconds(9_223_372_036_855),
        ] {
            let err = begin_callback(&mut library())
                .returns_with_default(too_long, "value")
                .err()
                .unwrap();
            assert!(matches!(
                err.inner,
                BindingErrorVariant::DefaultDurationTooLong { value, .. } if value == too_long.into()
            ));
        }
    }

    fn struct_with_string(lib: &mut LibraryBuilder) -> UniversalStructHandle {
        let declaration = lib.declare_universal_struct("with_string").unwrap();
        lib.define_universal_struct(declaration)
            .unwrap()
            .doc("doc")
            .unwrap()
            .add("text", StringType, "text")
            .unwrap()
            .end_fields()
            .unwrap()
            .build()
            .unwrap()
    }

    fn returning(lib: &mut LibraryBuilder, value: UniversalStructHandle) -> BindingError {
        begin_callback(lib).returns(value, "value").err().unwrap()
    }

    #[test]
    fn rejects_returning_a_struct_with_a_string() {
        let mut lib = library();
        let value = struct_with_string(&mut lib);
        assert!(matches!(
            returning(&mut lib, value).inner,
            BindingErrorVariant::CallbackReturnsStructWithString { .. }
        ));
    }

    #[test]
    fn rejects_returning_a_struct_with_a_string_in_a_nested_struct() {
        let mut lib = library();
        let inner = struct_with_string(&mut lib);
        let declaration = lib.declare_universal_struct("outer").unwrap();
        let outer = lib
            .define_universal_struct(declaration)
            .unwrap()
            .doc("doc")
            .unwrap()
            .add("inner", inner, "inner")
            .unwrap()
            .end_fields()
            .unwrap()
            .build()
            .unwrap();
        assert!(matches!(
            returning(&mut lib, outer).inner,
            BindingErrorVariant::CallbackReturnsStructWithString { .. }
        ));
    }

    fn opaque_token(lib: &mut LibraryBuilder) -> UniversalStructHandle {
        let declaration = lib.declare_universal_struct("token").unwrap();
        lib.define_opaque_struct(declaration)
            .unwrap()
            .doc("doc")
            .unwrap()
            .add("id", Primitive::U64, "id")
            .unwrap()
            .end_fields()
            .unwrap()
            .build()
            .unwrap()
    }

    #[test]
    fn rejects_returning_an_opaque_struct() {
        let mut lib = library();
        let token = opaque_token(&mut lib);
        assert!(matches!(
            returning(&mut lib, token).inner,
            BindingErrorVariant::CallbackReturnsOpaqueStruct { .. }
        ));
    }

    #[test]
    fn rejects_returning_a_struct_with_an_opaque_struct_field() {
        let mut lib = library();
        let token = opaque_token(&mut lib);
        let declaration = lib.declare_universal_struct("outer").unwrap();
        let outer = lib
            .define_universal_struct(declaration)
            .unwrap()
            .doc("doc")
            .unwrap()
            .add("token", token, "token")
            .unwrap()
            .end_fields()
            .unwrap()
            .build()
            .unwrap();
        let struct_name = match returning(&mut lib, outer).inner {
            BindingErrorVariant::CallbackReturnsOpaqueStruct { struct_name, .. } => struct_name,
            x => panic!("unexpected error: {x}"),
        };
        assert_eq!(struct_name.as_ref(), "token");
    }
}
