#include <assert.h>
#include <math.h>
#include <stddef.h>

#include "foo.h"

#define CORRECT_PASSWORD "12345"
#define WRONG_PASSWORD "wrong!"
#define MAGIC_NUMBER 42

static void test_integer_out_parameter(void)
{
    uint32_t number = 0;
    assert(foo_get_special_value(WRONG_PASSWORD, &number) == FOO_MY_ERROR_BAD_PASSWORD);
    assert(number == 0);
    assert(foo_get_special_value(CORRECT_PASSWORD, &number) == FOO_MY_ERROR_OK);
    assert(number == MAGIC_NUMBER);
}

static void test_out_parameter_without_arguments(void)
{
    uint32_t number = 0;
    assert(foo_get_magic_number(&number) == FOO_MY_ERROR_OK);
    assert(number == MAGIC_NUMBER);
}

static void test_allocation_via_out_parameter(void)
{
    foo_class_with_password_t* instance = NULL;
    assert(foo_class_with_password_create(WRONG_PASSWORD, &instance) == FOO_MY_ERROR_BAD_PASSWORD);
    assert(!instance);
    assert(foo_class_with_password_create(CORRECT_PASSWORD, &instance) == FOO_MY_ERROR_OK);
    assert(instance);

    uint32_t number = 0;
    assert(foo_class_with_password_get_special_value(instance, &number) == FOO_MY_ERROR_OK);
    assert(number == MAGIC_NUMBER);

    foo_class_with_password_destroy(instance);
}

static void test_null_arguments(void)
{
    uint32_t number = 0;
    assert(foo_get_special_value(NULL, &number) == FOO_MY_ERROR_NULL_ARGUMENT);
    assert(number == 0);
    // refused before the password is checked
    assert(foo_get_special_value(WRONG_PASSWORD, NULL) == FOO_MY_ERROR_NULL_ARGUMENT);
    assert(foo_validate_password(NULL) == FOO_MY_ERROR_NULL_ARGUMENT);
    assert(foo_get_magic_number(NULL) == FOO_MY_ERROR_NULL_ARGUMENT);
}

static void on_destroy(void* context)
{
    ++*(int*)context;
}

static foo_my_error_t check_credentials(const char* password, const char* first_name, const char* last_name)
{
    int destroyed = 0;
    foo_callback_interface_t callback = {
        .on_destroy = &on_destroy,
        .ctx = &destroyed,
    };
    const foo_names_t owner = {
        .first_name = first_name,
        .last_name = last_name,
    };
    const foo_my_error_t result = foo_check_credentials(callback, foo_credentials_init(callback, password, owner));
    // both callbacks are released whether or not the call was refused
    assert(destroyed == 2);
    return result;
}

static void test_null_strings_in_structs(void)
{
    assert(check_credentials(CORRECT_PASSWORD, "john", "smith") == FOO_MY_ERROR_OK);
    assert(check_credentials(NULL, "john", "smith") == FOO_MY_ERROR_NULL_ARGUMENT);
    assert(check_credentials(CORRECT_PASSWORD, NULL, "smith") == FOO_MY_ERROR_NULL_ARGUMENT);
    assert(check_credentials(CORRECT_PASSWORD, "john", NULL) == FOO_MY_ERROR_NULL_ARGUMENT);
}

void error_tests(void)
{
    test_integer_out_parameter();
    test_out_parameter_without_arguments();
    test_allocation_via_out_parameter();
    test_null_arguments();
    test_null_strings_in_structs();
}
