use crate::ffi::{EnumDisjoint, EnumOneToSix, EnumSingle, EnumZeroToFive};

pub fn enum_zero_to_five_echo(value: EnumZeroToFive) -> EnumZeroToFive {
    value
}

pub fn enum_one_to_six_echo(value: EnumOneToSix) -> EnumOneToSix {
    value
}

pub fn enum_disjoint_echo(value: EnumDisjoint) -> EnumDisjoint {
    value
}

pub fn enum_single_echo(value: EnumSingle) -> EnumSingle {
    value
}

pub(crate) fn enum_outer_get_by_value(outer: crate::ffi::EnumOuter) -> EnumDisjoint {
    outer.inner.choice()
}

pub(crate) fn enum_outer_get_by_reference(outer: Option<&crate::ffi::EnumOuter>) -> EnumDisjoint {
    outer.unwrap().inner.choice()
}

pub struct EnumList {
    values: Vec<EnumDisjoint>,
}

pub unsafe fn enum_list_create() -> *mut EnumList {
    Box::into_raw(Box::new(EnumList { values: Vec::new() }))
}

pub unsafe fn enum_list_destroy(list: *mut EnumList) {
    if !list.is_null() {
        drop(unsafe { Box::from_raw(list) });
    }
}

pub unsafe fn enum_list_add(list: *mut EnumList, value: EnumDisjoint) {
    if let Some(list) = unsafe { list.as_mut() } {
        list.values.push(value);
    }
}

pub unsafe fn enum_list_contains(list: *mut EnumList, value: EnumDisjoint) -> bool {
    unsafe { list.as_ref() }.is_some_and(|x| x.values.contains(&value))
}
