use crate::model::*;

pub struct FunctionBuilder<'a> {
    lib: &'a mut LibraryBuilder,
    name: Name,
    function_type: FunctionCategory,
    return_type: OptionalReturnType<FunctionReturnValue, Unvalidated>,
    params: Vec<Arg<FunctionArgument, Unvalidated>>,
    doc: OptionalDoc,
    error_type: OptionalErrorType<Unvalidated>,
}

impl<'a> FunctionBuilder<'a> {
    pub(crate) fn new(
        lib: &'a mut LibraryBuilder,
        name: Name,
        function_type: FunctionCategory,
    ) -> Self {
        Self {
            lib,
            name: name.clone(),
            function_type,
            return_type: OptionalReturnType::new(),
            params: Vec::new(),
            doc: OptionalDoc::new(name),
            error_type: OptionalErrorType::new(),
        }
    }

    pub fn param<T: IntoName, D: Into<DocString<Unvalidated>>, P: Into<FunctionArgument>>(
        mut self,
        name: T,
        param_type: P,
        doc: D,
    ) -> BindResult<Self> {
        let param_type = param_type.into();
        let name = name.into_name()?;
        self.params.push(Arg {
            name,
            arg_type: param_type,
            doc: doc.into(),
        });
        Ok(self)
    }

    pub fn returns<D: Into<DocString<Unvalidated>>, T: Into<FunctionReturnValue>>(
        mut self,
        return_type: T,
        doc: D,
    ) -> BindResult<Self> {
        self.return_type
            .set(&self.name, return_type.into(), doc.into())?;
        Ok(self)
    }

    pub fn fails_with(mut self, err: ErrorType<Unvalidated>) -> BindResult<Self> {
        self.error_type.set(&self.name, &err)?;
        Ok(self)
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(mut self, doc: D) -> BindResult<Self> {
        self.doc.set(doc.into())?;
        Ok(self)
    }

    pub fn build(self) -> BindResult<FunctionHandle> {
        // an iterator's next function returns null after the last item; no other function's
        // bindings handle a struct returned by reference
        if self.function_type != FunctionCategory::IteratorNext
            && let Some(FunctionReturnValue::StructRef(x)) = self.return_type.get_value()
        {
            return Err(BindingErrorVariant::FunctionReturnsStructReference {
                function_name: self.name,
                struct_name: x.untyped().name.clone(),
            }
            .into());
        }

        let handle = Handle::new(Function {
            name: self.name,
            category: self.function_type,
            return_type: self.return_type,
            arguments: self.params,
            error_type: self.error_type,
            settings: self.lib.clone_settings(),
            doc: self.doc.extract()?,
        });

        self.lib
            .add_statement(Statement::FunctionDefinition(handle.clone()))?;

        Ok(handle)
    }

    /// Build a static method with a different name than the native function
    pub fn build_static<N: IntoName>(self, name: N) -> BindResult<StaticMethod<Unvalidated>> {
        let handle = self.build()?;
        Ok(StaticMethod {
            name: name.into_name()?,
            native_function: handle,
        })
    }

    /// Build a static method with the same name as the native function
    pub fn build_static_with_same_name(self) -> BindResult<StaticMethod<Unvalidated>> {
        let handle = self.build()?;
        Ok(StaticMethod {
            name: handle.name.clone(),
            native_function: handle,
        })
    }
}

pub struct ClassMethodBuilder<'a> {
    method_name: Name,
    class: ClassDeclarationHandle,
    inner: FunctionBuilder<'a>,
}

impl<'a> ClassMethodBuilder<'a> {
    pub(crate) fn new(
        lib: &'a mut LibraryBuilder,
        method_name: Name,
        class: ClassDeclarationHandle,
    ) -> BindResult<Self> {
        if method_name.contains(class.name.as_ref()) {
            return Err(BindingErrorVariant::BadMethodName { class, method_name }.into());
        }

        let instance_arg_name = lib.settings().class.method_instance_argument_name.clone();

        let builder = lib
            .define_function(class.name.append(&method_name))?
            .param(
                instance_arg_name,
                class.clone(),
                format!("Instance of {{class:{}}}", class.name),
            )?;

        Ok(Self {
            method_name,
            class,
            inner: builder,
        })
    }

