
// These conversions saturate: a negative duration becomes 0, and a count too large for
// std::chrono::steady_clock::duration becomes its maximum. `(Duration::max)()` is parenthesized so
// that the `max` macro of <windows.h> can't expand it

// from_u64 converts the clock's maximum to a count of a coarser unit, which needs an integral rep
static_assert(!std::chrono::treat_as_floating_point<std::chrono::steady_clock::rep>::value, "the steady clock must have an integral rep");

template <class Unit>
std::chrono::steady_clock::duration from_u64(uint64_t value) {
    using Duration = std::chrono::steady_clock::duration;
    // the largest count of Unit that Duration holds, which isn't negative
    constexpr auto max = std::chrono::duration_cast<Unit>((Duration::max)()).count();
    if (value > static_cast<uint64_t>(max)) {
        return (Duration::max)();
    }
    return std::chrono::duration_cast<Duration>(Unit(static_cast<typename Unit::rep>(value)));
}

template <class Unit>
uint64_t to_u64(std::chrono::steady_clock::duration value) {
    const auto count = std::chrono::duration_cast<Unit>(value).count();
    return count < 0 ? 0 : static_cast<uint64_t>(count);
}

