use oo_bindgen::model::*;

pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let listener = lib
        .define_interface("initializer_listener", "Interface held by a struct")?
        .build_async()?;

    define_static_only(lib, listener.clone())?;
    define_static_and_normal(lib, listener)?;
    define_two_normal(lib)?;

    Ok(())
}

/// no initializer is a constructor that takes every field, which the static one needs
fn define_static_only(lib: &mut LibraryBuilder, listener: AsynchronousInterface) -> BackTraced<()> {
    let declaration = lib.declare_function_argument_struct("static_only")?;
    lib.define_function_argument_struct(declaration)?
        .doc("Struct whose only initializer is static and takes every field")?
        .add("first", Primitive::S32, "first value")?
        .add("second", Primitive::S32, "second value")?
        .add("listener", listener, "listener")?
        .end_fields()?
        .begin_initializer(
            "create",
            InitializerType::Static,
            "Create a {struct:static_only} from the value of each field",
        )?
        .end_initializer()?
        .build()?;

    Ok(())
}

/// the static initializer comes first, so a search for the full constructor must skip it
fn define_static_and_normal(
    lib: &mut LibraryBuilder,
    listener: AsynchronousInterface,
) -> BackTraced<()> {
    let declaration = lib.declare_function_argument_struct("static_and_normal")?;
    lib.define_function_argument_struct(declaration)?
        .doc("Struct with a static and a normal initializer that both take every field")?
        .add("first", Primitive::S32, "first value")?
        .add("second", Primitive::S32, "second value")?
        .add("listener", listener, "listener")?
        .end_fields()?
        .begin_initializer(
            "create",
            InitializerType::Static,
            "Create a {struct:static_and_normal} from the value of each field",
        )?
        .end_initializer()?
        .add_full_initializer("init")?
        .build()?;

    Ok(())
}

/// the constructors differ only in how many strings they take
fn define_two_normal(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let password = Name::create("password")?;

    let declaration = lib.declare_function_argument_struct("two_normal")?;
    lib.define_function_argument_struct(declaration)?
        .doc("Struct with two normal initializers, one of which defaults a field")?
        .add("certificate", StringType, "path of a certificate")?
        .add("private_key", StringType, "path of a private key")?
        .add(password.clone(), StringType, "password of the private key")?
        .end_fields()?
        .add_full_initializer("init")?
        .begin_initializer(
            "without_password",
            InitializerType::Normal,
            "Initialize a {struct:two_normal} without a password",
        )?
        .default_string(&password, "")?
        .end_initializer()?
        .build()?;

    Ok(())
}
