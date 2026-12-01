use crate::ffi::{FallbackEnum, FallbackStruct};

/// call every callback, which the tests implement to fail, and return a bitmask of the values
/// that differ from their fallback
pub(crate) fn check_fallback_values(cb: crate::ffi::FallbackValues) -> u32 {
    let s = cb.get_struct();
    // the raw value, since converting one that isn't a variant panics
    let nonzero: std::os::raw::c_int = FallbackEnum::Nonzero.into();
    let field = |check: fn(&FallbackStruct) -> bool| s.as_ref().map(check) == Some(true);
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
        cb.get_enum() == Some(FallbackEnum::Nonzero),
        cb.get_default_nan().map(f64::is_nan) == Some(true),
        cb.get_default_u64() == Some(u64::MAX),
        cb.get_default_with_fallback() == Some(false),
        field(|x| x.inner.value == 7),
        field(|x| x.delay() == std::time::Duration::from_secs(1_000_000_000_000)),
        field(|x| x.nan.is_nan()),
        field(|x| x.neg_inf == f64::NEG_INFINITY),
        field(|x| x.min == i64::MIN),
        field(|x| x.max == u64::MAX),
        s.as_ref().map(|x| x.choice) == Some(nonzero),
        field(|x| x.flag),
        field(|x| x.millis() == std::time::Duration::from_millis(1_000_000_000_000_000)),
        field(|x| x.small == -1),
    ];
    let mut mask = 0;
    for (i, ok) in checks.iter().enumerate() {
        if !ok {
            mask |= 1 << i;
        }
    }
    mask
}
