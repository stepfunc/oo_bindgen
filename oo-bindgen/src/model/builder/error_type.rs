use crate::model::*;

pub struct ErrorTypeBuilder<'a> {
    exception_name: Name,
    exception_type: ExceptionType,
    inner: EnumBuilder<'a>,
    null_error: Option<Name>,
}

impl<'a> ErrorTypeBuilder<'a> {
    pub(crate) fn new(
        exception_name: Name,
        exception_type: ExceptionType,
        inner: EnumBuilder<'a>,
    ) -> Self {
        Self {
            exception_name,
            exception_type,
            inner,
            null_error: None,
        }
    }

    pub fn add_error<T: IntoName, D: Into<Doc<Unvalidated>>>(
        self,
        name: T,
        doc: D,
    ) -> BindResult<Self> {
        Ok(Self {
            inner: self.inner.push(name.into_name()?, doc)?,
            ..self
        })
    }

    /// Add the error for a null argument
    ///
    /// The C wrapper of each function that fails with this type returns it, before doing anything
    /// else, if one of its strings, a string in a struct it takes by value or its output pointer is null.
    pub fn add_null_error<T: IntoName, D: Into<Doc<Unvalidated>>>(
        self,
        name: T,
        doc: D,
    ) -> BindResult<Self> {
        let name = name.into_name()?;
        if self.null_error.is_some() {
            return Err(BindingErrorVariant::NullErrorAlreadyDefined {
                exception: self.exception_name,
                null_error: name,
            }
            .into());
        }
        Ok(Self {
            null_error: Some(name.clone()),
            ..self.add_error(name, doc)?
        })
    }

    pub fn doc<D: Into<Doc<Unvalidated>>>(self, doc: D) -> BindResult<Self> {
        Ok(Self {
            inner: self.inner.doc(doc)?,
            ..self
        })
    }

    pub fn build(self) -> BindResult<ErrorType<Unvalidated>> {
        let (inner, lib) = self.inner.build_and_release()?;

        let err = ErrorType {
            exception_name: self.exception_name,
            exception_type: self.exception_type,
            inner,
            null_error: self.null_error,
        };

        lib.add_statement(Statement::ErrorType(err.clone()))?;

        Ok(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::builder::test_support::library;

    // catches a second null error replacing the first, which no function would then return
    #[test]
    fn rejects_a_second_null_error() {
        let mut lib = library();
        let Err(err) = lib
            .define_error_type("my_error", "my_exception", ExceptionType::CheckedException)
            .unwrap()
            .add_null_error("null_argument", "doc")
            .unwrap()
            .add_null_error("missing_input", "doc")
        else {
            panic!("a second null error should be rejected");
        };
        assert!(matches!(
            err.inner,
            BindingErrorVariant::NullErrorAlreadyDefined { ref null_error, .. }
                if null_error == "missing_input"
        ));
    }
}
