use oo_bindgen::model::*;

pub fn define(lib: &mut LibraryBuilder, names: UniversalStructHandle) -> BackTraced<()> {
    // Declare the class
    let string_class = lib.declare_class("string_class")?;

    // Declare each native function
    let constructor = lib
        .define_constructor(string_class.clone())?
        .doc("Create a new StringClass")?
        .build()?;

    let destructor = lib.define_destructor(string_class.clone(), "Destroy a StringClass")?;

    let echo = lib
        .define_method("echo", string_class.clone())?
        .param("value", StringType, "String to echo")?
        .returns(StringType, "Echoed string")?
        .doc("Echo a string")?
        .build()?;

    let string_length = lib
        .define_function("string_length")?
        .param("value", StringType, "String")?
        .returns(Primitive::U32, "String length")?
        .doc("Get the length of a string")?
        .build_static("get_length")?;

    // Define the class
    lib.define_class(&string_class)?
        .constructor(constructor)?
        .destructor(destructor)?
        .method(echo)?
        .static_method(string_length)?
        .doc("StringClass")?
        .build()?;

    define_named_class(lib)?;
    define_titled_names(lib, names)
}

/// A class whose constructor takes only a string
fn define_named_class(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let named_class = lib.declare_class("named_class")?;

    let constructor = lib
        .define_constructor(named_class.clone())?
        .param("name", StringType, "Name of the instance")?
        .doc("Create a new NamedClass")?
        .build()?;

    let destructor = lib.define_destructor(named_class.clone(), "Destroy a NamedClass")?;

    let get_name = lib
        .define_method("get_name", named_class.clone())?
        .returns(StringType, "Name of the instance")?
        .doc("Get the name")?
        .build()?;

    lib.define_class(&named_class)?
        .constructor(constructor)?
        .destructor(destructor)?
        .method(get_name)?
        .doc("NamedClass")?
        .build()?;

    Ok(())
}

/// Functions that take a struct with strings, one of them in a nested struct, by reference
fn define_titled_names(lib: &mut LibraryBuilder, names: UniversalStructHandle) -> BackTraced<()> {
    let declaration = lib.declare_universal_struct("titled_names")?;
    lib.define_universal_struct(declaration.clone())?
        .doc("Names with a title")?
        .add("title", StringType, "somebody's title")?
        .add("names", names, "somebody's names")?
        .end_fields()?
        .add_full_initializer("init")?
        .build()?;

    let get_title = lib
        .define_function("titled_names_get_title")?
        .param("value", declaration.clone(), "struct passed by reference")?
        .returns(StringType, "title")?
        .doc("Get the title")?
        .build_static("get_title")?;

    let get_last_name = lib
        .define_function("titled_names_get_last_name")?
        .param("value", declaration, "struct passed by reference")?
        .returns(StringType, "last name")?
        .doc("Get the last name, which is in the nested struct")?
        .build_static("get_last_name")?;

    lib.define_static_class("titled_names_helpers")?
        .static_method(get_title)?
        .static_method(get_last_name)?
        .doc("Functions that take {struct:titled_names} by reference")?
        .build()?;

    Ok(())
}
