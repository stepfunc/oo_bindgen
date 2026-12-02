use crate::backend::java::jni::binding::{Access, Binding, Bindings};
use crate::backend::java::jni::conversion::*;
use crate::backend::java::jni::JniBindgenConfig;
use crate::backend::*;
use crate::model::*;

pub(crate) fn generate(
    f: &mut dyn Printer,
    lib: &Library,
    config: &JniBindgenConfig<'_>,
    package: &str,
    bindings: &mut Bindings,
) -> FormattingResult<()> {
    for st in lib.structs() {
        match st {
            StructType::FunctionArg(x) => {
                write_binding(f, x, package, bindings, Access::Get)?;
                write_conversion_to_rust(f, x, config)?;
            }
            StructType::FunctionReturn(x) => {
                write_binding(f, x, package, bindings, Access::Set)?;
                write_conversion_to_jni(f, x, config)?;
            }
            StructType::CallbackArg(x) => {
                write_binding(f, x, package, bindings, Access::Set)?;
                write_conversion_to_jni(f, x, config)?;
            }
            StructType::Universal(x) => {
                write_binding(f, x, package, bindings, Access::GetSet)?;
                write_conversion_to_rust(f, x, config)?;
                write_conversion_to_jni(f, x, config)?;
            }
        }
    }

    Ok(())
}

fn write_binding<T>(
    f: &mut dyn Printer,
    structure: &Handle<Struct<T, Validated>>,
    package: &str,
    bindings: &mut Bindings,
    access: Access,
) -> FormattingResult<()>
where
    T: StructFieldType + JniSigType,
{
    let mut binding = Binding::library("structs", structure.name(), package);
    for field in structure.fields() {
        binding.struct_field(
            field.name.as_ref(),
            &field.name.mixed_case(),
            field.field_type.sig_type(),
            access,
        );
    }
    bindings.write(f, binding)
}

fn write_conversion_to_rust<T>(
    f: &mut dyn Printer,
    structure: &Handle<Struct<T, Validated>>,
    config: &JniBindgenConfig<'_>,
) -> FormattingResult<()>
where
    T: StructFieldType + ConvertibleToRust + GuardType,
{
    let struct_name = structure.name().camel_case();
    let ffi_struct_name = format!("{}::ffi::{}", config.ffi_name, struct_name);
    let guard = struct_guard(structure);

    if let Some(guard) = &guard {
        f.newline()?;
        f.writeln(&format!(
            "/// Keeps alive the data that a {ffi_struct_name} points to"
        ))?;
        f.writeln(&format!("pub(crate) struct {guard} {{"))?;
        indented(f, |f| {
            for x in structure.fields.iter() {
                if let Some(guard_type) = x.field_type.guard_type() {
                    f.writeln(&format!("_{}: {},", x.name, guard_type))?;
                }
            }
            Ok(())
        })?;
        f.writeln("}")?;
    }

    f.newline()?;
    f.writeln(&format!("impl {struct_name}<'_> {{"))?;
    indented(f, |f| {
        f.writeln(&format!(
            "pub(crate) fn to_rust(&self, _env: &mut jni::Env) -> jni::errors::Result<({}, {ffi_struct_name})> {{",
            guard.as_deref().unwrap_or("()")
        ))?;
        indented(f, |f| {
            for field in structure.fields() {
                f.writeln(&format!(
                    "let {} = self.get_{}(_env)?;",
                    field.name, field.name
                ))?;
                if let Some(converted) = field.field_type.to_rust(&field.name) {
                    f.writeln(&format!("let {} = {converted};", field.name))?;
                }
            }

            f.writeln(&format!("let _ffi_struct = {ffi_struct_name} {{"))?;
            indented(f, |f| {
                for field in structure.fields() {
                    let value = field.field_type.call_site(&field.name);
                    if value == field.name.as_ref() {
                        f.writeln(&format!("{value},"))?;
                    } else {
                        f.writeln(&format!("{}: {value},", field.name))?;
                    }
                }
                Ok(())
            })?;
            f.writeln("};")?;

            match &guard {
                None => f.writeln("Ok(((), _ffi_struct))"),
                Some(guard) => {
                    f.writeln(&format!("let _guard = {guard} {{"))?;
                    indented(f, |f| {
                        for field in structure.fields() {
                            if field.field_type.guard_type().is_some() {
                                f.writeln(&format!(
                                    "_{}: {},",
                                    field.name,
                                    field.field_type.guard_transform(&field.name)
                                ))?;
                            }
                        }
                        Ok(())
                    })?;
                    f.writeln("};")?;
                    f.writeln("Ok((_guard, _ffi_struct))")
                }
            }
        })?;
        f.writeln("}")
    })?;
    f.writeln("}")
}

fn write_conversion_to_jni<T>(
    f: &mut dyn Printer,
    structure: &Handle<Struct<T, Validated>>,
    config: &JniBindgenConfig<'_>,
) -> FormattingResult<()>
where
    T: StructFieldType + MaybeConvertibleToJni + JniSigType,
{
    let struct_name = structure.name().camel_case();
    let ffi_struct_name = format!("{}::ffi::{}", config.ffi_name, struct_name);

    f.newline()?;
    f.writeln(&format!("impl {struct_name}<'_> {{"))?;
    indented(f, |f| {
        f.writeln(&format!("pub(crate) fn to_jni<'local>(_env: &mut jni::Env<'local>, _value: &{ffi_struct_name}) -> jni::errors::Result<{struct_name}<'local>> {{"))?;
        indented(f, |f| {
            f.writeln(&format!(
                "crate::util::new_object::<{struct_name}>(_env, {}, |_env, _obj| {{",
                structure.fields.len()
            ))?;
            indented(f, |f| {
                for field in structure.fields() {
                    let value = format!("_value.{}", field.name);
                    let arg = match field.field_type.maybe_convert(&value) {
                        Some(converted) => {
                            f.writeln(&format!("let {} = {converted};", field.name))?;
                            format!("&{}", field.name)
                        }
                        None if field.field_type.sig_type().is_primitive() => value,
                        None => format!("&{value}"),
                    };
                    f.writeln(&format!("_obj.set_{}(_env, {arg})?;", field.name))?;
                }
                f.writeln("Ok(())")
            })?;
            f.writeln("})")
        })?;
        f.writeln("}")
    })?;
    f.writeln("}")
}
