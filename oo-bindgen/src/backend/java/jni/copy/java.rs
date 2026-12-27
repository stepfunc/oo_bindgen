// boxed primitives, used where Java needs an object, e.g. in a `List`

jni::bind_java_type! {
    pub(crate) Boolean => "java.lang.Boolean",
    methods {
        static fn boxed { sig = (jboolean) -> Boolean, name = "valueOf" },
        fn unbox { sig = () -> jboolean, name = "booleanValue" },
    },
}

jni::bind_java_type! {
    pub(crate) Byte => "java.lang.Byte",
    methods {
        static fn boxed { sig = (jbyte) -> Byte, name = "valueOf" },
        fn unbox { sig = () -> jbyte, name = "byteValue" },
    },
}

jni::bind_java_type! {
    pub(crate) Short => "java.lang.Short",
    methods {
        static fn boxed { sig = (jshort) -> Short, name = "valueOf" },
        fn unbox { sig = () -> jshort, name = "shortValue" },
    },
}

jni::bind_java_type! {
    pub(crate) Integer => "java.lang.Integer",
    methods {
        static fn boxed { sig = (jint) -> Integer, name = "valueOf" },
        fn unbox { sig = () -> jint, name = "intValue" },
    },
}

jni::bind_java_type! {
    pub(crate) Long => "java.lang.Long",
    methods {
        static fn boxed { sig = (jlong) -> Long, name = "valueOf" },
        fn unbox { sig = () -> jlong, name = "longValue" },
    },
}

jni::bind_java_type! {
    pub(crate) Float => "java.lang.Float",
    methods {
        static fn boxed { sig = (jfloat) -> Float, name = "valueOf" },
        fn unbox { sig = () -> jfloat, name = "floatValue" },
    },
}

jni::bind_java_type! {
    pub(crate) Double => "java.lang.Double",
    methods {
        static fn boxed { sig = (jdouble) -> Double, name = "valueOf" },
        fn unbox { sig = () -> jdouble, name = "doubleValue" },
    },
}

// unsigned integers, which joou boxes around a wider Java integer

jni::bind_java_type! {
    pub(crate) UByte => "org.joou.UByte",
    methods {
        static fn value_of { sig = (jlong) -> UByte, name = "valueOf" },
        fn long_value { sig = () -> jlong, name = "longValue" },
    },
}

impl<'local> UByte<'local> {
    pub(crate) fn boxed(env: &mut jni::Env<'local>, x: u8) -> jni::errors::Result<Self> {
        Self::value_of(env, jni::sys::jlong::from(x))
    }

    pub(crate) fn unbox(&self, env: &jni::Env) -> jni::errors::Result<u8> {
        Ok(self.long_value(env)? as u8)
    }
}

jni::bind_java_type! {
    pub(crate) UShort => "org.joou.UShort",
    methods {
        static fn value_of { sig = (jint) -> UShort, name = "valueOf" },
        fn long_value { sig = () -> jlong, name = "longValue" },
    },
}

impl<'local> UShort<'local> {
    pub(crate) fn boxed(env: &mut jni::Env<'local>, x: u16) -> jni::errors::Result<Self> {
        Self::value_of(env, jni::sys::jint::from(x))
    }

    pub(crate) fn unbox(&self, env: &jni::Env) -> jni::errors::Result<u16> {
        Ok(self.long_value(env)? as u16)
    }
}

jni::bind_java_type! {
    pub(crate) UInteger => "org.joou.UInteger",
    methods {
        static fn value_of { sig = (jlong) -> UInteger, name = "valueOf" },
        fn long_value { sig = () -> jlong, name = "longValue" },
    },
}

impl<'local> UInteger<'local> {
    pub(crate) fn boxed(env: &mut jni::Env<'local>, x: u32) -> jni::errors::Result<Self> {
        Self::value_of(env, jni::sys::jlong::from(x))
    }

    pub(crate) fn unbox(&self, env: &jni::Env) -> jni::errors::Result<u32> {
        Ok(self.long_value(env)? as u32)
    }
}

jni::bind_java_type! {
    pub(crate) ULong => "org.joou.ULong",
    methods {
        static fn value_of { sig = (jlong) -> ULong, name = "valueOf" },
        fn long_value { sig = () -> jlong, name = "longValue" },
    },
}

impl<'local> ULong<'local> {
    // the Java `long` holds the bits of the `u64`
    pub(crate) fn boxed(env: &mut jni::Env<'local>, x: u64) -> jni::errors::Result<Self> {
        Self::value_of(env, x as jni::sys::jlong)
    }

