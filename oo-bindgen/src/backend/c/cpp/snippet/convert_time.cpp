
// These conversions saturate: a negative duration becomes 0, and a count too large for
// std::chrono::steady_clock::duration becomes its maximum

template <class Target>
std::chrono::steady_clock::duration from_u64(uint64_t value) {
    using Duration = std::chrono::steady_clock::duration;
    // the largest count of Target that Duration holds, which isn't negative
    constexpr auto max = std::chrono::duration_cast<Target>(Duration::max()).count();
    if (value > static_cast<uint64_t>(max)) {
        return Duration::max();
    }
    return std::chrono::duration_cast<Duration>(Target(static_cast<typename Target::rep>(value)));
}

template <class Target>
uint64_t to_u64(std::chrono::steady_clock::duration value) {
    const auto count = std::chrono::duration_cast<Target>(value).count();
    return count < 0 ? 0 : static_cast<uint64_t>(count);
}

std::chrono::steady_clock::duration from_sec_u64(uint64_t value) {
    return from_u64<std::chrono::seconds>(value);
}

std::chrono::steady_clock::duration from_milli_sec_u64(uint64_t value) {
    return from_u64<std::chrono::milliseconds>(value);
}

uint64_t to_sec_u64(std::chrono::steady_clock::duration value) {
    return to_u64<std::chrono::seconds>(value);
}

uint64_t to_milli_sec_u64(std::chrono::steady_clock::duration value) {
    return to_u64<std::chrono::milliseconds>(value);
}

