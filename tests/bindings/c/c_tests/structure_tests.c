#include <assert.h>
#include <math.h>
#include <string.h>

#include "foo.h"

#define ENGLISH_STRING_1 "I like to be home with my monkey and my dog"

static void check_numbers_struct(foo_numbers_t* x)
{
    assert(x->uint8_value == 1);
    assert(x->int8_value == -1);
    assert(x->uint16_value == 2);
    assert(x->int16_value == -2);
    assert(x->uint32_value == 3);
    assert(x->int32_value == -3);
    assert(x->uint64_value == 4);
    assert(x->int64_value == -4);
    assert(fabs(x->float_value - 12.34f) < 0.001f);
    assert(fabs(x->double_value + 56.78) < 0.001);
}

static void check_inner_struct(foo_inner_structure_t* x)
{
    assert(x->interface_field.ctx == NULL);
    assert(x->interface_field.on_destroy == NULL);
    check_numbers_struct(&x->numbers_field);
}

static void check_struct(foo_structure_t* x)
{
    assert(x->boolean_true == true);
    assert(x->boolean_false == false);
    assert(x->duration_millis == 4200);
    assert(x->duration_seconds == 76);
    assert(x->enum_var1 == FOO_STRUCTURE_ENUM_VAR1);
    assert(x->enum_var2 == FOO_STRUCTURE_ENUM_VAR2);
    assert(strcmp("Hello", x->string_hello) == 0);
    check_inner_struct(&x->inner_structure);
}

static void test_struct_init(void)
{
    foo_empty_interface_t empty = { 0 };
    foo_structure_t test = foo_structure_init(foo_inner_structure_init(empty));
    check_struct(&test);
}

static void test_static_full_initializer(void)
{
    int ctx = 0;
    foo_initializer_listener_t listener = { .ctx = &ctx };
    foo_static_only_t x = foo_static_only_create(1, 2, listener);
    assert(x.first == 1);
    assert(x.second == 2);
    assert(x.listener.ctx == &ctx);
}

static void test_static_and_normal_full_initializers(void)
{
    int ctx = 0;
    foo_initializer_listener_t listener = { .ctx = &ctx };

    foo_static_and_normal_t x = foo_static_and_normal_create(1, 2, listener);
    assert(x.first == 1);
    assert(x.second == 2);
    assert(x.listener.ctx == &ctx);

    foo_static_and_normal_t y = foo_static_and_normal_init(3, 4, listener);
    assert(y.first == 3);
    assert(y.second == 4);
    assert(y.listener.ctx == &ctx);
}

static void test_two_normal_initializers(void)
{
    foo_two_normal_t x = foo_two_normal_init("cert.pem", "key.pem", "secret");
    assert(strcmp("cert.pem", x.certificate) == 0);
    assert(strcmp("key.pem", x.private_key) == 0);
    assert(strcmp("secret", x.password) == 0);

    foo_two_normal_t y = foo_two_normal_without_password("cert.pem", "key.pem");
    assert(strcmp("cert.pem", y.certificate) == 0);
    assert(strcmp("key.pem", y.private_key) == 0);
    assert(strcmp("", y.password) == 0);
}

void structure_tests(void)
{
    test_struct_init();
    test_static_full_initializer();
    test_static_and_normal_full_initializers();
    test_two_normal_initializers();
}
