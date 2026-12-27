use std::time::Duration;

use oo_bindgen::model::*;

fn define_inner_struct(lib: &mut LibraryBuilder) -> BackTraced<UniversalStructHandle> {
    let inner = lib.declare_universal_struct("universal_inner_struct")?;

    let value_field = Name::create("value")?;
    let inner = lib
        .define_universal_struct(inner)?
        .doc("Simple universal struct")?
        .add(value_field.clone(), Primitive::S32, "integer value")?
        .end_fields()?
        .begin_initializer(
            "init",
            InitializerType::Normal,
            "initializes {struct:universal_inner_struct} to default values",
        )?
        .default(&value_field, NumberValue::S32(-42))?
        .end_initializer()?
        .build()?;

    Ok(inner)
}

/// Returns the declaration, to pass the struct by reference, and the struct
fn define_outer_struct(
    lib: &mut LibraryBuilder,
) -> BackTraced<(UniversalStructDeclaration, UniversalStructHandle)> {
    let inner_struct = define_inner_struct(lib)?;

    let inner_field = Name::create("inner")?;
    let delay_field = Name::create("delay")?;

    let declaration = lib.declare_universal_struct("universal_outer_struct")?;
    let outer_struct = lib
        .define_universal_struct(declaration.clone())?
        .doc("Simple universal struct with an inner structure")?
        .add(inner_field.clone(), inner_struct, "An inner structure")?
        .add(
            delay_field.clone(),
            DurationType::Milliseconds,
            "A duration value",
        )?
        .end_fields()?
        // -- constructor --
        .begin_initializer(
            "init",
            InitializerType::Normal,
            "Construct a {struct:universal_outer_struct} initialized to default values",
        )?
        .default(&inner_field, InitializerDefault::DefaultStruct)?
        .default(
            &delay_field,
            InitializerDefault::Duration(Duration::from_secs(5)),
        )?
        .end_initializer()?
        // -- end constructor --
        // -- constructor --
        .begin_initializer(
            "create_default_with_time",
            InitializerType::Static,
            "Construct a {struct:universal_outer_struct} with a default inner value and the specified time",
        )?
        .default(&inner_field, InitializerDefault::DefaultStruct)?
        .end_initializer()?
        // -- end constructor --
        // -- constructor --
        .begin_initializer(
            "special_one",
            InitializerType::Static,
            "Construct a special fully initialized {struct:universal_outer_struct}",
        )?
        .default(&inner_field, InitializerDefault::DefaultStruct)?
        .default(&delay_field, InitializerDefault::Duration(Duration::from_secs(1)))?
        .end_initializer()?
        // -- end constructor --
        // -- constructor --
        .begin_initializer(
            "special_two",
            InitializerType::Static,
            "Construct a special fully initialized {struct:universal_outer_struct}",
        )?
        .default(&inner_field, InitializerDefault::DefaultStruct)?
        .default(&delay_field, InitializerDefault::Duration(Duration::from_secs(2)))?
        .end_initializer()?
        // -- end constructor --
        .build()?;

    Ok((declaration, outer_struct))
}

pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let (declaration, handle) = define_outer_struct(lib)?;

    let interface = lib
        .define_interface("universal_interface", "Interface that uses universal types")?
        .begin_callback(
            "on_value",
            "callback that receives and returns a universal struct",
        )?
        .param("value", handle.clone(), "Universal struct to modify")?
        .returns(handle.clone(), "Universal struct to return")?
        .fallback_on_failure(handle.zero_parameter_initializer("init")?)?
        .end_callback()?
        .build_sync()?;

    let invoke = lib
        .define_function("invoke_universal_interface")?
        .doc("invokes a universal interface")?
        .param("value", handle.clone(), "value to apply to the interface")?
        .param(
            "callback",
            interface,
            "interface on which to apply the value",
        )?
        .returns(handle, "return value")?
        .build_static("invoke")?;

    let get_inner_value = lib
        .define_function("universal_outer_struct_get_inner_value")?
        .param("value", declaration, "struct passed by reference")?
        .returns(Primitive::S32, "value of the inner structure")?
        .doc("Get the value of the inner structure")?
        .build_static("get_inner_value")?;

    let echo_name_collision = define_name_collision(lib)?;

    lib.define_static_class("universal_interface_tests")?
        .doc("test methods for universal interface")?
        .static_method(invoke)?
        .static_method(get_inner_value)?
        .static_method(echo_name_collision)?
        .build()?;

    Ok(())
}

/// names that backends could also use for their own identifiers
fn define_name_collision(lib: &mut LibraryBuilder) -> BackTraced<StaticMethod<Unvalidated>> {
    let console = lib
        .define_enum("console")?
        .push("output", "standard output")?
        .doc("Enum named like System.Console in C#")?
        .build()?;

    let name_collision = lib.declare_universal_struct("name_collision")?;
    let name_collision = lib
        .define_universal_struct(name_collision)?
        .doc("Struct whose field names could collide with generated identifiers")?
        .add("value", Primitive::U32, "first value")?
        .add("obj", Primitive::U32, "second value")?
        .add(
            "to_rust",
            Primitive::U32,
            "named like a helper of the JNI bindings",
        )?
        .add(
            "pointer",
            Primitive::U32,
            "named like a helper of the JNI bindings",
        )?
        .add(
            "from_raw",
            Primitive::U32,
            "named like a method of jni's bindings",
        )?
        .end_fields()?
        .build()?;

    let listener = lib
        .define_interface(
            "name_collision_listener",
            "Interface whose parameter names could collide with generated identifiers",
        )?
        .begin_callback("on_value", "receives a value")?
        .param("env", name_collision.clone(), "value")?
        .end_callback()?
        .begin_callback("to_rust", "named like a helper of the JNI bindings")?
        .param(
            "stream",
            console,
            "a value of an enum named like System.Console",
        )?
        .end_callback()?
        .begin_callback("cast_local", "named like a method of jni's bindings")?
        .end_callback()?
        .build_sync()?;

    let echo = lib
        .define_function("echo_name_collision")?
        .doc("Passes its argument to the listener and returns it")?
        .param("env", name_collision.clone(), "value to return")?
        .param("listener", listener, "receives the argument")?
        .returns(name_collision, "the argument")?
        .build_static("echo_name_collision")?;

    Ok(echo)
}
