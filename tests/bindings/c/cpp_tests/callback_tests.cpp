#include <cassert>

#include "foo.hpp"

struct Data {
    uint32_t value = 0;
    std::chrono::steady_clock::duration duration = std::chrono::steady_clock::duration::zero();
    size_t destructor_count = 0;    
    std::vector<foo::Names> names;
};


class CallbackInterface final : public foo::CallbackInterface {
    std::shared_ptr<Data> data;

public:
    CallbackInterface(std::shared_ptr<Data> data) : data(data) {}

    ~CallbackInterface()
    {
        ++(data->destructor_count);
    }

    uint32_t on_value(uint32_t value) override {
        data->value = value;
        return value;
    }
    std::chrono::steady_clock::duration on_duration(std::chrono::steady_clock::duration value) override
    {
        data->duration = value;
        return value;
    }

    void on_names(const foo::Names& names) override {
        data->names.push_back(names);
    }

    void on_several_names(foo::NamesIter& iter) override {
        while (iter.next()) {
            auto names = iter.get();
            data->names.push_back(names);
        }
    }
};


static void simple_callback_test()
{
    auto data = std::make_shared<Data>();

    {
        foo::CallbackSource cb_source;    
        cb_source.set_interface(std::make_unique<CallbackInterface>(data));

        {
            assert(data->value == 0);
            auto result = cb_source.set_value(24);
            assert(result == 24);
            assert(data->value == 24);
        }
        
        {
            assert(data->duration == std::chrono::steady_clock::duration::zero());
            const auto value = std::chrono::milliseconds(76);
            const auto result = cb_source.set_duration(value);
            assert(result == value);
            assert(data->duration == value);
        }    

        {
            data->names.clear();
            foo::Names names("john", "smith");
            cb_source.invoke_on_names(names);
            assert(data->names.size() == 1);
            assert(data->names[0].first_name == "john");
            assert(data->names[0].last_name == "smith");
        }       

        {
            data->names.clear();            
            cb_source.invoke_on_several_names();
            assert(data->names.size() == 2);
            assert(data->names[0].first_name == "jane");
            assert(data->names[0].last_name == "doe");
            assert(data->names[1].first_name == "jake");
            assert(data->names[1].last_name == "sully");
        }

        assert(data->destructor_count == 0);
    }

    assert(data->destructor_count == 1);
}

static void check_credentials(std::unique_ptr<foo::CallbackInterface> callback, std::unique_ptr<foo::CallbackInterface> audit)
{
    foo::Credentials credentials(std::move(audit), "12345", foo::Names("john", "smith"));
    foo::ClassWithPassword::check_credentials(std::move(callback), std::move(credentials));
}

// catches a null interface that reaches native code, which would call into it, and one refused only after
// the other was released to native code, which would leak
static void null_callback_test()
{
    auto data = std::make_shared<Data>();
    check_credentials(std::make_unique<CallbackInterface>(data), std::make_unique<CallbackInterface>(data));
    assert(data->destructor_count == 2);

    data->destructor_count = 0;
    try {
        check_credentials(nullptr, std::make_unique<CallbackInterface>(data));
        assert(false);
    }
    catch (const std::invalid_argument&) {
    }
    assert(data->destructor_count == 1);

    data->destructor_count = 0;
    try {
        check_credentials(std::make_unique<CallbackInterface>(data), nullptr);
        assert(false);
    }
    catch (const std::invalid_argument&) {
    }
    assert(data->destructor_count == 1);
}

void callback_tests()
{
    simple_callback_test();
    null_callback_test();
}
