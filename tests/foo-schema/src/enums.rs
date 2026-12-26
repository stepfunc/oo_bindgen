use oo_bindgen::model::*;

pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    // Define each enum
    let enum_zero_to_five = lib
        .define_enum("enum_zero_to_five")?
        .push("zero", "Zero")?
        .push("one", "One")?
        .push("two", "Two")?
        .push("three", "Three")?
        .push("four", "Four")?
        .push("five", "Five")?
        .doc("0 to 5")?
        .build()?;

    let enum_one_to_six = lib
        .define_enum("enum_one_to_six")?
        .variant("one", 1, "One")?
        .push("two", "Two")?
        .push("three", "Three")?
        .push("four", "Four")?
        .push("five", "Five")?
        .push("six", "Six")?
        .doc("1 to 6")?
        .build()?;

    let enum_disjoint = lib
        .define_enum("enum_disjoint")?
        .variant("five", 5, "Five")?
        .variant("one", 1, "One")?
        .variant("twenty", 20, "Twenty")?
        .variant("four", 4, "Four")?
        .variant("seven", 7, "Seven")?
        .variant("two", 2, "Two")?
        .doc("Disjoint")?
        .build()?;

    let enum_single = lib
        .define_enum("enum_single")?
        .push("single", "Single")?
        .doc("Single")?
        .build()?;

    // Declare each echo function
    let enum_zero_to_five_echo = lib
        .define_function("enum_zero_to_five_echo")?
        .param("value", enum_zero_to_five.clone(), "Enum value")?
        .returns(enum_zero_to_five, "Enum value")?
        .doc("Echo a EnumZeroToFive enum")?
        .build_static_with_same_name()?;

    let enum_one_to_six_echo = lib
        .define_function("enum_one_to_six_echo")?
        .param("value", enum_one_to_six.clone(), "Enum value")?
        .returns(enum_one_to_six, "Enum value")?
        .doc("Echo a EnumOneToSix enum")?
        .build_static_with_same_name()?;

    let enum_disjoint_echo = lib
        .define_function("enum_disjoint_echo")?
        .param("value", enum_disjoint.clone(), "Enum value")?
        .returns(enum_disjoint.clone(), "Enum value")?
        .doc("Echo a EnumDisjoint enum")?
        .build_static_with_same_name()?;

    let enum_single_echo = lib
        .define_function("enum_single_echo")?
        .param("value", enum_single.clone(), "Enum value")?
        .returns(enum_single, "Enum value")?
        .doc("Echo a EnumSingle enum")?
        .build_static_with_same_name()?;

    // Declare static class
    lib.define_static_class("enum_echo_functions")?
        .static_method(enum_zero_to_five_echo)?
        .static_method(enum_one_to_six_echo)?
        .static_method(enum_disjoint_echo)?
        .static_method(enum_single_echo)?
        .doc("Enum echo functions")?
        .build()?;

    define_containers(lib, enum_disjoint)
}

/// Functions that take an enum inside of a struct or a collection
fn define_containers(lib: &mut LibraryBuilder, value: EnumHandle) -> BackTraced<()> {
    let inner = lib.declare_universal_struct("enum_inner")?;
    let inner = lib
        .define_universal_struct(inner)?
        .doc("Struct with an enum")?
        .add("choice", value.clone(), "enum value")?
        .end_fields()?
        .add_full_initializer("init")?
        .build()?;

    let declaration = lib.declare_universal_struct("enum_outer")?;
    let outer = lib
        .define_universal_struct(declaration.clone())?
        .doc("Struct with an enum in a nested struct")?
        .add("inner", inner, "nested struct")?
        .end_fields()?
        .add_full_initializer("init")?
        .build()?;

    let list = lib.define_collection("enum_list", value.clone(), false)?;

    let get_by_value = lib
        .define_function("enum_outer_get_by_value")?
        .param("outer", outer, "struct passed by value")?
        .returns(value.clone(), "enum value in the nested struct")?
        .doc("Get the enum value of a struct passed by value")?
        .build_static("get_by_value")?;

    let get_by_reference = lib
        .define_function("enum_outer_get_by_reference")?
        .param("outer", declaration, "struct passed by reference")?
        .returns(value.clone(), "enum value in the nested struct")?
        .doc("Get the enum value of a struct passed by reference")?
        .build_static("get_by_reference")?;

    let list_contains = lib
        .define_function("enum_list_contains")?
        .param("list", list, "enum values to search")?
        .param("value", value, "enum value to find")?
        .returns(Primitive::Bool, "true if the list contains the value")?
        .doc("Search a list for an enum value")?
        .build_static("list_contains")?;

    lib.define_static_class("enum_container_functions")?
        .static_method(get_by_value)?
        .static_method(get_by_reference)?
        .static_method(list_contains)?
        .doc("Functions that take enum values inside of something else")?
        .build()?;

    Ok(())
}
