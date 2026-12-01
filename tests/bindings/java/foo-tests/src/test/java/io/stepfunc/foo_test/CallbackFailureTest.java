package io.stepfunc.foo_test;

import io.stepfunc.foo.CallbackInterface;
import io.stepfunc.foo.CallbackSource;
import io.stepfunc.foo.DefaultInterfaceTest;
import io.stepfunc.foo.DefaultedInterface;
import io.stepfunc.foo.Names;
import io.stepfunc.foo.WrappedNumber;
import org.joou.UInteger;
import org.junit.jupiter.api.Test;

import java.time.Duration;

import static org.assertj.core.api.Assertions.assertThat;
import static org.joou.Unsigned.uint;

// A failing callback must not abort the JVM: native code receives the callback's fallback
class CallbackFailureTest {

    static class FailingCallbacks implements CallbackInterface {
        UInteger value = null;
        boolean throwing = true;
        int namesCalls = 0;

        @Override
        public UInteger onValue(UInteger value) {
            if (throwing) {
                throw new RuntimeException("onValue failed on purpose");
            }
            return this.value;
        }

        @Override
        public Duration onDuration(Duration value) {
            return value;
        }

        @Override
        public void onNames(Names names) {
            namesCalls++;
            throw new RuntimeException("onNames failed on purpose");
        }

        @Override
        public void onSeveralNames(java.util.List<Names> names) {}
    }

    @Test
    void throwingCallbackReturnsItsFallback() {
        CallbackSource source = new CallbackSource();
        source.setInterface(new FailingCallbacks());

        // the schema declares u32::MAX as the fallback of onValue
        assertThat(source.setValue(uint(76))).isEqualTo(uint(0xFFFFFFFFL));
    }

    @Test
    void callbackReturningAnInvalidValueReturnsItsFallback() {
        FailingCallbacks callbacks = new FailingCallbacks();
        callbacks.throwing = false;
        CallbackSource source = new CallbackSource();
        source.setInterface(callbacks);

        // null can't be converted to a u32
        assertThat(source.setValue(uint(76))).isEqualTo(uint(0xFFFFFFFFL));
    }

    @Test
    void throwingVoidCallbackReturnsToNativeCode() {
        FailingCallbacks callbacks = new FailingCallbacks();
        CallbackSource source = new CallbackSource();
        source.setInterface(callbacks);

        source.invokeOnNames(new Names("John", "Smith"));
        source.invokeOnNames(new Names("Jane", "Doe"));

        assertThat(callbacks.namesCalls).isEqualTo(2);
    }

    static class FailingDefaults implements DefaultedInterface {
        @Override
        public WrappedNumber getWrappedNumber() {
            throw new RuntimeException("getWrappedNumber failed on purpose");
        }
    }

    @Test
    void throwingCallbackWithDefaultReturnsTheDefault() {
        // the default implementation returns 42, while a zeroed struct would hold 0
        assertThat(DefaultInterfaceTest.getWrappedNumber(new FailingDefaults()).num).isEqualTo(42);
    }
}
