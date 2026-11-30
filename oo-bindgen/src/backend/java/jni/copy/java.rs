
impl<'local> Duration<'local> {
    pub(crate) fn to_rust_millis(&self, env: &jni::Env) -> jni::errors::Result<u64> {
        Ok(self.to_millis(env)? as u64)
    }

    pub(crate) fn to_rust_seconds(&self, env: &jni::Env) -> jni::errors::Result<u64> {
        Ok(self.get_seconds(env)? as u64)
    }

    pub(crate) fn from_rust_millis(env: &mut jni::Env<'local>, value: u64) -> jni::errors::Result<Self> {
        Self::of_millis(env, value as jni::sys::jlong)
    }

    pub(crate) fn from_rust_seconds(env: &mut jni::Env<'local>, value: u64) -> jni::errors::Result<Self> {
        Self::of_seconds(env, value as jni::sys::jlong)
    }
}
