use oo_bindgen::model::*;

pub fn define(lib: &mut LibraryBuilder) -> BackTraced<()> {
    // Declare each echo function
    let duration_ms_echo_func = lib
        .define_function("duration_ms_echo")?
        .param("value", DurationType::Milliseconds, "Duration")?
        .returns(DurationType::Milliseconds, "Duration")?
        .doc("Echo duration as count of milliseconds")?
        .build_static("milliseconds_echo")?;

    let duration_s_echo_func = lib
        .define_function("duration_s_echo")?
        .param("value", DurationType::Seconds, "Duration")?
        .returns(DurationType::Seconds, "Duration")?
        .doc("Echo duration as count of seconds")?
        .build_static("seconds_echo")?;

    // Expose the count that each direction of a conversion produces
    let duration_ms_to_count_func = lib
        .define_function("duration_ms_to_count")?
        .param("value", DurationType::Milliseconds, "Duration")?
        .returns(Primitive::U64, "Count of milliseconds that Rust received")?
        .doc("Count of milliseconds in a duration")?
        .build_static("milliseconds_to_count")?;

    let duration_s_to_count_func = lib
        .define_function("duration_s_to_count")?
        .param("value", DurationType::Seconds, "Duration")?
        .returns(Primitive::U64, "Count of seconds that Rust received")?
        .doc("Count of seconds in a duration")?
        .build_static("seconds_to_count")?;

    let duration_ms_from_count_func = lib
        .define_function("duration_ms_from_count")?
        .param("count", Primitive::U64, "Count of milliseconds")?
        .returns(DurationType::Milliseconds, "Duration")?
        .doc("Duration of a count of milliseconds")?
        .build_static("milliseconds_from_count")?;

    let duration_s_from_count_func = lib
        .define_function("duration_s_from_count")?
        .param("count", Primitive::U64, "Count of seconds")?
        .returns(DurationType::Seconds, "Duration")?
        .doc("Duration of a count of seconds")?
        .build_static("seconds_from_count")?;

    let duration_s_to_ms_func = lib
        .define_function("duration_s_to_ms")?
        .param("value", DurationType::Seconds, "Duration")?
        .returns(DurationType::Milliseconds, "Duration")?
        .doc("Return a duration received in seconds as milliseconds")?
        .build_static("seconds_to_milliseconds")?;

    // Declare static class
    lib.define_static_class("duration_echo_functions")?
        .static_method(duration_ms_echo_func)?
        .static_method(duration_s_echo_func)?
        .static_method(duration_ms_to_count_func)?
        .static_method(duration_s_to_count_func)?
        .static_method(duration_ms_from_count_func)?
        .static_method(duration_s_from_count_func)?
        .static_method(duration_s_to_ms_func)?
        .doc("Duration echos functions")?
        .build()?;

    Ok(())
}
