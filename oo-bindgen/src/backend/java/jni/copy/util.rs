//! Runtime support for the generated bindings
//!
//! Like the C, C++ and .NET bindings, the generated code trusts what the native library hands
//! it: C strings, iterators, collections and the contexts of interfaces are valid for as long as
//! the native library's documentation says. The `unsafe` blocks here and in the generated code
//! rely on that contract.

use std::ffi::{c_void, CString};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};

use jni::errors::{Error, Result};
use jni::objects::{JClass, JObject, JString};
use jni::refs::{LoaderContext, Reference};
use jni::strings::{JNIStr, JNIString};
use jni::{Env, JavaVM};

use crate::java::{ArrayList, List};

/// Implementation of `JNI_OnLoad`
///
/// Looks up every bound class, method and field with the class loader of `native_functions`.
/// Each binding caches what it looks up, so later calls never depend on the class loader of the
/// calling thread.
pub(crate) fn on_load(
    vm: *mut jni::sys::JavaVM,
    native_functions: &JNIStr,
    prime: fn(&mut Env, &LoaderContext) -> Result<()>,
) -> jni::sys::jint {
    let outcome = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        if vm.is_null() {
            return Err(Error::NullPtr("JavaVM passed to JNI_OnLoad"));
        }
        // safety: the JVM passes a valid pointer
        let vm = unsafe { JavaVM::from_raw(vm) };
        vm.attach_current_thread(|env| {
            let class = env.find_class(native_functions)?;
            // a null loader is the bootstrap loader, which `Loader` uses as is, while
            // `LoaderContext::None` would try the thread's context loader first
            let loader = class.get_class_loader(env)?;
            prime(env, &LoaderContext::Loader(&loader))
        })
    }));

    let message = match outcome {
        Ok(Ok(())) => return jni::sys::JNI_VERSION_1_8,
        Ok(Err(err)) => format!("unable to initialize the Java bindings: {err}"),
        Err(payload) => format!(
            "panic while initializing the Java bindings: {}",
            panic_message(payload)
        ),
    };
    // on stderr too, since callers can catch or wrap the exception far from the cause
    report(format_args!("{message}"));
    throw_link_error(&message);
    jni::sys::JNI_ERR
}

/// throw an `UnsatisfiedLinkError` that `System.load` passes on to its caller
///
/// If the throw fails, the JVM still fails the load because `JNI_OnLoad` returns an error.
fn throw_link_error(message: &str) {
    let _ = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        JavaVM::singleton()?.with_top_local_frame(|env| {
            env.throw_new(
                jni::jni_str!("java/lang/UnsatisfiedLinkError"),
                JNIString::new(message),
            )
        })
    }));
}

/// Allocate an object of a bound class without running a constructor and `fill` it, in a local
/// frame with room for `fields` references that are freed once the object is filled
pub(crate) fn new_object<'local, T: Reference>(
    env: &mut Env<'local>,
    fields: usize,
    fill: impl for<'a> FnOnce(&mut Env<'a>, &T::Kind<'a>) -> Result<()>,
) -> Result<T::Kind<'local>> {
    env.with_local_frame_returning_local::<_, T, Error>(fields + 1, |env| {
        let class = T::lookup_class(env, &LoaderContext::None)?;
        let class: &JClass = &class;
        let obj = env.alloc_object(class)?;
        // safety: the object is a new local reference to an instance of T's class
        let obj = unsafe { T::kind_from_raw(obj.into_raw()) };
        fill(env, &obj)?;
        Ok(obj)
    })
}

/// Copy a Java string into the UTF-8 that the native library receives, or throw an
/// `IllegalArgumentException` if a C string can't hold it unchanged
pub(crate) fn string_to_rust(env: &mut Env, value: &JString) -> Result<CString> {
    let chars = value.mutf8_chars(env)?;
    let string = chars.to_str();
    // decoding replaces what it can't decode, which then doesn't encode to the same characters
    if *JNIString::new(&string) != *chars {
        return Err(illegal_argument(env, "string has an unpaired surrogate"));
    }
    CString::new(string.into_owned())
        .map_err(|_| illegal_argument(env, "string has a NUL character"))
}