    pub fn param<T: IntoName, D: Into<DocString<Unvalidated>>, P: Into<FunctionArgument>>(
        self,
        name: T,
        param_type: P,
        doc: D,
    ) -> BindResult<Self> {
        Ok(Self {
            method_name: self.method_name,
            class: self.class,
            inner: self.inner.param(name, param_type, doc)?,
        })
    }

    pub fn returns<D: Into<DocString<Unvalidated>>, T: Into<FunctionReturnValue>>(
        self,
        return_type: T,
        doc: D,
    ) -> BindResult<Self> {
        let return_type = return_type.into();
        let doc = doc.into();
        Ok(Self {
            method_name: self.method_name,
            class: self.class,
            inner: self.inner.returns(return_type, doc)?,
        })
    }

    pub fn fails_with(self, err: ErrorType<Unvalidated>) -> BindResult<Self> {
        Ok(Self {
            method_name: self.method_name,
            class: self.class,
            inner: self.inner.fails_with(err)?,
        })
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(self, doc: D) -> BindResult<Self> {
        Ok(Self {
            method_name: self.method_name,
            class: self.class,
            inner: self.inner.doc(doc)?,
        })
    }

    pub fn build(self) -> BindResult<Method<Unvalidated>> {
        let function = self.inner.build()?;
        Ok(Method::new(self.method_name, self.class, function))
    }
}

pub struct ClassConstructorBuilder<'a> {
    class: ClassDeclarationHandle,
    inner: FunctionBuilder<'a>,
}

impl<'a> ClassConstructorBuilder<'a> {
    pub(crate) fn new(
        lib: &'a mut LibraryBuilder,
        class: ClassDeclarationHandle,
    ) -> BindResult<Self> {
        let builder = lib
            .define_function(
                class
                    .name
                    .append(&lib.settings().class.class_constructor_suffix),
            )?
            .returns(
                class.clone(),
                format!("Instance of {{class:{}}}", class.name),
            )?;

        Ok(Self {
            class,
            inner: builder,
        })
    }

    pub fn param<T: IntoName, D: Into<DocString<Unvalidated>>, P: Into<FunctionArgument>>(
        self,
        name: T,
        param_type: P,
        doc: D,
    ) -> BindResult<Self> {
        Ok(Self {
            class: self.class,
            inner: self.inner.param(name, param_type, doc)?,
        })
    }

    pub fn fails_with(self, err: ErrorType<Unvalidated>) -> BindResult<Self> {
        Ok(Self {
            class: self.class,
            inner: self.inner.fails_with(err)?,
        })
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(self, doc: D) -> BindResult<Self> {
        Ok(Self {
            class: self.class,
            inner: self.inner.doc(doc)?,
        })
    }

    pub fn build(self) -> BindResult<ClassConstructor<Unvalidated>> {
        Ok(ClassConstructor::new(self.class, self.inner.build()?))
    }
}

pub struct FutureMethodBuilder<'a> {
    future: FutureInterface<Unvalidated>,
    inner: ClassMethodBuilder<'a>,
}

impl<'a> FutureMethodBuilder<'a> {
    pub(crate) fn new(
        lib: &'a mut LibraryBuilder,
        method_name: Name,
        class: ClassDeclarationHandle,
        future: FutureInterface<Unvalidated>,
    ) -> BindResult<Self> {
        let builder = lib.define_method(method_name, class)?;

        Ok(Self {
            future,
            inner: builder,
        })
    }

    pub fn param<T: IntoName, D: Into<DocString<Unvalidated>>, P: Into<FunctionArgument>>(
        self,
        name: T,
        param_type: P,
        doc: D,
    ) -> BindResult<Self> {
        let name = name.into_name()?;
        let param_type = param_type.into();
        let builder = self.inner.param(name, param_type, doc)?;
        Ok(Self {
            future: self.future,
            inner: builder,
        })
    }

