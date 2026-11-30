use oo_bindgen::model::*;

pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let destruction_flag = define_destruction_flag(lib)?;

    // Declare the class
    let test_class = lib.declare_class("test_class")?;

    // Declare each native function
    let constructor = lib
        .define_constructor(test_class.clone())?
        .param("value", Primitive::U32, "Value")?
        .doc(doc("Create a new {class:test_class}")
            .details("Here are some details about {class:test_class}. You can call {class:test_class.get_value()} method.")
            .details("Here is a reference to a constructor {class:test_class.[constructor]} and to a destructor {class:test_class.[destructor]}.")
            .details("Here are some details about the struct {struct:structure}. It has the {struct:structure.boolean_true} element" )
            .details("Here are some details about {enum:enum_zero_to_five}. It has the {enum:enum_zero_to_five.two} variant.")
            .details("Here are some details about {interface:callback_interface}. It has the {interface:callback_interface.on_value()} callback.")
            .details("Here's a {null}. Here's the {iterator}.")
            .warning("And here's a dangerous warning! Do not use {class:test_class.get_value()}"),
        )?
        .build()?;

    let destructor = lib.define_destructor(test_class.clone(), "Destroy a {class:test_class}")?;

    let get_value = lib
        .define_method("get_value", test_class.clone())?
        .returns(Primitive::U32, "Current value")?
        .doc("Get the value")?
        .build()?;

    let increment_value = lib
        .define_method("increment_value", test_class.clone())?
        .doc("Increment value")?
        .build()?;

    let observe_destruction = lib
        .define_method("observe_destruction", test_class.clone())?
        .param(
            "flag",
            destruction_flag,
            "Flag to set when this instance is destroyed",
        )?
        .doc("Set {param:flag} when this instance is destroyed, so a test can observe when that happens")?
        .build()?;

    let construction_counter = lib
        .define_function("construction_counter")?
        .returns(Primitive::U32, "Number of calls to the constructor")?
        .doc("Get number of calls to the constructor")?
        .build_static("construction_counter")?;

    // Define the class
    let _test_class = lib
        .define_class(&test_class)?
        .constructor(constructor)?
        .destructor(destructor)?
        .method(get_value)?
        .method(increment_value)?
        .method(observe_destruction)?
        .static_method(construction_counter)?
        .custom_destroy("shutdown")?
        .doc("A test class")?
        .build()?;

    Ok(())
}

/// A flag that a test owns, set when the instance it observes is destroyed
fn define_destruction_flag(lib: &mut LibraryBuilder) -> BackTraced<ClassDeclarationHandle> {
    let destruction_flag = lib.declare_class("destruction_flag")?;

    let constructor = lib
        .define_constructor(destruction_flag.clone())?
        .doc("Create a flag that isn't set")?
        .build()?;

    let destructor = lib.define_destructor(
        destruction_flag.clone(),
        "Destroy a {class:destruction_flag}",
    )?;

    let is_set = lib
        .define_method("is_set", destruction_flag.clone())?
        .returns(
            Primitive::Bool,
            "True once the instance this flag observes was destroyed",
        )?
        .doc("Check whether the observed instance was destroyed")?
        .build()?;

    lib.define_class(&destruction_flag)?
        .constructor(constructor)?
        .destructor(destructor)?
        .method(is_set)?
        .doc("Observes the destruction of another instance, independently of that instance")?
        .build()?;

    Ok(destruction_flag)
}