    pub(crate) fn unbox(&self, env: &jni::Env) -> jni::errors::Result<u64> {
        Ok(self.long_value(env)? as u64)
    }
}

jni::bind_java_type! {
    pub(crate) Duration => "java.time.Duration",
    methods {
        static fn of_seconds { sig = (jlong) -> Duration, name = "ofSeconds" },
        static fn of_seconds_and_nanos { sig = (jlong, jlong) -> Duration, name = "ofSeconds" },
        fn get_seconds { sig = () -> jlong, name = "getSeconds" },
        fn get_nano { sig = () -> jint, name = "getNano" },
    },
}

// The conversions saturate: a negative `Duration` becomes 0, a `Duration` too large for a `u64`
// count becomes `u64::MAX`, and a count of seconds above `Long.MAX_VALUE` becomes `Long.MAX_VALUE`
// seconds. Every `u64` of milliseconds fits exactly. `toMillis()` isn't used because it throws past
// `Long.MAX_VALUE` milliseconds.
impl<'local> Duration<'local> {
    pub(crate) fn to_rust_millis(&self, env: &jni::Env) -> jni::errors::Result<u64> {
        // a negative `Duration` has negative seconds, since `getNano()` is from 0 to 999,999,999
        let seconds = self.get_seconds(env)?;
        if seconds < 0 {
            return Ok(0);
        }
        let millis = Self::to_u64(self.get_nano(env)?.into()) / 1_000_000;
        Ok(Self::to_u64(seconds).saturating_mul(1_000).saturating_add(millis))
    }

    pub(crate) fn to_rust_seconds(&self, env: &jni::Env) -> jni::errors::Result<u64> {
        Ok(Self::to_u64(self.get_seconds(env)?))
    }

    pub(crate) fn from_rust_millis(env: &mut jni::Env<'local>, value: u64) -> jni::errors::Result<Self> {
        // `ofMillis` takes a signed count, so build it from seconds, which fit, and nanoseconds
        let nanos = (value % 1_000) * 1_000_000;
        Self::of_seconds_and_nanos(env, Self::to_jlong(value / 1_000), Self::to_jlong(nanos))
    }

    pub(crate) fn from_rust_seconds(env: &mut jni::Env<'local>, value: u64) -> jni::errors::Result<Self> {
        Self::of_seconds(env, Self::to_jlong(value))
    }

    // qualified, since `TryFrom` isn't in the 2018 prelude
    fn to_u64(value: jni::sys::jlong) -> u64 {
        std::convert::TryFrom::try_from(value).unwrap_or(0)
    }

    fn to_jlong(value: u64) -> jni::sys::jlong {
        std::convert::TryFrom::try_from(value).unwrap_or(jni::sys::jlong::MAX)
    }
}

// bound here instead of using jni's `JIterator`, whose `next` swallows exceptions
jni::bind_java_type! {
    pub(crate) Iterator => "java.util.Iterator",
    methods {
        fn has_next { sig = () -> jboolean, name = "hasNext" },
        fn next { sig = () -> JObject, name = "next" },
    },
}

jni::bind_java_type! {
    pub(crate) List => "java.util.List",
    type_map = {
        Iterator => "java.util.Iterator",
    },
    methods {
        fn size { sig = () -> jint, name = "size" },
        fn iterator { sig = () -> Iterator, name = "iterator" },
    },
}

jni::bind_java_type! {
    pub(crate) ArrayList => "java.util.ArrayList",
    type_map = {
        List => "java.util.List",
    },
    is_instance_of = { List },
    constructors {
        fn new(),
    },
    methods {
        fn add { sig = (JObject) -> jboolean, name = "add" },
    },
}

/// look up the bindings of this module
pub(crate) fn prime(env: &mut jni::Env, context: &jni::refs::LoaderContext) -> jni::errors::Result<()> {
    BooleanAPI::get(env, context)?;
    ByteAPI::get(env, context)?;
    ShortAPI::get(env, context)?;
    IntegerAPI::get(env, context)?;
    LongAPI::get(env, context)?;
    FloatAPI::get(env, context)?;
    DoubleAPI::get(env, context)?;
    UByteAPI::get(env, context)?;
    UShortAPI::get(env, context)?;
    UIntegerAPI::get(env, context)?;
    ULongAPI::get(env, context)?;
    DurationAPI::get(env, context)?;
    IteratorAPI::get(env, context)?;
    ListAPI::get(env, context)?;
    ArrayListAPI::get(env, context)?;
    Ok(())
}