    pub fn fails_with(self, err: ErrorType<Unvalidated>) -> BindResult<Self> {
        Ok(Self {
            future: self.future,
            inner: self.inner.fails_with(err)?,
        })
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(self, doc: D) -> BindResult<Self> {
        Ok(Self {
            future: self.future,
            inner: self.inner.doc(doc)?,
        })
    }

    pub fn build(self) -> BindResult<FutureMethod<Unvalidated>> {
        let future = self.future.clone();
        let callback_parameter_name = self
            .inner
            .inner
            .lib
            .settings()
            .future
            .async_method_callback_parameter_name
            .clone();
        let method = self
            .inner
            .param(
                callback_parameter_name,
                FunctionArgument::Interface(self.future.interface),
                "callback invoked when the operation completes",
            )?
            .build()?;

        Ok(FutureMethod {
            name: method.name,
            associated_class: method.associated_class,
            future,
            native_function: method.native_function,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::builder::test_support::library;

    fn point(lib: &mut LibraryBuilder) -> (UniversalStructDeclaration, UniversalStructHandle) {
        let declaration = lib.declare_universal_struct("point").unwrap();
        let handle = lib
            .define_universal_struct(declaration.clone())
            .unwrap()
            .doc("doc")
            .unwrap()
            .add("x", Primitive::S32, "x")
            .unwrap()
            .end_fields()
            .unwrap()
            .build()
            .unwrap();
        (declaration, handle)
    }

    #[test]
    fn rejects_returning_a_struct_by_reference() {
        let mut lib = library();
        let (declaration, _) = point(&mut lib);
        let err = lib
            .define_function("get_point")
            .unwrap()
            .returns(
                FunctionReturnValue::StructRef(UniversalDeclarationOr::Universal(declaration)),
                "point",
            )
            .unwrap()
            .doc("doc")
            .unwrap()
            .build()
            .unwrap_err();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::FunctionReturnsStructReference { .. }
        ));
    }

    /// declare and define a struct with one field, of the type `field`
    fn argument_struct<T: Into<FunctionArgStructField>>(
        lib: &mut LibraryBuilder,
        name: &str,
        field: T,
    ) -> FunctionArgStructHandle {
        let declaration = lib.declare_function_argument_struct(name).unwrap();
        lib.define_function_argument_struct(declaration)
            .unwrap()
            .doc("doc")
            .unwrap()
            .add("value", field, "value")
            .unwrap()
            .end_fields()
            .unwrap()
            .build()
            .unwrap()
    }

    /// a struct whose nested struct holds a callback interface
    fn struct_with_nested_interface(lib: &mut LibraryBuilder) -> FunctionArgStructHandle {
        let listener = lib
            .define_interface("listener", "listener")
            .unwrap()
            .build_async()
            .unwrap();
        let inner = argument_struct(lib, "inner", listener);
        argument_struct(lib, "outer", inner)
    }

    fn library_with_function<T: Into<FunctionArgument>>(
        mut lib: LibraryBuilder,
        arg: T,
    ) -> BindResult<Library> {
        lib.define_function("use_struct")?
            .param("count", Primitive::U32, "count")?
            .param("value", arg, "value")?
            .doc("doc")?
            .build()?;
        lib.build()
    }

    #[test]
    fn rejects_a_reference_to_a_struct_whose_nested_struct_holds_an_interface() {
        let mut lib = library();
        let outer = struct_with_nested_interface(&mut lib);
        let Err(err) = library_with_function(lib, outer.declaration.clone()) else {
            panic!("a reference to a struct that holds an interface should be rejected");
        };
        assert!(matches!(
            err.inner,
            BindingErrorVariant::StructReferenceHoldsInterface { ref function_name, ref struct_name }
                if function_name == "use_struct" && struct_name == "outer"
        ));
    }

    #[test]
    fn accepts_a_reference_to_a_struct_that_holds_no_interface() {
        let mut lib = library();
        let value = argument_struct(&mut lib, "plain", Primitive::U32);
        library_with_function(lib, value.declaration.clone()).unwrap();
    }

    #[test]
    fn accepts_a_struct_that_holds_an_interface_by_value() {
        let mut lib = library();
        let outer = struct_with_nested_interface(&mut lib);
        library_with_function(lib, outer).unwrap();
    }

    #[test]
    fn rejects_a_malformed_doc_reference() {
        let mut lib = library();
        lib.define_function("bad_doc")
            .unwrap()
            .doc("see {nope}")
            .unwrap()
            .build()
            .unwrap();
        let Err(err) = lib.build() else {
            panic!("a malformed doc reference should fail the build");
        };
        assert!(matches!(
            err.inner,
            BindingErrorVariant::DocMalformedReference { ref symbol_name, ref text }
                if symbol_name == "bad_doc" && text == "{nope}"
        ));
    }

    #[test]
    fn iterator_returns_a_struct_by_reference() {
        let mut lib = library();
        let (_, point) = point(&mut lib);
        lib.define_iterator("point_iterator", point).unwrap();
    }
}
