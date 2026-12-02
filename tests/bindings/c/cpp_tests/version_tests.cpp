#include <cassert>
#include <cstring>
#include <stdexcept>

#include "foo.hpp"

using namespace foo;

void version_tests()
{
    assert(foo_version_major == 1);
    assert(foo_version_minor == 2);
    assert(foo_version_patch == 3);
    assert(strcmp(foo_version_string, "1.2.3") == 0);
}

// run with a library that reports another version than the headers
void version_mismatch_tests()
{
    // every call checks, not only the first
    for (int i = 0; i < 2; ++i) {
        try {
            ClassWithPassword::get_magic_number();
            assert(false);
        }
        catch (const std::runtime_error&) {
        }
    }
}
