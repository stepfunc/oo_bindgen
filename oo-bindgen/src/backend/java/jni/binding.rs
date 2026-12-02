use crate::backend::java::jni::conversion::{SigType, TypeMap};
use crate::backend::*;
use crate::model::Name;

/// A Java type bound with `bind_java_type!`
pub(crate) struct Binding<'a> {
    module: &'static str,
    rust: String,
    java: String,
    types: TypeMap<'a>,
    instance_of: Vec<String>,
    constructors: Vec<String>,
    methods: Vec<String>,
    native_methods: Vec<String>,
    fields: Vec<String>,
}

/// Which accessors to bind for a field
#[derive(Copy, Clone)]
pub(crate) enum Access {
    Get,
    Set,
    GetSet,
}

impl<'a> Binding<'a> {
    /// bind a Java class in `module` of the generated code; `package` resolves the classes of
    /// library types it uses
    pub(crate) fn new(module: &'static str, rust: String, java: String, package: &'a str) -> Self {
        Self {
            types: TypeMap::new(package, format!("crate::{module}::{rust}")),
            module,
            rust,
            java,
            instance_of: Vec::new(),
            constructors: Vec::new(),
            methods: Vec::new(),
            native_methods: Vec::new(),
            fields: Vec::new(),
        }
    }

    /// bind a type defined by the library
    pub(crate) fn library(module: &'static str, name: &Name, package: &'a str) -> Self {
        let rust = name.camel_case();
        let java = format!("{package}.{rust}");
        Self::new(module, rust, java, package)
    }

    /// declare that instances of the class are instances of another type
    pub(crate) fn instance_of(&mut self, sig: SigType) {
        let rust = self.types.add(&sig);
        self.instance_of.push(rust);
    }

    pub(crate) fn constructor(&mut self, name: &str, params: Vec<SigType>) {
        let sig = self.params(params);
        self.constructors.push(format!("fn {name}({sig}),"));
    }

    pub(crate) fn method(
        &mut self,
        rust: &str,
        java: &str,
        params: Vec<SigType>,
        returns: Option<SigType>,
    ) {
        let params = self.params(params);
        let returns = match returns {
            None => "void".to_string(),
            Some(x) => self.types.add(&x),
        };
        self.methods.push(format!(
            "fn {rust} {{ sig = ({params}) -> {returns}, name = \"{java}\" }},"
        ));
    }

    /// bind a static native method to the Rust function at `path`
    pub(crate) fn static_native_method(
        &mut self,
        name: &str,
        params: Vec<SigType>,
        returns: Option<SigType>,
        path: &str,
    ) {
        let params = self.params(params);
        let returns = match returns {
            None => "void".to_string(),
            Some(x) => self.types.add(&x),
        };
        self.native_methods.push(format!(
            "static fn {name} {{ sig = ({params}) -> {returns}, name = \"{name}\", fn = {path} }},"
        ));
    }

    /// bind a field read by the getter `rust`
    pub(crate) fn field(&mut self, rust: &str, java: &str, sig: SigType) {
        self.push_field("", rust, java, sig, &format!("get = {rust}"))
    }

    pub(crate) fn static_field(&mut self, rust: &str, java: &str, sig: SigType) {
        self.push_field("static ", rust, java, sig, &format!("get = {rust}"))
    }

    /// bind a field of a schema struct, accessed by `get_{name}` and `set_{name}`
    ///
    /// The prefixes keep the accessors from colliding with each other, with the helpers that the
    /// generator adds to bindings, and with the methods that `bind_java_type!` generates.
    pub(crate) fn struct_field(&mut self, name: &str, java: &str, sig: SigType, access: Access) {
        let accessors = match access {
            Access::Get => format!("get = get_{name}"),
            Access::Set => format!("set = set_{name}"),
            Access::GetSet => format!("get = get_{name}, set = set_{name}"),
        };
        self.push_field("", name, java, sig, &accessors)
    }

    fn push_field(
        &mut self,
        qualifier: &str,
        rust: &str,
        java: &str,
        sig: SigType,
        accessors: &str,
    ) {
        let sig = self.types.add(&sig);
        self.fields.push(format!(
            "{qualifier}{rust} {{ sig = {sig}, name = \"{java}\", {accessors} }},"
        ));
    }

    /// parameters are positional, so their names can't collide with the macro's own identifiers
    fn params(&mut self, params: Vec<SigType>) -> String {
        params
            .into_iter()
            .map(|p| self.types.add(&p))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Every binding in the generated code, so that `JNI_OnLoad` can look each one up
pub(crate) struct Bindings {
    /// bindings with native methods, which looking up registers
    natives: Vec<String>,
    apis: Vec<String>,
}

impl Bindings {
    pub(crate) fn new() -> Self {
        Self {
            natives: Vec::new(),
            apis: Vec::new(),
        }
    }

    pub(crate) fn write(
        &mut self,
        f: &mut dyn Printer,
        binding: Binding<'_>,
    ) -> FormattingResult<()> {
        let api = format!("crate::{}::{}API", binding.module, binding.rust);
        if binding.native_methods.is_empty() {
            self.apis.push(api);
        } else {
            self.natives.push(api);
        }

        f.newline()?;
        f.writeln("jni::bind_java_type! {")?;
        indented(f, |f| {
            f.writeln(&format!(
                "pub(crate) {} => \"{}\",",
                binding.rust, binding.java
            ))?;
            binding.types.write(f)?;
            if !binding.native_methods.is_empty() {
                // `JNI_OnLoad` registers them, so the JVM never looks up an exported symbol
                f.writeln("native_methods_export = false,")?;
            }
            if !binding.instance_of.is_empty() {
                f.writeln(&format!(
                    "is_instance_of = {{ {} }},",
                    binding.instance_of.join(", ")
                ))?;
            }
            for (block, items) in [
                ("constructors", &binding.constructors),
                ("methods", &binding.methods),
                ("native_methods", &binding.native_methods),
                ("fields", &binding.fields),
            ] {
                if !items.is_empty() {
                    blocked_open_close(f, &format!("{block} {{"), "},", |f| {
                        for item in items {
                            f.writeln(item)?;
                        }
                        Ok(())
                    })?;
                }
            }
            Ok(())
        })?;
        f.writeln("}")
    }

    /// write `JNI_OnLoad`, which looks up every binding with the class loader of `native_functions`
    pub(crate) fn write_on_load(
        &self,
        f: &mut dyn Printer,
        native_functions: &str,
    ) -> FormattingResult<()> {
        f.newline()?;
        f.writeln("#[unsafe(no_mangle)]")?;
        f.writeln("pub extern \"system\" fn JNI_OnLoad(vm: *mut jni::sys::JavaVM, _reserved: *mut std::ffi::c_void) -> jni::sys::jint {")?;
        indented(f, |f| {
            f.writeln(&format!(
                "crate::util::on_load(vm, jni::jni_str!(\"{native_functions}\"), prime)"
            ))
        })?;
        f.writeln("}")?;

        f.newline()?;
        f.writeln("/// look up the class, methods and fields of every binding")?;
        f.writeln("fn prime(_env: &mut jni::Env, _context: &jni::refs::LoaderContext) -> jni::errors::Result<()> {")?;
        indented(f, |f| {
            // register the native methods before any other class is looked up
            for api in &self.natives {
                f.writeln(&format!("{api}::get(_env, _context)?;"))?;
            }
            f.writeln("crate::java::prime(_env, _context)?;")?;
            for api in &self.apis {
                f.writeln(&format!("{api}::get(_env, _context)?;"))?;
            }
            f.writeln("Ok(())")
        })?;
        f.writeln("}")
    }
}
