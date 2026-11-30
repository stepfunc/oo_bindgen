use oo_bindgen::model::*;

pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    let destruction_flag = define_destruction_flag(lib)?;

    let collector = lib
        .define_interface(
            "collector",
            "Runs the garbage collector while native code is running",
        )?
        .begin_callback("collect", "Collect garbage and run pending cleanup")?
        .end_callback()?
        // owned by native code, so a probe can run it after the call that received it returns
        .build_async()?;

    // u8 rather than bool: the JNI generator can't convert an iterator of bool
    let probe_iterator = lib.define_iterator("destruction_probe", Primitive::U8)?;
    let probe_result = lib.declare_function_return_struct("probe_result")?;
    let probe_result = lib
        .define_function_return_struct(probe_result)?
        .add(
            "destroyed",
            probe_iterator,
            "One value, read while the result is converted: 1 if the instance was destroyed by then, 0 if not",
        )?
        .doc("Result whose conversion calls back into native code")?
        .end_fields()?
        .build()?;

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
            destruction_flag.clone(),
            "Flag to set when this instance is destroyed",
        )?
        .doc("Set {param:flag} when this instance is destroyed, so a test can observe when that happens")?
        .build()?;

    let destroyed_during_call = lib
        .define_method("destroyed_during_call", test_class.clone())?
        .param("collector", collector.clone(), "Run while this method is running")?
        .returns(
            Primitive::Bool,
            "True if this instance was destroyed while the collector ran",
        )?
        .doc("Run {param:collector}, then report whether this instance was destroyed. Requires {class:test_class.observe_destruction()}.")?
        .build()?;

    let destroyed_during_conversion = lib
        .define_method("destroyed_during_conversion", test_class.clone())?
        .param(
            "collector",
            collector.clone(),
            "Run while the result is converted",
        )?
        .returns(probe_result, "Result whose conversion runs the collector")?
        .doc("Return a result whose conversion runs {param:collector}, then reports whether this instance was destroyed. Requires {class:test_class.observe_destruction()}.")?
        .build()?;

    let arg_destroyed_during_call = lib
        .define_function("arg_destroyed_during_call")?
        .param("instance", test_class.clone(), "Instance to observe")?
        .param("collector", collector, "Run while this function is running")?
        .returns(
            Primitive::Bool,
            "True if the instance was destroyed while the collector ran",
        )?
        .doc("Run {param:collector}, then report whether {param:instance} was destroyed. Requires {class:test_class.observe_destruction()}.")?
        .build_static("arg_destroyed_during_call")?;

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
        .method(destroyed_during_call)?
        .method(destroyed_during_conversion)?
        .static_method(arg_destroyed_during_call)?
        .static_method(construction_counter)?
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
