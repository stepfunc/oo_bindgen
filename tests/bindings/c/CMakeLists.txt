cmake_minimum_required(VERSION 3.8)

project(foo_c LANGUAGES C CXX)

# Find foo_ffi
set(CMAKE_PREFIX_PATH ${CMAKE_CURRENT_LIST_DIR}/generated/cmake)
set(CMAKE_CXX_STANDARD 17)
find_package(foo REQUIRED)
if(NOT CMAKE_CXX_STANDARD EQUAL 17)
    message(FATAL_ERROR "find_package(foo) changed CMAKE_CXX_STANDARD to ${CMAKE_CXX_STANDARD}")
endif()

set(c_test_files
        c_tests/main.c
        c_tests/callback_tests.c
        c_tests/constant_tests.c
        c_tests/enum_tests.c
        c_tests/error_tests.c
        c_tests/duration_tests.c
        c_tests/iterator_tests.c
        c_tests/primitive_iterator_tests.c
        c_tests/string_tests.c
        c_tests/structure_tests.c
        c_tests/universal_tests.c
        c_tests/version_tests.c
)

set(cpp_test_files
        cpp_tests/main.cpp
        cpp_tests/callback_tests.cpp
        cpp_tests/callback_failure_tests.cpp
        cpp_tests/collection_tests.cpp
        cpp_tests/constant_tests.cpp
        cpp_tests/default_interface_tests.cpp
        cpp_tests/enum_tests.cpp
        cpp_tests/error_tests.cpp
        cpp_tests/duration_tests.cpp
        cpp_tests/iterator_tests.cpp
        cpp_tests/primitive_iterator_tests.cpp
        cpp_tests/string_tests.cpp
        cpp_tests/structure_tests.cpp
        cpp_tests/thread_tests.cpp
        cpp_tests/universal_tests.cpp
        cpp_tests/version_tests.cpp
)

add_executable(foo_c_tests ${c_test_files})
target_link_libraries(foo_c_tests PRIVATE foo)

# Copy the DLL after build
add_custom_command(TARGET foo_c_tests POST_BUILD
    COMMAND ${CMAKE_COMMAND} -E copy_if_different $<TARGET_FILE:foo> $<TARGET_FILE_DIR:foo_c_tests>
)

add_executable(foo_cpp_tests ${cpp_test_files})
target_link_libraries(foo_cpp_tests PRIVATE foo_cpp)

# the generated headers and C++ wrapper must compile without warnings at the oldest standards they
# support; the C++17 above only checks that find_package leaves the caller's standard alone
set(gnu_like_compilers GNU Clang AppleClang)
set(warnings -Wall -Wextra -Wpedantic -Werror)
if(CMAKE_C_COMPILER_ID IN_LIST gnu_like_compilers)
    target_compile_options(foo_c_tests PRIVATE ${warnings} -Wstrict-prototypes)
    # C23 reads an empty parameter list as void, which would hide a missing one
    set_target_properties(foo_c_tests PROPERTIES C_STANDARD 99 C_STANDARD_REQUIRED ON C_EXTENSIONS OFF)
endif()
if(CMAKE_CXX_COMPILER_ID IN_LIST gnu_like_compilers)
    target_compile_options(foo_cpp_tests PRIVATE ${warnings})
    target_compile_options(foo_cpp PRIVATE ${warnings})
    set_target_properties(foo_cpp_tests foo_cpp PROPERTIES
        CXX_STANDARD 14 CXX_STANDARD_REQUIRED ON CXX_EXTENSIONS OFF)
endif()
# an imported target's headers are system headers, whose warnings compilers hide
set_target_properties(foo_c_tests foo_cpp_tests foo_cpp PROPERTIES NO_SYSTEM_FROM_IMPORTED ON)

enable_testing()
add_test(NAME foo_c_tests COMMAND foo_c_tests)
add_test(NAME foo_cpp_tests COMMAND foo_cpp_tests)
add_test(NAME foo_cpp_version_mismatch COMMAND foo_cpp_tests version-mismatch)
set_tests_properties(foo_cpp_version_mismatch PROPERTIES ENVIRONMENT "FOO_FFI_REPORTED_VERSION=0.0.0")
