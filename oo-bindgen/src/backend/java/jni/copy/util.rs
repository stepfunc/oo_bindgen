use std::ffi::c_void;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::OnceLock;

use jni::errors::{Error, Result};
use jni::objects::{Global, JClass, JClassLoader, JObject, JString};
use jni::refs::{LoaderContext, Reference};
use jni::strings::{JNIStr, JNIString};
use jni::{Env, JavaVM};

/// class loader of the library's `NativeFunctions` class, captured when the library is loaded
static LOADER: OnceLock<Global<JClassLoader<'static>>> = OnceLock::new();

/// Implementation of `JNI_OnLoad`
///
/// Captures the class loader of `native_functions` and looks up every bound class, method and
/// field with it, so that later lookups never depend on the class loader of the calling thread.
pub(crate) fn on_load(
    vm: *mut jni::sys::JavaVM,
    native_functions: &JNIStr,
    prime: fn(&mut Env) -> Result<()>,
) -> jni::sys::jint {
    let outcome = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        if vm.is_null() {
            return Err(Error::NullPtr("JavaVM passed to JNI_OnLoad"));
        }
        // safety: the JVM passes a valid pointer
        let vm = unsafe { JavaVM::from_raw(vm) };
        vm.attach_current_thread(|env| {
            capture_loader(env, native_functions)?;
            prime(env)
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
    throw_link_error(&message);
    jni::sys::JNI_ERR
}

/// throw an `UnsatisfiedLinkError` that `System.load` passes on to its caller
fn throw_link_error(message: &str) {
    let thrown = catch_unwind(AssertUnwindSafe(|| -> Result<()> {
        JavaVM::singleton()?.with_top_local_frame(|env| {
            env.throw_new(
                jni::jni_str!("java/lang/UnsatisfiedLinkError"),
                JNIString::new(message),
            )
        })
    }));
    if !matches!(thrown, Ok(Err(Error::JavaException))) {
        // the JVM still fails the load because JNI_OnLoad returns an error
        report(format_args!("{message}"));
    }
}

fn capture_loader(env: &mut Env, native_functions: &JNIStr) -> Result<()> {
    let class = env.find_class(native_functions)?;
    let loader = class.get_class_loader(env)?;
    if !loader.is_null() {
        let _ = LOADER.set(env.new_global_ref(&loader)?);
    }
    Ok(())
}

/// Load the class of a binding with the class loader captured in `JNI_OnLoad`
pub(crate) fn load_class<'local, T: Reference>(
    env: &mut Env<'local>,
    initialize: bool,
) -> Result<JClass<'local>> {
    match LOADER.get() {
        Some(loader) => LoaderContext::Loader(loader).load_class_for_type::<T>(env, initialize),
        None => LoaderContext::None.load_class_for_type::<T>(env, initialize),
    }
}

/// Allocate an object of a bound class without running a constructor
pub(crate) fn alloc<'local, T: Reference>(env: &mut Env<'local>) -> Result<T::Kind<'local>> {
    let class = T::lookup_class(env, &LoaderContext::None)?;
    let class: &JClass = &class;
    let obj = env.alloc_object(class)?;
    // safety: the object is a new local reference to an instance of T's class
    Ok(unsafe { T::kind_from_raw(obj.into_raw()) })
}

/// Copy a Java string into the modified UTF-8 that the native library receives
pub(crate) fn string_to_rust(env: &Env, value: &JString) -> Result<JNIString> {
    Ok(JNIString::from(value.mutf8_chars(env)?))
}

pub(crate) fn string_to_jni<'local>(
    env: &mut Env<'local>,
    value: *const std::os::raw::c_char,
) -> Result<JString<'local>> {
    // safety: the native library returns a valid C string
    let value = unsafe { std::ffi::CStr::from_ptr(value) };
    JString::from_str(env, value.to_string_lossy())
}

/// Create the context of a native interface: a global reference to the Java implementation
pub(crate) fn new_context<'any, T>(env: &Env, obj: &T) -> Result<*mut c_void>
where
    T: Reference + AsRef<JObject<'any>>,
{
    let global: Global<T::GlobalKind> = env.new_global_ref(obj)?;
    Ok(Box::into_raw(Box::new(global)) as *mut c_void)
}

/// Get the Java implementation of a native interface
///
/// # Safety
///
/// `ctx` must come from [new_context] with the same `T` and not have been dropped
pub(crate) unsafe fn context<'a, T: Reference>(ctx: *mut c_void) -> &'a Global<T::GlobalKind> {
    unsafe { &*(ctx as *const Global<T::GlobalKind>) }
}

/// Drop the context of a native interface
///
/// # Safety
///
/// `ctx` must come from [new_context] with the same `T` and is no longer used
pub(crate) unsafe fn drop_context<T: Reference>(ctx: *mut c_void) {
    let global = unsafe { Box::from_raw(ctx as *mut Global<T::GlobalKind>) };
    // drop the reference on an attached thread so it isn't attached and detached again
    let outcome = catch_unwind(AssertUnwindSafe(move || {
        JavaVM::singleton()?.attach_current_thread(|_| -> Result<()> {
            drop(global);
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
pub(crate) fn call_java<T>(
    callback: &str,
    fallback: T,
    call: impl FnOnce(&mut Env) -> Result<T>,
) -> T {
    let outcome = catch_unwind(AssertUnwindSafe(|| -> Result<Option<T>> {
        JavaVM::singleton()?.attach_current_thread(|env| {
            let result = catch_unwind(AssertUnwindSafe(|| call(env)));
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
