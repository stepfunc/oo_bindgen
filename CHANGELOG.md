### Unreleased ###
* :beetle: A C++ class whose constructor takes a single string can be constructed from a string literal with MSVC in its default mode, which chose a private constructor and failed to compile. The generated C++ classes hold a pointer to their own C type instead of a `void*`.

### 0.9.0 ###
* :bell: The generated Java library targets Java 17 (`maven.compiler.release` 17) instead of Java 8.
* :bell: The generated C# library targets .NET 8 (`net8.0`, C# 12) instead of .NET Standard 2.0, so it no longer supports .NET Framework, and the `--target-dotnet-framework` option is gone. A callback with a default is a default interface method, so an implementation overrides only the callbacks it needs.
* :bell: The generated C# library enables nullable reference types. No argument, return value, struct field or callback argument is nullable, so passing null is a compiler warning. The package drops its `System.Collections.Immutable` dependency, which .NET 8 includes, and the `build/net45` targets files that copied the native library for .NET Framework.
* :wrench: C# callbacks reach native code as function pointers to `UnmanagedCallersOnly` methods instead of marshalled delegates, so a callback skips the marshalling stub and the callback structs are blittable. The generated project allows unsafe code.
* :star: The generated C# library calls native code through source-generated `LibraryImport` declarations, disables runtime marshalling, and is marked trimmable and AOT-compatible, so an application can publish it with trimming or NativeAOT. Each native function has one C# declaration, plus a wrapper that throws if it has an error type, instead of three layers. See [#140](https://github.com/stepfunc/oo_bindgen/issues/140).
* :bell: The JNI generator targets jni 0.22, so a crate that builds the Java bindings must depend on `jni = "0.22"`. The generated code no longer aborts the process: a native method that fails throws a Java exception, and a Java callback that throws or fails prints the error to stderr and returns its fallback. `JNI_OnLoad` looks up every class with the class loader of the bindings and registers the native methods. If a class is missing or a native method's signature doesn't match, it prints the error to stderr and throws `UnsatisfiedLinkError`.
* :beetle: Native methods are registered when the library loads instead of being looked up by their JNI symbols, which were wrong for a group id containing an underscore. Such a library can now be loaded.
* :bell: Every callback that returns a value needs a fallback, the value returned to native code when the callback fails. Declare it with `fallback_on_failure()`. A default from `returns_with_default()` serves as the fallback unless the callback also declares one, as a callback whose default grants permission should.
* :bell: A callback can't return an opaque struct, or a struct that contains a string or an opaque struct, directly or in a nested struct. Native code read a returned string after nothing owned it anymore, and bindings can't construct the default or fallback of an opaque struct.
* :bell: Names can't be `stdin`, `stdout`, `stderr` or `errno`, which C libraries define as macros. A schema using one built on Linux but failed to compile with MSVC.
* :shield: A C# or C++ callback that throws prints the exception to stderr and returns its fallback to native code. The exception previously unwound into native code, which is undefined behavior in C++ and terminates a .NET process. The C++ bindings therefore always need exception support, which only libraries without enums or errors could do without before.
* :beetle: Callback defaults and fallbacks, and struct initializers in C, C++, C# and Java, compile to their declared value, including NaN, infinity, fractional floats, the 64-bit extremes and durations in seconds. The C header includes `<math.h>` for `NAN` and `INFINITY`. C++ and C# return a fallback to native code without converting it, struct fallbacks included. A plain duration that `std::chrono` or `TimeSpan` can't represent is returned unchanged.
* :wrench: The JNI generator can convert an iterator of `bool`. See [#139](https://github.com/stepfunc/oo_bindgen/issues/139).
* :shield: C# classes hold their native pointer in a `SafeHandle`, which P/Invoke keeps alive for the length of each call, and generated code keeps class arguments alive until a borrowed result is copied. The garbage collector could previously free an instance while native code was still using it.
* :bell: Remove `custom_destroy` and `disposable_destroy`. C# and Java classes no longer have a public method that frees them: the garbage collector frees every class with a destructor. A library that needs an explicit stop defines an ordinary method for it.
* :bell: A pending asynchronous request no longer keeps the Java instance it was made on reachable, so the garbage collector can destroy an instance the application dropped while its request is still pending, and the request then fails. Keep a reference to an instance until its requests complete.
* :bell: Only an iterator's next function can return a struct by reference, so a schema can no longer pass a struct declaration to `returns()`. The generated C++ didn't compile such a return.
* :bell: Names can't be `runnable` or `throwable`, which would shadow the `java.lang` types that generated Java uses.
* :shield: Java classes register their cleanup with a `java.lang.ref.Cleaner`, one per library, instead of overriding `finalize()`, which Java deprecates for removal. The cleanup holds only the native pointer, so it never keeps an instance reachable, and the public `finalize()` method is gone. An instance that native code hands to Java, as a return value or a callback argument, is destroyed exactly once if Java can't wrap it, including when converting an earlier callback argument fails.
* :beetle: The generated C header passes the `out` parameter of a function that can fail and returns a value even when the function takes no other arguments. The prototype left it out, so it didn't match the library.
* :wrench: The generated C and C++ headers compile without warnings with gcc and clang under `-Wall -Wextra -Wpedantic`, from C99 and C++14 up: a function without parameters is declared `(void)`, each struct typedef appears once, header helpers are `static inline`, and default callback bodies use their parameters.
* :bell: A struct needs at least one field. C doesn't allow an empty struct, and C++ and Rust disagree on its size.
* :beetle: A malformed documentation reference, such as `{nope}` or an unclosed brace, fails the library's build with an error naming the symbol instead of panicking. An unsupported OS in the Java bindings and an unknown `--target` triple are errors too.
* :beetle: The bindings CLI rejects an unknown `--target` triple as a usage error, including when packaging, instead of panicking.
* :bell: `cli::run` returns `anyhow::Result<()>`. A bindings binary's `main` must return or check it: one that drops it exits successfully when generation fails. A step that fails, such as a build tool or Doxygen exiting with an error, or a backend that can't generate for a target, is reported with the step and its cause instead of panicking or being ignored.
* :beetle: A failure to write or flush the end of a generated file, such as a full disk, fails generation instead of panicking or leaving a truncated file.
* :star: The C++ bindings throw `std::runtime_error` when a call reaches a library whose version differs from the headers, as the C# and Java bindings do when they load it. Destructors and the version function don't check.
* :wrench: Generator errors name what failed: the path of a file or directory that couldn't be created, written, copied or removed, and the documentation Doxygen was generating.
* :bell: Durations saturate when they cross between Rust and Java, C# or C++, instead of wrapping or throwing. A negative duration passed to the library becomes 0. A Java `Duration` of more than `u64::MAX` milliseconds becomes `u64::MAX`, where `toMillis()` previously threw `ArithmeticException`; a `TimeSpan` or `std::chrono::steady_clock::duration` always fits. A Rust duration of more than `u64::MAX` milliseconds that the library returns becomes `u64::MAX` milliseconds in the C API, where it previously wrapped. Java receives every count of milliseconds exactly and a count of seconds above `Long.MAX_VALUE` as `Long.MAX_VALUE` seconds, C# receives a count above `TimeSpan.MaxValue` as `TimeSpan.MaxValue`, where it previously threw `OverflowException`, and C++ receives a count above `std::chrono::steady_clock::duration::max()` as that maximum. Java and C++ previously wrapped such counts to negative durations. C# converts through integer ticks, so a `TimeSpan` passed to the library truncates to whole milliseconds or seconds instead of sometimes rounding up through a `double`. A library whose setter treats 0 as "off" now sees a negative duration as 0 and turns the feature off. See [#186](https://github.com/stepfunc/oo_bindgen/issues/186).
* :bell: A Java string, including one in a struct, reaches the library as UTF-8 instead of Java's modified UTF-8, which isn't valid UTF-8 for characters such as emoji. A string with a NUL character or an unpaired surrogate, which also arrived as invalid UTF-8, now throws `IllegalArgumentException`.
* :shield: `add_null_error` on an error type adds the error for a null argument. The C function returns it, before doing anything else, if a string, a string in a struct passed by value or the output pointer is null, where it previously crashed. A schema that adds its null error with `add_error` keeps the old behavior. See [#185](https://github.com/stepfunc/oo_bindgen/issues/185).
* :shield: A C++ function throws `std::invalid_argument` if a callback interface passed by `unique_ptr`, including one in a struct, is null or was moved from. The library previously accepted it and called into a null object later. See [#185](https://github.com/stepfunc/oo_bindgen/issues/185).
* :beetle: A C# call converts its callbacks last, so they no longer leak if another argument, such as a class or a string, is null. See [#159](https://github.com/stepfunc/oo_bindgen/issues/159).
* :shield: A C# method throws `ArgumentNullException` if an argument, or a field of a struct argument, is null, before it converts any argument. The exception names it, such as `config.Password`. A null callback or delegate was previously accepted and failed each time native code called it, a null struct passed by reference reached native code as a null pointer, and a null class or struct threw `NullReferenceException`. See [#195](https://github.com/stepfunc/oo_bindgen/issues/195).
* :beetle: A C# call frees the arguments that it already converted if a later one fails to convert, such as a collection that throws while it's enumerated or contains null. See [#199](https://github.com/stepfunc/oo_bindgen/issues/199).
* :shield: A C# struct passed by reference keeps its strings, including those in nested structs, until the call returns. They were freed before the call, so native code read freed memory. See [#169](https://github.com/stepfunc/oo_bindgen/issues/169).
* :shield: C# throws `ArgumentOutOfRangeException` for an enum value that isn't defined, such as an integer cast to the enum, instead of passing it to the library, which panicked and ended the process. The check covers arguments, struct fields and collection items. A callback that returns an undefined value is reported like one that throws, and native code receives its fallback. See [#157](https://github.com/stepfunc/oo_bindgen/issues/157).
* :bell: An asynchronous Java method returns `CompletableFuture` instead of `CompletionStage`, so a caller can use `get()` or `join()` without `toCompletableFuture()`. Code compiled against the earlier bindings must be recompiled. Cancelling it doesn't stop the operation, as before.
* :shield: A Java future completes on its default executor, normally the common pool, instead of on the library's thread, where a slow or blocking continuation held up the library. See [#69](https://github.com/stepfunc/oo_bindgen/issues/69).
* :beetle: A struct whose only initializer without defaults is static compiles in C++, C# and Java. The generated code left out the constructor that the static method calls. In C++, a static initializer can also take a callback interface, which it now moves instead of copying. See [#196](https://github.com/stepfunc/oo_bindgen/issues/196).
* :beetle: A schema with two normal initializers that take the same argument types, such as two that each default a different string, is refused when it's built. Both became the same constructor, so the generated C++, C# and Java didn't compile. Durations in milliseconds and in seconds are the same type there.
* :star: The generated Rust code, for both the C and the Java bindings, compiles without warnings in a crate that uses edition 2024, and still does in edition 2021. The C layer exports its functions with `#[unsafe(no_mangle)]`, which needs Rust 1.82, and the Java layer needs the 1.85 that `jni` 0.22 requires.
* :bell: Names can't be `gen`, which is a keyword in Rust edition 2024.
* :shield: The generated Rust struct of a callback interface isn't `Clone` anymore, nor is a struct that holds one. A clone released the callback a second time when it was dropped. Share one with `Arc` instead. See [#144](https://github.com/stepfunc/oo_bindgen/issues/144).
* :bell: A function can't take a struct that holds a callback interface by reference, since nothing in the native code owns the callback then, and C# never released it. See [#203](https://github.com/stepfunc/oo_bindgen/issues/203).
* :bell: A class with a constructor needs a destructor. Without one, nothing freed its instances. See [#161](https://github.com/stepfunc/oo_bindgen/issues/161).
* :bell: A struct that a function returns can't hold a class. The generated C++ for one didn't compile. See [#138](https://github.com/stepfunc/oo_bindgen/issues/138).
* :bell: A default duration, of a callback or in a struct initializer, can't be longer than 9,223,372,036,854,775,807 nanoseconds (292 years), the longest that `std::chrono` holds. A longer one overflowed in C++. A plain duration given to `fallback_on_failure()` can still be longer. See [#151](https://github.com/stepfunc/oo_bindgen/issues/151).
* :wrench: `oo-bindgen` uses Rust edition 2024 and needs Rust 1.88 to build.

### 0.8.9 ###
* :beetle: The generated CMake package no longer sets `CMAKE_CXX_STANDARD` to 11 in the project that finds it, which lowered the C++ standard of the project's own targets. It still requires C++14 for targets that link the library.

### 0.8.8 ###
* :star: Modernize lints and CI workflows. See [#129](https://github.com/stepfunc/oo_bindgen/pull/129).
* :star: Add RID for aarch64-pc-windows-msvc in .NET backend

### 0.8.7 ###
* :star: Sets assembly version information to match the schema in C# backend

### 0.8.6 ###
* :star: Improve Java native library loading. See [#124](https://github.com/stepfunc/oo_bindgen/pull/124).

### 0.8.5 ###
Release was yanked

### 0.8.4 ###
* :star: Fix lints. See [#120](https://github.com/stepfunc/oo_bindgen/pull/120).

### 0.8.3 ###
* :book: Properly document async methods in C# and Java. See [#115](https://github.com/stepfunc/oo_bindgen/pull/115).
* :book: Add javadoc to builder methods in Java. See [#117](https://github.com/stepfunc/oo_bindgen/pull/117).

### 0.8.2 ###
* :star: Allow strings in universal structs. See [#113](https://github.com/stepfunc/oo_bindgen/pull/113).

### 0.8.0 ###
* :wrench: Remove future interface generation in favor of using a companion helper crate.

### 0.7.1 ###
* :wrench: Future interface uses lifetime on value. See [#110](https://github.com/stepfunc/oo_bindgen/pull/110).

### 0.7.0 ###
* :wrench: Wrap raw C future interface in a drop-safe Promise. See [#109](https://github.com/stepfunc/oo_bindgen/pull/109).

### 0.6.3 ###
* :wrench: Don't emit C interface initializers. See [#107](https://github.com/stepfunc/oo_bindgen/pull/107).

### 0.6.2 ###
* :wrench: Small tweaks to generate code that makes the newer versions of clippy happy.

### 0.6.1 ###
* :wrench: Java: Throw exception instead of exiting when library cannot be loaded. See [#104](https://github.com/stepfunc/oo_bindgen/pull/104).

### 0.6.0 ###
* :wrench: Integrate crates. See [#99](https://github.com/stepfunc/oo_bindgen/pull/99).
* :star: Change license to MIT OR Apache-2.0.

### 0.5.1 ###
* :star: CMake generator now indicates C++14 features required for C++ targets.

### 0.5.0 ###
* :star: Use a configuration file to control which FFI/JNI shared libraries are packaged for each binding language. See [#97](https://github.com/stepfunc/oo_bindgen/pull/97).
