use crate::backend::java::jni::conversion::{SigType, TypeMap};
use crate::backend::*;
use crate::model::Name;

/// A Java type bound with `bind_java_type!`
pub(crate) struct Binding<'a> {
    rust: String,
    java: String,
    types: TypeMap<'a>,
    instance_of: Vec<String>,
    constructors: Vec<String>,
    methods: Vec<String>,
    fields: Vec<String>,
}

/// Which accessors to bind for a field
#[derive(Copy, Clone)]
pub(crate) enum Access {
    Get,
    Set,
    GetSet,
}

pub(crate) struct Param<'a> {
    pub(crate) name: &'a str,
    pub(crate) sig: SigType,
}

impl<'a> Binding<'a> {
    /// bind a Java class; `package` resolves the classes of library types it uses
    pub(crate) fn new(rust: &str, java: &str, package: &'a str) -> Self {
        Self {
            rust: rust.to_string(),
            java: java.to_string(),
            types: TypeMap::new(package),
            instance_of: Vec::new(),
            constructors: Vec::new(),
            methods: Vec::new(),
            fields: Vec::new(),
        }
    }

    /// bind a type defined by the library
    pub(crate) fn library(name: &Name, package: &'a str) -> Self {
        let rust = name.camel_case();
        Self::new(&rust, &format!("{package}.{rust}"), package)
    }

    /// declare that instances of the class are instances of another type
    pub(crate) fn instance_of(&mut self, sig: SigType) {
        let rust = self.types.add(&sig);
        self.instance_of.push(rust);
    }

    pub(crate) fn constructor(&mut self, name: &str, params: Vec<Param>) {
        let sig = self.params(params);
        self.constructors.push(format!("fn {name}({sig}),"));
    }

    pub(crate) fn method(
        &mut self,
        rust: &str,
        java: &str,
        params: Vec<Param>,
        returns: Option<SigType>,
    ) {
        self.method_or_static("", rust, java, params, returns)
    }

    pub(crate) fn static_method(
        &mut self,
        rust: &str,
        java: &str,
        params: Vec<Param>,
        returns: Option<SigType>,
    ) {
        self.method_or_static("static ", rust, java, params, returns)
    }

    fn method_or_static(
        &mut self,
        qualifier: &str,
        rust: &str,
        java: &str,
        params: Vec<Param>,
        returns: Option<SigType>,
    ) {
        let params = self.params(params);
        let returns = match returns {
            None => "void".to_string(),
            Some(x) => self.types.add(&x),
        };
        self.methods.push(format!(
            "{qualifier}fn {rust} {{ sig = ({params}) -> {returns}, name = \"{java}\" }},"
        ));
    }

    pub(crate) fn field(&mut self, rust: &str, java: &str, sig: SigType, access: Access) {
        self.field_or_static("", rust, java, sig, access)
    }

    pub(crate) fn static_field(&mut self, rust: &str, java: &str, sig: SigType) {
        self.field_or_static("static ", rust, java, sig, Access::Get)
    }

    fn field_or_static(
        &mut self,
        qualifier: &str,
        rust: &str,
        java: &str,
        sig: SigType,
        access: Access,
    ) {
        let sig = self.types.add(&sig);
        let accessors = match access {
            Access::Get => format!("get = {rust}"),
            Access::Set => format!("set = set_{rust}"),
            Access::GetSet => format!("get = {rust}, set = set_{rust}"),
        };
        self.fields.push(format!(
            "{qualifier}{rust} {{ sig = {sig}, name = \"{java}\", {accessors} }},"
        ));
    }

    fn params(&mut self, params: Vec<Param>) -> String {
        params
            .into_iter()
            .map(|p| format!("{}: {}", p.name, self.types.add(&p.sig)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Every binding in the generated code, so that `JNI_OnLoad` can look each one up
pub(crate) struct Bindings {
    apis: Vec<String>,
}

impl Bindings {
    pub(crate) fn new() -> Self {
        Self { apis: Vec::new() }
    }

    /// write the binding in `module` of the generated code
    pub(crate) fn write(
        &mut self,
        f: &mut dyn Printer,
        module: &str,
        binding: Binding,
    ) -> FormattingResult<()> {
        self.apis
            .push(format!("crate::{module}::{}API", binding.rust));

        f.newline()?;
        f.writeln(&format!("bind!({} => \"{}\",", binding.rust, binding.java))?;
        indented(f, |f| {
            binding.types.write(f)?;
            if !binding.instance_of.is_empty() {
                f.writeln(&format!(
                    "is_instance_of = {{ {} }},",
                    binding.instance_of.join(", ")
                ))?;
            }
            for (block, items) in [
                ("constructors", &binding.constructors),
                ("methods", &binding.methods),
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
        f.writeln(");")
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
        f.writeln("fn prime(_env: &mut jni::Env) -> jni::errors::Result<()> {")?;
        indented(f, |f| {
            f.writeln("let _context = jni::refs::LoaderContext::None;")?;
            for api in &self.apis {
                f.writeln(&format!("{api}::get(_env, &_context)?;"))?;
            }
            f.writeln("Ok(())")
        })?;
        f.writeln("}")
    }
}

/// write the macro that binds a Java type, loading its class with the library's class loader
pub(crate) fn write_bind_macro(f: &mut dyn Printer) -> FormattingResult<()> {
    f.writeln(
        "/// bind a Java type, loading its class with the class loader captured in `JNI_OnLoad`",
    )?;
    f.writeln("macro_rules! bind {")?;
    indented(f, |f| {
        f.writeln("($rust:tt => $java:tt $(, $($rest:tt)*)?) => {")?;
        indented(f, |f| {
            f.writeln("jni::bind_java_type! {")?;
            indented(f, |f| {
                f.writeln("rust_type = pub(crate) $rust,")?;
                f.writeln("java_type = $java,")?;
                f.writeln("hooks = {")?;
                indented(f, |f| {
                    f.writeln("load_class = |env, _context, initialize| crate::util::load_class::<$rust>(env, initialize),")
                })?;
                f.writeln("},")?;
                f.writeln("$($($rest)*)?")
            })?;
            f.writeln("}")
        })?;
        f.writeln("};")
    })?;
    f.writeln("}")
}
