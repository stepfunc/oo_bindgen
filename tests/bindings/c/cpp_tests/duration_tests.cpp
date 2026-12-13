#include <cassert>

#include "foo.hpp"

static void test_echo_milli_seconds(uint64_t value)
{
    const auto input = std::chrono::milliseconds(value);
    const auto output = foo::DurationEchoFunctions::milliseconds_echo(input);
    assert(input == output);
}

static void test_echo_seconds(uint64_t value)
{
    const auto input = std::chrono::seconds(value);
    const auto output = foo::DurationEchoFunctions::seconds_echo(input);
    assert(input == output);
}

static void test_duration_milli_seconds()
{
    test_echo_milli_seconds(0);
    test_echo_milli_seconds(2000);
}

static void test_duration_seconds()
{
    test_echo_seconds(0);
    test_echo_seconds(2000);
}

static void test_negative_duration_is_zero()
{
    assert(foo::DurationEchoFunctions::milliseconds_to_count(std::chrono::milliseconds(-1)) == 0);
    assert(foo::DurationEchoFunctions::seconds_to_count(std::chrono::seconds(-1)) == 0);
}

static void test_count_above_duration_max_saturates()
{
    using Duration = std::chrono::steady_clock::duration;
    const uint64_t max_ms = std::chrono::duration_cast<std::chrono::milliseconds>(Duration::max()).count();
    assert(foo::DurationEchoFunctions::milliseconds_from_count(max_ms) == std::chrono::milliseconds(max_ms));
    assert(foo::DurationEchoFunctions::milliseconds_from_count(max_ms + 1) == Duration::max());
    assert(foo::DurationEchoFunctions::milliseconds_from_count(UINT64_MAX) == Duration::max());
    assert(foo::DurationEchoFunctions::seconds_from_count(UINT64_MAX) == Duration::max());
}

static void test_duration_max_to_count()
{
    using Duration = std::chrono::steady_clock::duration;
    const uint64_t max_ms = std::chrono::duration_cast<std::chrono::milliseconds>(Duration::max()).count();
    const uint64_t max_s = std::chrono::duration_cast<std::chrono::seconds>(Duration::max()).count();
    assert(foo::DurationEchoFunctions::milliseconds_to_count(Duration::max()) == max_ms);
    assert(foo::DurationEchoFunctions::seconds_to_count(Duration::max()) == max_s);
}

void duration_tests()
{
    test_duration_milli_seconds();
    test_duration_seconds();
    test_negative_duration_is_zero();
    test_count_above_duration_max_saturates();
    test_duration_max_to_count();
}