/// Throw an `IllegalArgumentException`, returning the error that leaves it pending
fn illegal_argument(env: &mut Env, message: &str) -> Error {
    let class = jni::jni_str!("java/lang/IllegalArgumentException");
    match env.throw_new(class, JNIString::new(message)) {
        Ok(()) => Error::JavaException,
        Err(err) => err,
    }
}

pub(crate) fn string_to_jni<'local>(
    env: &mut Env<'local>,
    value: *const std::os::raw::c_char,
) -> Result<JString<'local>> {
    // safety: the native library returns a valid C string
    let value = unsafe { std::ffi::CStr::from_ptr(value) };
    JString::from_str(env, value.to_string_lossy())
}

/// Convert a native iterator into a Java list, converting each item before advancing
pub(crate) fn to_list<'local, I, T>(
    env: &mut Env<'local>,
    iter: *mut I,
    next: unsafe extern "C" fn(*mut I) -> *const T,
    convert: impl for<'a> Fn(&mut Env<'a>, &T) -> Result<JObject<'a>>,
) -> Result<List<'local>> {
    let list = ArrayList::new(env)?;
    // safety: the native library passes a valid iterator, whose item is valid until the next call
    while let Some(item) = unsafe { next(iter).as_ref() } {
        env.with_local_frame(1, |env| -> Result<()> {
            let item = convert(env, item)?;
            list.add(env, &item)?;
            Ok(())
        })?;
    }
    Ok(list.into())
}

/// How the native library creates a collection
pub(crate) enum Create<T> {
    Empty(unsafe extern "C" fn() -> *mut T),
    WithReserve(unsafe extern "C" fn(u32) -> *mut T),
}

/// A native collection built from a Java list, which is destroyed when dropped
pub(crate) struct NativeCollection<T> {
    inner: *mut T,
    destroy: unsafe extern "C" fn(*mut T),
}

impl<T> std::ops::Deref for NativeCollection<T> {
    type Target = *mut T;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T> Drop for NativeCollection<T> {
    fn drop(&mut self) {
        // safety: the collection was created by the native library and is no longer used
        unsafe { (self.destroy)(self.inner) }
    }
}

/// Build a native collection from a Java list, with `add` converting each item and adding it
pub(crate) fn from_list<T>(
    env: &mut Env,
    list: &List,
    create: Create<T>,
    add: impl for<'a> Fn(&mut Env<'a>, *mut T, JObject<'a>) -> Result<()>,
    destroy: unsafe extern "C" fn(*mut T),
) -> Result<NativeCollection<T>> {
    // safety: the native library's functions to create a collection have no preconditions
    let inner = match create {
        Create::Empty(create) => unsafe { create() },
        Create::WithReserve(create) => {
            let size = list.size(env)?;
            let size = <u32 as std::convert::TryFrom<i32>>::try_from(size)
                .map_err(|_| Error::ParseFailed(format!("List.size() returned {size}")))?;
            unsafe { create(size) }
        }
    };
    let collection = NativeCollection { inner, destroy };
    let it = list.iterator(env)?;
    while it.has_next(env)? {
        env.with_local_frame(1, |env| -> Result<()> {
            let item = it.next(env)?;
            add(env, collection.inner, item)
        })?;
    }
    Ok(collection)
}

/// An instance that native code handed over, which it destroys unless a Java wrapper adopts it
///
/// Native code owns the instance from the moment it receives it until the wrapper exists, so
/// whatever fails in between, such as converting another argument first or constructing the
/// wrapper, destroys it exactly once. The wrapper's constructor registers its cleanup as its last
/// step, so a constructor that throws has registered none.
pub(crate) struct Owned<T> {
    instance: *mut T,
    destroy: unsafe extern "C" fn(*mut T),
}

impl<T> Owned<T> {
    pub(crate) fn new(instance: *mut T, destroy: unsafe extern "C" fn(*mut T)) -> Self {
        Self { instance, destroy }
    }

