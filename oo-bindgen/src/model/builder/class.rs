use crate::model::*;

pub struct ClassBuilder<'a> {
    lib: &'a mut LibraryBuilder,
    declaration: ClassDeclarationHandle,
    constructor: Option<ClassConstructor<Unvalidated>>,
    destructor: Option<ClassDestructor<Unvalidated>>,
    methods: Vec<Method<Unvalidated>>,
    static_methods: Vec<StaticMethod<Unvalidated>>,
    async_methods: Vec<FutureMethod<Unvalidated>>,
    doc: Option<Doc<Unvalidated>>,
}

impl<'a> ClassBuilder<'a> {
    pub(crate) fn new(lib: &'a mut LibraryBuilder, declaration: ClassDeclarationHandle) -> Self {
        Self {
            lib,
            declaration,
            constructor: None,
            destructor: None,
            methods: Vec::new(),
            static_methods: Vec::new(),
            async_methods: Vec::new(),
            doc: None,
        }
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(mut self, doc: D) -> BindResult<Self> {
        match self.doc {
            None => {
                self.doc = Some(doc.into());
                Ok(self)
            }
            Some(_) => Err(BindingErrorVariant::DocAlreadyDefined {
                symbol_name: self.declaration.name.clone(),
            }
            .into()),
        }
    }

    pub fn constructor(mut self, constructor: ClassConstructor<Unvalidated>) -> BindResult<Self> {
        // make sure the method is defined for this class
        self.check_class(&constructor.function.name, constructor.class.clone())?;

        if self.constructor.is_some() {
            return Err(BindingErrorVariant::ConstructorAlreadyDefined {
                handle: self.declaration,
            }
            .into());
        }

        self.constructor = Some(constructor);

        Ok(self)
    }

    pub fn destructor(mut self, destructor: ClassDestructor<Unvalidated>) -> BindResult<Self> {
        if self.destructor.is_some() {
            return Err(BindingErrorVariant::DestructorAlreadyDefined {
                handle: self.declaration,
            }
            .into());
        }

        // make sure the method is defined for this class
        self.check_class(&destructor.function.name, destructor.class.clone())?;

        self.destructor = Some(destructor);

        Ok(self)
    }

    pub fn method(mut self, method: Method<Unvalidated>) -> BindResult<Self> {
        // make sure the method is defined for this class
        self.check_class(&method.name, method.associated_class.clone())?;

        self.methods.push(method);

        Ok(self)
    }

    pub fn static_method(mut self, method: StaticMethod<Unvalidated>) -> BindResult<Self> {
        self.static_methods.push(method);
        Ok(self)
    }

    fn check_class(&self, name: &Name, other: ClassDeclarationHandle) -> BindResult<()> {
        if self.declaration != other {
            return Err(BindingErrorVariant::ClassMemberWrongAssociatedClass {
                name: name.clone(),
                declared: other,
                added_to: self.declaration.clone(),
            }
            .into());
        }
        Ok(())
    }

    pub fn async_method(mut self, method: FutureMethod<Unvalidated>) -> BindResult<Self> {
        self.check_class(&method.name, method.associated_class.clone())?;

        self.async_methods.push(method);

        Ok(self)
    }

    pub fn build(self) -> BindResult<ClassHandle> {
        let doc = self.doc.ok_or_else(|| BindingErrorVariant::DocNotDefined {
            symbol_name: self.declaration.name.clone(),
        })?;

        if self.constructor.is_some() && self.destructor.is_none() {
            return Err(BindingErrorVariant::ConstructorWithoutDestructor {
                handle: self.declaration,
            }
            .into());
        }

        let handle = Handle::new(Class {
            declaration: self.declaration.clone(),
            constructor: self.constructor,
            destructor: self.destructor,
            methods: self.methods,
            static_methods: self.static_methods,
            future_methods: self.async_methods,
            doc,
            settings: self.lib.clone_settings(),
        });

        self.lib
            .add_statement(Statement::ClassDefinition(handle.clone()))?;

        Ok(handle)
    }
}

pub struct StaticClassBuilder<'a> {
    lib: &'a mut LibraryBuilder,
    name: Name,
    static_methods: Vec<StaticMethod<Unvalidated>>,
    doc: OptionalDoc,
}

impl<'a> StaticClassBuilder<'a> {
    pub(crate) fn new(lib: &'a mut LibraryBuilder, name: Name) -> Self {
        Self {
            lib,
            name: name.clone(),
            static_methods: Vec::new(),
            doc: OptionalDoc::new(name),
        }
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(mut self, doc: D) -> BindResult<Self> {
        self.doc.set(doc.into())?;
        Ok(self)
    }

    pub fn static_method(mut self, method: StaticMethod<Unvalidated>) -> BindResult<Self> {
        self.static_methods.push(method);
        Ok(self)
    }

    pub fn build(self) -> BindResult<StaticClassHandle> {
        let handle = Handle::new(StaticClass {
            name: self.name,
            static_methods: self.static_methods,
            doc: self.doc.extract()?,
        });

        self.lib
            .add_statement(Statement::StaticClassDefinition(handle.clone()))?;

        Ok(handle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::builder::test_support::library;

    #[test]
    fn rejects_a_constructor_without_a_destructor() {
        let mut lib = library();
        let class = lib.declare_class("thing").unwrap();
        let constructor = lib
            .define_constructor(class.clone())
            .unwrap()
            .doc("doc")
            .unwrap()
            .build()
            .unwrap();
        let err = lib
            .define_class(&class)
            .unwrap()
            .constructor(constructor)
            .unwrap()
            .doc("doc")
            .unwrap()
            .build()
            .unwrap_err();
        assert!(matches!(
            err.inner,
            BindingErrorVariant::ConstructorWithoutDestructor { ref handle }
                if handle.name == "thing"
        ));
    }

    // a borrowed class has neither, and one that only other functions create has a destructor
    #[test]
    fn accepts_a_class_without_a_constructor() {
        let mut lib = library();
        let borrowed = lib.declare_class("borrowed").unwrap();
        lib.define_class(&borrowed)
            .unwrap()
            .doc("doc")
            .unwrap()
            .build()
            .unwrap();

        let created = lib.declare_class("created").unwrap();
        let destructor = lib.define_destructor(created.clone(), "doc").unwrap();
        lib.define_class(&created)
            .unwrap()
            .destructor(destructor)
            .unwrap()
            .doc("doc")
            .unwrap()
            .build()
            .unwrap();
    }
}
