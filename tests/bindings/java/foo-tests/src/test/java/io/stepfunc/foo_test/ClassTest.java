package io.stepfunc.foo_test;

import io.stepfunc.foo.DestructionFlag;
import io.stepfunc.foo.TestClass;
import org.junit.jupiter.api.Test;

import static org.assertj.core.api.Assertions.assertThat;
import static org.joou.Unsigned.uint;

public class ClassTest {
    @Test
    public void ConstructionDestructionTest() throws InterruptedException {
        DestructionFlag flag = new DestructionFlag();
        useAndDrop(flag);
        assertThat(flag.isSet()).isFalse();

        // System.gc() is only a request, so ask until cleanup runs or the deadline passes
        long deadline = System.nanoTime() + 10_000_000_000L;
        while (!flag.isSet() && System.nanoTime() < deadline) {
            System.gc();
            Thread.sleep(10);
        }

        assertThat(flag.isSet()).isTrue();
    }

    private static void useAndDrop(DestructionFlag flag) {
        TestClass testclass = new TestClass(uint(41));
        testclass.observeDestruction(flag);
        assertThat(testclass.getValue()).isEqualTo(uint(41));

        testclass.incrementValue();
        assertThat(testclass.getValue()).isEqualTo(uint(42));
    }
}