    /// Construct the wrapper from the instance's address, which then owns the instance
    pub(crate) fn adopt<R: Reference>(
        self,
        wrap: impl FnOnce(jni::sys::jlong) -> Result<R>,
    ) -> Result<R> {
        let wrapper = wrap(self.instance as jni::sys::jlong)?;
        // JNI allows constructing an object to return null without throwing
        if wrapper.is_null() {
            return Err(Error::NullPtr("wrapper of an instance handed over by native code"));
        }
        std::mem::forget(self);
        Ok(wrapper)
    }
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        if !self.instance.is_null() {
            // safety: the native library handed over the instance and no wrapper adopted it
            unsafe { (self.destroy)(self.instance) }
        }
    }
}

/// Create the context of a native interface: a global reference to the Java implementation
pub(crate) fn new_context(env: &Env, obj: &JObject) -> Result<*mut c_void> {
    Ok(env.new_global_ref(obj)?.into_raw().cast())
}

/// Release the context of a native interface, which the native library does once
pub(crate) extern "C" fn drop_context(ctx: *mut c_void) {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        // a scoped attach, so that a native thread which only releases an interface isn't left
        // attached as a non-daemon thread that keeps the JVM from exiting
        JavaVM::singleton()?.attach_current_thread_for_scope(|env| -> Result<()> {
            // safety: the context is the global reference that `new_context` created
            drop(unsafe { env.global_from_raw::<JObject>(ctx.cast()) });
            Ok(())
        })
    }));
    match outcome {
        Ok(Ok(())) => {}
        Ok(Err(err)) => report(format_args!("unable to release a Java interface: {err}")),
        Err(payload) => report(format_args!(
            "panic while releasing a Java interface: {}",
            panic_message(payload)
        )),
    }
}

/// Call a Java callback from native code, returning `fallback` if it fails
///
/// Failures never unwind into native code. They are reported on stderr instead of through the
/// library's logging, since the failing callback could be the logger: a Java exception with its
/// stack trace, any other error or panic with the name of the callback. A Java exception left
/// pending by the callback selects the fallback even if the call returned a value.
///
/// `ctx` is the context that the native library passes to the callbacks of an interface whose
/// Java implementation, an instance of `T`, is lent to `call`.
pub(crate) fn call_java<T: Reference, R>(
    callback: &str,
    ctx: *mut c_void,
    fallback: R,
    call: impl for<'local> FnOnce(&mut Env<'local>, &T::Kind<'local>) -> Result<R>,
) -> R {
    let outcome = catch_unwind(AssertUnwindSafe(|| -> Result<Option<R>> {
        JavaVM::singleton()?.attach_current_thread(|env| {
            // safety: the context is a global reference to an instance of T from `new_context`,
            // which outlives the call, and `call` only borrows this view of it
            let this = unsafe { T::kind_from_raw(ctx.cast()) };
            let result = catch_unwind(AssertUnwindSafe(|| call(env, &this)));
            let threw = describe_exception(env);
            Ok(match result {
                Err(payload) => {
                    report_panic(callback, payload);
                    None
                }
                // already described
                _ if threw => None,
                Ok(Ok(value)) => Some(value),
                Ok(Err(err)) => {
                    report(format_args!("Java callback {callback} failed: {err}"));
                    None
                }
            })
        })
    }));

    match outcome {
        Ok(Ok(Some(value))) => return value,
        Ok(Ok(None)) => {}
        Ok(Err(err)) => report(format_args!("Java callback {callback} failed: {err}")),
        Err(payload) => report_panic(callback, payload),
    }
    fallback
}

/// print a pending Java exception and its stack trace to `System.err` and clear it
fn describe_exception(env: &Env) -> bool {
    let pending = env.exception_check();
    if pending {
        env.exception_describe();
        env.exception_clear();
    }
    pending
}

fn report_panic(callback: &str, payload: Box<dyn std::any::Any + Send>) {
    report(format_args!(
        "panic in Java callback {callback}: {}",
        panic_message(payload)
    ));
}

/// write a diagnostic to stderr, ignoring failures since there's nowhere else to report them
fn report(message: std::fmt::Arguments) {
    let _ = writeln!(std::io::stderr(), "{message}");
}

fn panic_message(payload: Box<dyn std::any::Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(x) => *x,
        Err(payload) => match payload.downcast::<&str>() {
            Ok(x) => x.to_string(),
            Err(payload) => {
                // dropping an arbitrary payload could panic again
                std::mem::forget(payload);
                "unknown panic payload".to_string()
            }
        },
    }
}
