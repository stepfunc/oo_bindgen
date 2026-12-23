package io.stepfunc.foo_test;

import io.stepfunc.foo.CallbackInterface;
import io.stepfunc.foo.CallbackSource;
import io.stepfunc.foo.Names;
import org.assertj.core.data.Percentage;
import org.joou.UInteger;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Disabled;

import java.time.Duration;
import java.util.ArrayList;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;
import static org.joou.Unsigned.uint;

public class CallbackTest {
    static class CallbackImpl implements CallbackInterface {
        public UInteger lastValue = uint(0);
        public Duration lastDuration = null;

        public Names name = null;

        public java.util.List<Names> names = new ArrayList<>();


        @Override
        public UInteger onValue(UInteger value) {
            this.lastValue = value;
            return value;
        }

        @Override
        public Duration onDuration(Duration value) {
            this.lastDuration = value;
            return value;
        }

        @Override
        public void onNames(Names names) {
            this.name = names;
        }

        @Override
        public void onSeveralNames(java.util.List<Names> names) {
            this.names.addAll(names);
        }
    }

    @Test
    public void InterfaceAndOneTimeCallbackTest() {
        CallbackSource cbSource = new CallbackSource();
        CallbackImpl cb = new CallbackImpl();
        cbSource.setInterface(cb);

        assertThat(cb.lastValue).isEqualTo(uint(0));
        assertThat(cbSource.setValue(uint(76))).isEqualTo(uint(76));
        assertThat(cb.lastValue).isEqualTo(uint(76));

        assertThat(cb.lastDuration).isNull();
        assertThat(cbSource.setDuration(Duration.ofSeconds(76))).isEqualTo(Duration.ofSeconds(76));
        assertThat(cb.lastDuration).isEqualTo(Duration.ofSeconds(76));

        assertThat(cb.name).isNull();
        cbSource.invokeOnNames(new Names("John", "Smith"));
        assertThat(cb.name.firstName).isEqualTo("John");
        assertThat(cb.name.lastName).isEqualTo("Smith");

        assertThat(cb.names.isEmpty()).isTrue();
        cbSource.invokeOnSeveralNames();
        assertThat(cb.names.size()).isEqualTo(2);
        assertThat(cb.names.get(0).firstName).isEqualTo("jane");
        assertThat(cb.names.get(0).lastName).isEqualTo("doe");
        assertThat(cb.names.get(1).firstName).isEqualTo("jake");
        assertThat(cb.names.get(1).lastName).isEqualTo("sully");
    }

    // catches a struct's strings passed in Java's modified UTF-8, and a struct with a string that
    // can't be passed unchanged reaching the native function
    @Test
    public void StringsInStructsArePassedAsUtf8OrRejectedTest() {
        CallbackSource cbSource = new CallbackSource();
        CallbackImpl cb = new CallbackImpl();
        cbSource.setInterface(cb);

        final Names valid = new Names("Zoe \uD83D\uDE00", "\uD83D\uDE00");
        cbSource.invokeOnNames(valid);
        assertThat(cb.name.firstName).isEqualTo(valid.firstName);
        assertThat(cb.name.lastName).isEqualTo(valid.lastName);

        cb.name = null;
        assertThatThrownBy(() -> cbSource.invokeOnNames(new Names("Zoe", "cut \uD83D"))).isInstanceOf(IllegalArgumentException.class);
        assertThat(cb.name).isNull();
    }

    static class CallbackFinalizerCounterImpl implements CallbackInterface {
        private final Counters counters;

        @Override
        public UInteger onValue(UInteger value) {
            return value;
        }
        @Override
        public Duration onDuration(Duration value) {
            return value;
        }

        @Override
        public void onNames(Names names) {}

        @Override
        public void onSeveralNames(java.util.List<Names> names) {}

        public CallbackFinalizerCounterImpl(Counters counters) {
            this.counters = counters;
            this.counters.numConstructorsCalled++;
        }

        @Override
        protected void finalize() {
            this.counters.numFinalizersCalled++;
        }
    }

    static class Counters {
        public int numConstructorsCalled = 0;
        public int numFinalizersCalled = 0;
    }
}
