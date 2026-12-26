pub(crate) fn invoke_universal_interface(
    value: crate::ffi::UniversalOuterStruct,
    callback: crate::ffi::UniversalInterface,
) -> crate::ffi::UniversalOuterStruct {
    callback.on_value(value).unwrap()
}

pub(crate) fn universal_outer_struct_get_inner_value(
    value: Option<&crate::ffi::UniversalOuterStruct>,
) -> i32 {
    value.unwrap().inner.value
}

pub(crate) fn echo_name_collision(
    env: crate::ffi::NameCollision,
    listener: crate::ffi::NameCollisionListener,
) -> crate::ffi::NameCollision {
    let copy = crate::ffi::NameCollision {
        value: env.value,
        obj: env.obj,
        to_rust: env.to_rust,
        pointer: env.pointer,
        from_raw: env.from_raw,
    };
    listener.on_value(env);
    listener.to_rust(crate::ffi::Console::Output);
    listener.cast_local();
    copy
}
