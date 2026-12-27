package io.stepfunc.foo_test;

import io.stepfunc.foo.DurationEchoFunctions;
import org.junit.jupiter.api.Test;

import java.time.Duration;
import org.joou.ULong;

import static org.assertj.core.api.Assertions.assertThat;
import static org.joou.Unsigned.ulong;

public class DurationTest {
    @Test
    public void DurationZeroTest() {
        Duration zero = Duration.ZERO;
        assertThat(DurationEchoFunctions.millisecondsEcho(zero)).isEqualTo(zero);
        assertThat(DurationEchoFunctions.secondsEcho(zero)).isEqualTo(zero);
    }

    @Test
    public void Duration5sTest() {
        Duration test = Duration.ofSeconds(5);
        assertThat(DurationEchoFunctions.millisecondsEcho(test)).isEqualTo(test);
        assertThat(DurationEchoFunctions.secondsEcho(test)).isEqualTo(test);
    }

    @Test
    public void Duration250msTest() {
        Duration test = Duration.ofMillis(250);
        assertThat(DurationEchoFunctions.millisecondsEcho(test)).isEqualTo(test);
        assertThat(DurationEchoFunctions.secondsEcho(test)).isEqualTo(Duration.ZERO);
    }

    @Test
    public void Duration41DaysTest() {
        Duration test = Duration.ofDays(41);
        assertThat(DurationEchoFunctions.millisecondsEcho(test)).isEqualTo(test);
        assertThat(DurationEchoFunctions.secondsEcho(test)).isEqualTo(test);
    }

    @Test
    public void NegativeDurationIsZeroTest() {
        // a Duration of -1 ms has -1 seconds and 999,000,000 nanoseconds
        Duration test = Duration.ofMillis(-1);
        assertThat(DurationEchoFunctions.millisecondsToCount(test)).isEqualTo(ulong(0));
        assertThat(DurationEchoFunctions.secondsToCount(test)).isEqualTo(ulong(0));
    }

    // u64::MAX milliseconds is 18,446,744,073,709,551 seconds and 615 milliseconds
    private static final long MAX_COUNT_SECONDS = 18_446_744_073_709_551L;

    @Test
    public void DurationAboveMaxCountSaturatesTest() {
        assertThat(DurationEchoFunctions.millisecondsToCount(Duration.ofSeconds(MAX_COUNT_SECONDS, 614_000_000))).isEqualTo(ULong.valueOf("18446744073709551614"));
        assertThat(DurationEchoFunctions.millisecondsToCount(Duration.ofSeconds(MAX_COUNT_SECONDS, 615_000_000))).isEqualTo(ULong.MAX);
        assertThat(DurationEchoFunctions.millisecondsToCount(Duration.ofSeconds(MAX_COUNT_SECONDS, 616_000_000))).isEqualTo(ULong.MAX);
        assertThat(DurationEchoFunctions.millisecondsToCount(Duration.ofSeconds(Long.MAX_VALUE))).isEqualTo(ULong.MAX);
    }

    @Test
    public void MaxCountOfMillisecondsIsExactTest() {
        assertThat(DurationEchoFunctions.millisecondsFromCount(ULong.MAX)).isEqualTo(Duration.ofSeconds(MAX_COUNT_SECONDS, 615_000_000));
    }

    @Test
    public void CountOfSecondsAboveLongMaxSaturatesTest() {
        assertThat(DurationEchoFunctions.secondsFromCount(ULong.MAX)).isEqualTo(Duration.ofSeconds(Long.MAX_VALUE));
    }
}
