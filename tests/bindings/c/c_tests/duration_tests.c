#include <assert.h>
#include <math.h>

#include "foo.h"

static void test_duration_ms(void)
{
    uint64_t result = foo_duration_ms_echo(0);
    assert(result == 0);

    result = foo_duration_ms_echo(2000);
    assert(result == 2000);

    result = foo_duration_ms_echo(UINT64_MAX);
    assert(result == UINT64_MAX);
}

static void test_duration_s(void)
{
    uint64_t result = foo_duration_s_echo(0);
    assert(result == 0);

    result = foo_duration_s_echo(2000);
    assert(result == 2000);

    result = foo_duration_s_echo(UINT64_MAX);
    assert(result == UINT64_MAX);
}

static void test_duration_above_max_ms_saturates(void)
{
    // the largest count of seconds whose milliseconds fit in a uint64_t
    const uint64_t max_s = UINT64_MAX / 1000;
    assert(foo_duration_s_to_ms(max_s) == max_s * 1000);
    assert(foo_duration_s_to_ms(max_s + 1) == UINT64_MAX);
    assert(foo_duration_s_to_ms(UINT64_MAX) == UINT64_MAX);
}

void duration_tests(void)
{
    test_duration_ms();
    test_duration_s();
    test_duration_above_max_ms_saturates();
}
