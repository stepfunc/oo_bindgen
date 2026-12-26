use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

// a cleanup thread can destroy instances while a test creates others
static CONSTRUCTION_COUNTER: AtomicU32 = AtomicU32::new(0);

pub struct TestClass {
    value: u32,
    destroyed: Option<Arc<AtomicBool>>,
}

impl Drop for TestClass {
    fn drop(&mut self) {
        if let Some(flag) = &self.destroyed {
            flag.store(true, Ordering::SeqCst);
        }
    }
}

pub unsafe fn test_class_create(value: u32) -> *mut TestClass {
    CONSTRUCTION_COUNTER.fetch_add(1, Ordering::SeqCst);
    let testclass = Box::new(TestClass {
        value,
        destroyed: None,
    });
    Box::into_raw(testclass)
}

pub unsafe fn test_class_destroy(testclass: *mut TestClass) {
    CONSTRUCTION_COUNTER.fetch_sub(1, Ordering::SeqCst);
    if !testclass.is_null() {
        drop(unsafe { Box::from_raw(testclass) });
    };
}

pub unsafe fn test_class_get_value(testclass: *const TestClass) -> u32 {
    let testclass = unsafe { testclass.as_ref() }.unwrap();
    testclass.value
}

pub unsafe fn test_class_increment_value(testclass: *mut TestClass) {
    let testclass = unsafe { testclass.as_mut() }.unwrap();
    testclass.value += 1;
}

pub unsafe fn test_class_observe_destruction(
    testclass: *mut TestClass,
    flag: *mut DestructionFlag,
) {
    let testclass = unsafe { testclass.as_mut() }.unwrap();
    let flag = unsafe { flag.as_ref() }.unwrap();
    testclass.destroyed = Some(flag.0.clone());
}

pub unsafe fn create_observed(value: u32, flag: *mut DestructionFlag) -> *mut TestClass {
    let instance = unsafe { test_class_create(value) };
    unsafe { test_class_observe_destruction(instance, flag) };
    instance
}

pub unsafe fn hand_over_instance(
    value: u32,
    flag: *mut DestructionFlag,
    valid_label: bool,
    receiver: crate::ffi::InstanceReceiver,
) {
    let Some(on_instance) = receiver.on_instance else {
        return;
    };
    let instance = unsafe { create_observed(value, flag) };
    if valid_label {
        receiver.on_instance(crate::ffi::InstanceLabel::First, instance);
    } else {
        // through the pointer, so that a label that isn't a value of the enum reaches the binding
        on_instance(-1, instance, receiver.ctx);
    }
}

pub unsafe fn construction_counter() -> u32 {
    CONSTRUCTION_COUNTER.load(Ordering::SeqCst)
}

/// Shared with the instance it observes, so it outlives that instance
pub struct DestructionFlag(Arc<AtomicBool>);

pub unsafe fn destruction_flag_create() -> *mut DestructionFlag {
    Box::into_raw(Box::new(DestructionFlag(Arc::new(AtomicBool::new(false)))))
}

pub unsafe fn destruction_flag_destroy(flag: *mut DestructionFlag) {
    if !flag.is_null() {
        drop(unsafe { Box::from_raw(flag) });
    }
}

pub unsafe fn destruction_flag_is_set(flag: *mut DestructionFlag) -> bool {
    let flag = unsafe { flag.as_ref() }.unwrap();
    flag.0.load(Ordering::SeqCst)
}

/// Clones the observed flag, ending the borrow of the instance before running code that may
/// destroy it
unsafe fn observed_flag(testclass: *mut TestClass) -> Arc<AtomicBool> {
    let testclass = unsafe { testclass.as_ref() }.unwrap();
    testclass
        .destroyed
        .clone()
        .expect("observe_destruction() wasn't called")
}

pub unsafe fn test_class_destroyed_during_call(
    testclass: *mut TestClass,
    collector: crate::ffi::Collector,
) -> bool {
    let flag = unsafe { observed_flag(testclass) };
    collector.collect();
    flag.load(Ordering::SeqCst)
}

pub unsafe fn arg_destroyed_during_call(
    instance: *mut TestClass,
    collector: crate::ffi::Collector,
) -> bool {
    let flag = unsafe { observed_flag(instance) };
    collector.collect();
    flag.load(Ordering::SeqCst)
}

/// Lives apart from the instance, which the collector may destroy while the result is converted
pub struct DestructionProbe {
    flag: Arc<AtomicBool>,
    // dropped once it has run, so the leaked probe doesn't keep the binding's callback alive
    collector: Option<crate::ffi::Collector>,
    value: bool,
    done: bool,
}

pub unsafe fn test_class_destroyed_during_conversion(
    testclass: *mut TestClass,
    collector: crate::ffi::Collector,
) -> crate::ffi::ProbeResult {
    let probe = Box::new(DestructionProbe {
        flag: unsafe { observed_flag(testclass) },
        collector: Some(collector),
        value: false,
        done: false,
    });
    // leaked: a caller can keep the iterator past this call, and a collector can request another
    // probe while this one is in use, so each keeps its own storage; tests create a handful
    let destroyed: *mut DestructionProbe = Box::leak(probe);
    crate::ffi::ProbeResult { destroyed }
}

pub unsafe fn destruction_probe_next(probe: *mut DestructionProbe) -> *const bool {
    let probe = unsafe { probe.as_mut() }.unwrap();
    if probe.done {
        return std::ptr::null();
    }
    probe.done = true;
    if let Some(collector) = probe.collector.take() {
        collector.collect();
    }
    probe.value = probe.flag.load(Ordering::SeqCst);
    &probe.value
}
