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
        drop(Box::from_raw(testclass));
    };
}

pub unsafe fn test_class_get_value(testclass: *const TestClass) -> u32 {
    let testclass = testclass.as_ref().unwrap();
    testclass.value
}

pub unsafe fn test_class_increment_value(testclass: *mut TestClass) {
    let testclass = testclass.as_mut().unwrap();
    testclass.value += 1;
}

pub unsafe fn test_class_observe_destruction(
    testclass: *mut TestClass,
    flag: *mut DestructionFlag,
) {
    let testclass = testclass.as_mut().unwrap();
    let flag = flag.as_ref().unwrap();
    testclass.destroyed = Some(flag.0.clone());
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
        drop(Box::from_raw(flag));
    }
}

pub unsafe fn destruction_flag_is_set(flag: *mut DestructionFlag) -> bool {
    let flag = flag.as_ref().unwrap();
    flag.0.load(Ordering::SeqCst)
}

/// Clones the observed flag, ending the borrow of the instance before running code that may
/// destroy it
unsafe fn observed_flag(testclass: *mut TestClass) -> Arc<AtomicBool> {
    let testclass = testclass.as_ref().unwrap();
    testclass
        .destroyed
        .clone()
        .expect("observe_destruction() wasn't called")
}

pub unsafe fn test_class_destroyed_during_call(
    testclass: *mut TestClass,
    collector: crate::ffi::Collector,
) -> bool {
    let flag = observed_flag(testclass);
    collector.collect();
    flag.load(Ordering::SeqCst)
}

pub unsafe fn arg_destroyed_during_call(
    instance: *mut TestClass,
    collector: crate::ffi::Collector,
) -> bool {
    let flag = observed_flag(instance);
    collector.collect();
    flag.load(Ordering::SeqCst)
}

/// Lives apart from the instance, which the collector may destroy while the result is converted
pub struct DestructionProbe {
    flag: Arc<AtomicBool>,
    collector: crate::ffi::Collector,
    value: u8,
    done: bool,
}

thread_local! {
    // the iterator must outlive the call that returns it; the next call replaces it
    static PROBE: std::cell::RefCell<Option<Box<DestructionProbe>>> = const { std::cell::RefCell::new(None) };
}

pub unsafe fn test_class_destroyed_during_conversion(
    testclass: *mut TestClass,
    collector: crate::ffi::Collector,
) -> crate::ffi::ProbeResult {
    let probe = Box::new(DestructionProbe {
        flag: observed_flag(testclass),
        collector,
        value: 0,
        done: false,
    });
    let destroyed = PROBE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let probe: &mut DestructionProbe = slot.insert(probe);
        probe as *mut DestructionProbe
    });
    crate::ffi::ProbeResult { destroyed }
}

pub unsafe fn destruction_probe_next(probe: *mut DestructionProbe) -> *const u8 {
    let probe = probe.as_mut().unwrap();
    if probe.done {
        return std::ptr::null();
    }
    probe.done = true;
    probe.collector.collect();
    probe.value = u8::from(probe.flag.load(Ordering::SeqCst));
    &probe.value
}
