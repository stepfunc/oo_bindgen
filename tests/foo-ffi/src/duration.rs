use std::time::Duration;

pub fn duration_ms_echo(value: Duration) -> Duration {
    value
}

pub fn duration_s_echo(value: Duration) -> Duration {
    value
}

pub fn duration_ms_to_count(value: Duration) -> u64 {
    u64::try_from(value.as_millis()).unwrap_or(u64::MAX)
}

pub fn duration_s_to_count(value: Duration) -> u64 {
    value.as_secs()
}

pub fn duration_ms_from_count(count: u64) -> Duration {
    Duration::from_millis(count)
}

pub fn duration_s_from_count(count: u64) -> Duration {
    Duration::from_secs(count)
}

pub fn duration_s_to_ms(value: Duration) -> Duration {
    value
}
