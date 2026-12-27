#include <cassert>
#include <stdexcept>

#include "foo.hpp"

// A throwing callback must not unwind into native code: native code receives the callback's fallback

class FailingCallbacks final : public foo::CallbackInterface {
    size_t& names_calls;

public:
    FailingCallbacks(size_t& names_calls) : names_calls(names_calls) {}

    uint32_t on_value(uint32_t /*value*/) override
    {
        throw std::runtime_error("on_value failed on purpose");
    }

    std::chrono::steady_clock::duration on_duration(std::chrono::steady_clock::duration value) override
    {
        return value;
    }

    void on_names(const foo::Names& /*names*/) override
    {
        ++names_calls;
        // not a std::exception
        throw 42;
    }

    void on_several_names(foo::NamesIter& /*iter*/) override {}
};

static void throwing_callback_returns_its_fallback()
{
    size_t names_calls = 0;
    foo::CallbackSource source;
    source.set_interface(std::make_unique<FailingCallbacks>(names_calls));

    // the schema declares u32::MAX as the fallback of on_value
    assert(source.set_value(76) == 0xFFFFFFFF);
}

static void throwing_void_callback_returns_to_native_code()
{
    size_t names_calls = 0;
    foo::CallbackSource source;
    source.set_interface(std::make_unique<FailingCallbacks>(names_calls));

    source.invoke_on_names(foo::Names("John", "Smith"));
    source.invoke_on_names(foo::Names("Jane", "Doe"));

    assert(names_calls == 2);
}

class FailingDefaults final : public foo::DefaultedInterface {
public:
    foo::WrappedNumber get_wrapped_number() override
    {
        throw std::runtime_error("get_wrapped_number failed on purpose");
    }

    foo::SwitchPosition get_switch_position() override
    {
        // not a variant, so converting it to the C enum throws
        return static_cast<foo::SwitchPosition>(7);
    }
};

static void throwing_callback_with_default_returns_the_default()
{
    FailingDefaults instance;
    // the default implementation returns 42, while a zeroed struct would hold 0
    assert(foo::DefaultInterfaceTest::get_wrapped_number(instance).num == 42);
}

static void callback_returning_an_invalid_value_returns_its_fallback()
{
    FailingDefaults instance;
    assert(foo::DefaultInterfaceTest::get_switch_pos(instance) == foo::SwitchPosition::on);
}

class FailingFallbackValues final : public foo::FallbackValues {
    [[noreturn]] static void fail() { throw std::runtime_error("failed on purpose"); }

public:
    uint64_t get_u64() override { fail(); }
    int64_t get_s64() override { fail(); }
    int32_t get_s32() override { fail(); }
    bool get_bool() override { fail(); }
    std::chrono::steady_clock::duration get_ms() override { fail(); }
    std::chrono::steady_clock::duration get_s() override { fail(); }
    float get_nan() override { fail(); }
    double get_neg_inf() override { fail(); }
    float get_frac() override { fail(); }
    foo::FallbackEnum get_enum() override { fail(); }
    double get_default_nan() override { fail(); }
    uint64_t get_default_u64() override { fail(); }
    bool get_default_with_fallback() override { fail(); }
    foo::FallbackStruct get_struct() override { fail(); }
};

static void fallbacks_reach_native_code_unchanged()
{
    // e.g. durations that std::chrono can't represent, NaN and the integer extremes, alone
    // and in a struct
    FailingFallbackValues instance;
    const auto wrong = foo::FallbackChecker::check(instance);
    assert(wrong == 0);
}

void callback_failure_tests()
{
    throwing_callback_returns_its_fallback();
    throwing_void_callback_returns_to_native_code();
    throwing_callback_with_default_returns_the_default();
    callback_returning_an_invalid_value_returns_its_fallback();
    fallbacks_reach_native_code_unchanged();
}
