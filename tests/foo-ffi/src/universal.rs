pub(crate) fn invoke_universal_interface(
    value: crate::ffi::UniversalOuterStruct,
    callback: crate::ffi::UniversalInterface,
) -> crate::ffi::UniversalOuterStruct {
    callback.on_value(value).unwrap()
}

pub(crate) fn echo_name_collision(
    env: crate::ffi::NameCollision,
    listener: crate::ffi::NameCollisionListener,
) -> crate::ffi::NameCollision {
    let copy = crate::ffi::NameCollision {
        value: env.value,
        obj: env.obj,
    };
    listener.on_value(env);
    copy
}
