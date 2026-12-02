package io.stepfunc.foo_test;

import io.stepfunc.foo.DestructionFlag;
import io.stepfunc.foo.HandOverHelper;
import io.stepfunc.foo.InstanceLabel;
import io.stepfunc.foo.TestClass;
import org.joou.UInteger;
import org.junit.jupiter.api.Test;

import java.util.ArrayList;
import java.util.List;

import static org.assertj.core.api.Assertions.assertThat;
import static org.joou.Unsigned.uint;

// Instances that native code hands over are destroyed once: by the wrapper's cleanup when it is
// adopted, and by native code when it isn't
public class ClassAdoptionTest {
    // catches a factory result that is leaked instead of adopted
    @Test
    public void factoryResultIsDestroyedOnceUnreachable() throws InterruptedException {
        DestructionFlag flag = new DestructionFlag();
        createAndDrop(flag);
        collectUntilSet(flag);
        assertThat(flag.isSet()).isTrue();
    }

    // catches an instance handed to a callback that is leaked instead of adopted
    @Test
    public void callbackArgumentIsDestroyedOnceUnreachable() throws InterruptedException {
        DestructionFlag flag = new DestructionFlag();
        List<UInteger> values = new ArrayList<>();
        HandOverHelper.handOverInstance(uint(42), flag, true, (label, instance) -> {
            assertThat(label).isEqualTo(InstanceLabel.FIRST);
            values.add(instance.getValue());
        });
        assertThat(values).containsExactly(uint(42));
        collectUntilSet(flag);
        assertThat(flag.isSet()).isTrue();
    }

    // catches an instance leaked when converting an earlier argument fails, so the callback never
    // receives it; the failure is reported on stderr
    @Test
    public void undeliveredCallbackArgumentIsDestroyed() {
        DestructionFlag flag = new DestructionFlag();
        List<UInteger> values = new ArrayList<>();
        HandOverHelper.handOverInstance(uint(42), flag, false, (label, instance) -> values.add(instance.getValue()));
        assertThat(values).isEmpty();
        assertThat(flag.isSet()).isTrue();
    }

    private static void createAndDrop(DestructionFlag flag) {
        assertThat(TestClass.createObserved(uint(7), flag).getValue()).isEqualTo(uint(7));
    }

    // System.gc() is only a request, so ask until cleanup runs or the deadline passes
    private static void collectUntilSet(DestructionFlag flag) throws InterruptedException {
        long deadline = System.nanoTime() + 10_000_000_000L;
        while (!flag.isSet() && System.nanoTime() < deadline) {
            System.gc();
            Thread.sleep(10);
        }
    }
}
