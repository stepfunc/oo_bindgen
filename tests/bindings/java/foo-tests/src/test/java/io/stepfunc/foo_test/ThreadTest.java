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
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.TimeUnit;

import static org.assertj.core.api.Assertions.*;
import static org.joou.Unsigned.uint;

class ThreadTest {
    @Test
    void testAsynchronousCallbacks() throws Exception {
        List<UInteger> values = new ArrayList<>();
        ThreadClass tc = new ThreadClass(uint(42), v -> values.add(v));
        UInteger result = tc.add(uint(4)).get();
        assertThat(result).isEqualTo(uint(46));
        tc.update(uint(43));
        tc.execute(value -> uint(2*value.intValue()));
        // the thread handles messages in order, so this completes after the two above
        assertThat(tc.add(uint(0)).get()).isEqualTo(uint(86));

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
            UInteger result = tc.add(uint(4)).get();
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
            UInteger result = tc.add(uint(4)).get();
            fail("Exception not thrown");
        }
        catch(ExecutionException ex) {
            BrokenMathException cause = (BrokenMathException) ex.getCause();
            assertThat(cause.error).isEqualTo(MathIsBroken.DROPPED);
        }
    }

    // catches a future that completes on the library's thread, where a caller's blocking
    // continuation keeps the library from completing anything else
    @Test
    void continuationsDoNotBlockTheLibrary() throws Exception {
        CountDownLatch chained = new CountDownLatch(1);
        // holds the library's thread until the continuations are in place
        ThreadClass tc = new ThreadClass(uint(42), v -> await(chained));
        tc.update(uint(1));

        CompletableFuture<UInteger> afterSuccess = tc.add(uint(1)).thenApply(v -> addAndWait(tc));
        tc.queueError(MathIsBroken.MATH_IS_BROKE);
        CompletableFuture<UInteger> afterFailure = tc.add(uint(1)).exceptionally(ex -> addAndWait(tc));
        chained.countDown();

        assertThat(afterSuccess).succeedsWithin(20, TimeUnit.SECONDS);
        assertThat(afterFailure).succeedsWithin(20, TimeUnit.SECONDS);
    }

    private static UInteger addAndWait(ThreadClass tc) {
        return tc.add(uint(1)).orTimeout(5, TimeUnit.SECONDS).join();
    }

    private static void await(CountDownLatch latch) {
        try {
            latch.await();
        } catch (InterruptedException ex) {
            throw new IllegalStateException(ex);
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
        return tc.add(uint(4));
    }
}
