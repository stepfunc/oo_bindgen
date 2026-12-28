use std::ffi::{CStr, CString};

pub struct StringClass {
    value: CString,
}

impl StringClass {
    fn new() -> Self {
        Self {
            value: CString::new("").unwrap(),
        }
    }
}

pub unsafe fn string_class_create() -> *mut StringClass {
    let string_class = Box::new(StringClass::new());
    Box::into_raw(string_class)
}

pub unsafe fn string_class_destroy(string_class: *mut StringClass) {
    if !string_class.is_null() {
        drop(unsafe { Box::from_raw(string_class) });
    }
}

pub unsafe fn string_class_echo(string_class: *mut StringClass, value: &CStr) -> &CStr {
    let string_class = unsafe { string_class.as_mut() }.unwrap();
    value.clone_into(&mut string_class.value);
    &string_class.value
}

pub unsafe fn string_length(value: &CStr) -> u32 {
    value.to_string_lossy().len() as u32
}

pub struct NamedClass {
    name: CString,
}

pub unsafe fn named_class_create(name: &CStr) -> *mut NamedClass {
    Box::into_raw(Box::new(NamedClass { name: name.into() }))
}

pub unsafe fn named_class_destroy(named_class: *mut NamedClass) {
    if !named_class.is_null() {
        drop(unsafe { Box::from_raw(named_class) });
    }
}

pub unsafe fn named_class_get_name(named_class: *mut NamedClass) -> &'static CStr {
    &unsafe { named_class.as_ref() }.unwrap().name
}

pub(crate) fn titled_names_get_title(value: Option<&crate::ffi::TitledNames>) -> &CStr {
    value.unwrap().title()
}

pub(crate) fn titled_names_get_last_name(value: Option<&crate::ffi::TitledNames>) -> &CStr {
    value.unwrap().names.last_name()
}
