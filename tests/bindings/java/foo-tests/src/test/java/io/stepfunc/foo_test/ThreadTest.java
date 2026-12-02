package io.stepfunc.foo_test;

import io.stepfunc.foo.MathIsBroken;
import io.stepfunc.foo.BrokenMathException;
import io.stepfunc.foo.ValueChangeListener;
import io.stepfunc.foo.ThreadClass;

import org.joou.UInteger;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.Disabled;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;

import static org.assertj.core.api.Assertions.*;
import static org.joou.Unsigned.uint;

class ThreadTest {
    @Test
    void testAsynchronousCallbacks() throws Exception {
        List<UInteger> values = new ArrayList<>();
        ThreadClass tc = new ThreadClass(uint(42), v -> values.add(v));
        UInteger result = tc.add(uint(4)).toCompletableFuture().get();
        assertThat(result).isEqualTo(uint(46));
        tc.update(uint(43));
        tc.execute(value -> uint(2*value.intValue()));
        // the thread handles messages in order, so this completes after the two above
        assertThat(tc.add(uint(0)).toCompletableFuture().get()).isEqualTo(uint(86));

        assertThat(values.size()).isEqualTo(4);
        assertThat(values.get(0)).isEqualTo(uint(46));
        assertThat(values.get(1)).isEqualTo(uint(43));
        assertThat(values.get(2)).isEqualTo(uint(86));
        assertThat(values.get(3)).isEqualTo(uint(86));
    }

    @Test
    void testAsynchronousExceptions() throws Exception {

        ThreadClass tc = new ThreadClass(uint(42), v -> {});

        try {
            tc.queueError(MathIsBroken.MATH_IS_BROKE);
            UInteger result = tc.add(uint(4)).toCompletableFuture().get();
            fail("Exception not thrown");
        }
        catch(ExecutionException ex) {
            BrokenMathException cause = (BrokenMathException) ex.getCause();
            assertThat(cause.error).isEqualTo(MathIsBroken.MATH_IS_BROKE);
        }
    }

    @Test
    void promiseStillCompletesIfDropped() throws Exception {

        ThreadClass tc = new ThreadClass(uint(42), v -> {});
        tc.dropNextAdd();

        try {
            tc.dropNextAdd();
            UInteger result = tc.add(uint(4)).toCompletableFuture().get();
            fail("Exception not thrown");
        }
        catch(ExecutionException ex) {
            BrokenMathException cause = (BrokenMathException) ex.getCause();
            assertThat(cause.error).isEqualTo(MathIsBroken.DROPPED);
        }
    }

    // catches a pending request keeping the instance it was made on reachable, so that the
    // instance is never destroyed and the request never completes
    @Test
    void pendingRequestDoesNotKeepInstanceReachable() throws Exception {
        CompletableFuture<UInteger> pending = startHeldAdd();

        // System.gc() is only a request, so ask until cleanup runs or the deadline passes
        long deadline = System.nanoTime() + 10_000_000_000L;
        while (!pending.isDone() && System.nanoTime() < deadline) {
            System.gc();
            Thread.sleep(10);
        }

        assertThat(pending).isCompletedExceptionally();
        assertThatThrownBy(pending::get)
                .cause()
                .isInstanceOfSatisfying(BrokenMathException.class, ex -> assertThat(ex.error).isEqualTo(MathIsBroken.DROPPED));
    }

    // destroying the instance completes the held request
    private static CompletableFuture<UInteger> startHeldAdd() {
        ThreadClass tc = new ThreadClass(uint(42), v -> {});
        tc.holdNextAdd();
        return tc.add(uint(4)).toCompletableFuture();
    }
}
