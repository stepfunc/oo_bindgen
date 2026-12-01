/// call every callback, which the tests implement to fail, and return a bitmask of the callbacks
/// that returned something other than their fallback
pub(crate) fn check_fallback_values(cb: crate::ffi::FallbackValues) -> u32 {
    let checks = [
        cb.get_u64() == Some(u64::MAX),
        cb.get_s64() == Some(i64::MIN),
        cb.get_s32() == Some(i32::MIN),
        cb.get_bool() == Some(true),
        cb.get_ms() == Some(std::time::Duration::from_millis(u64::MAX)),
        cb.get_s() == Some(std::time::Duration::from_secs(10_000_000_000)),
        cb.get_nan().map(f32::is_nan) == Some(true),
        cb.get_neg_inf() == Some(f64::NEG_INFINITY),
        cb.get_frac() == Some(1.5),
        cb.get_enum() == Some(crate::ffi::FallbackEnum::Nonzero),
        cb.get_default_nan().map(f64::is_nan) == Some(true),
        cb.get_default_u64() == Some(u64::MAX),
    ];
    let mut mask = 0;
    for (i, ok) in checks.iter().enumerate() {
        if !ok {
            mask |= 1 << i;
        }
    }
    mask
}
