use oo_bindgen::model::*;

pub(crate) fn define(
    lib: &mut LibraryBuilder,
    names: UniversalStructHandle,
    callback: AsynchronousInterface,
) -> BackTraced<()> {
    let error_type = lib
        .define_error_type(
            "my_error",
            "my_exception",
            ExceptionType::UncheckedException,
        )?
        .add_error("bad_password", "Wrong password!")?
        .add_null_error("null_argument", "Provided argument was NULL")?
        .doc("Errors returned by the various functions")?
        .build()?;

    let my_class = lib.declare_class("class_with_password")?;

    let get_special_number_fb = lib
        .define_function("get_special_value")?
        .param("password", StringType, "secret password")?
        .returns(Primitive::U32, "unlocked value")?
        .fails_with(error_type.clone())?
        .doc("Use a password to retrieve a secret value")?
        .build_static_with_same_name()?;

    let get_magic_number_fn = lib
        .define_function("get_magic_number")?
        .returns(Primitive::U32, "the magic number")?
        .fails_with(error_type.clone())?
        .doc("Retrieve a value without arguments from a function that can fail")?
        .build_static_with_same_name()?;

    let get_struct_fn = lib
        .define_function("validate_password")?
        .param("password", StringType, "secret password")?
        .fails_with(error_type.clone())?
        .doc("Use a password to retrieve a struct")?
        .build_static_with_same_name()?;

    let echo_password_fn = lib
        .define_function("echo_password")?
        .param("password", StringType, "secret password")?
        .returns(StringType, "The password")?
        .fails_with(error_type.clone())?
        .doc("Use a password and echoes it if it's valid")?
        .build_static_with_same_name()?;

    let credentials = lib.declare_function_argument_struct("credentials")?;
    let credentials = lib
        .define_function_argument_struct(credentials)?
        .doc("A password and its owner")?
        .add(
            "audit",
            callback.clone(),
            "Callback, which is released unused",
        )?
        .add("password", StringType, "secret password")?
        .add("owner", names, "Name of the owner")?
        .end_fields()?
        .add_full_initializer("init")?
        .build()?;

    let check_credentials_fn = lib
        .define_function("check_credentials")?
        .param("callback", callback, "Callback, which is released unused")?
        .param("credentials", credentials, "Password and its owner")?
        .fails_with(error_type.clone())?
        .doc("Check the password of some credentials")?
        .build_static_with_same_name()?;

    let constructor = lib
        .define_constructor(my_class.clone())?
        .param("password", StringType, "secret password")?
        .fails_with(error_type.clone())?
        .doc("Use a password to allocate a class")?
        .build()?;

    let get_special_value = lib
        .define_method("get_special_value", my_class.clone())?
        .returns(Primitive::U32, "special value")?
        .fails_with(error_type)?
        .doc("extract a special value from the class instance")?
        .build()?;

    let destructor = lib.define_destructor(my_class.clone(), "Destroy an instance")?;

    lib.define_class(&my_class)?
        .constructor(constructor)?
        .destructor(destructor)?
        .method(get_special_value)?
        .static_method(get_special_number_fb)?
        .static_method(get_magic_number_fn)?
        .static_method(get_struct_fn)?
        .static_method(echo_password_fn)?
        .static_method(check_credentials_fn)?
        .doc("A very special class")?
        .build()?;

    Ok(())
}
