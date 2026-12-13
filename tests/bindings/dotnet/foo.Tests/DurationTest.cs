using System;
using Xunit;
using foo;

namespace foo.Tests
{
    public class DurationTest
    {
        [Fact]
        public void DurationZeroTest()
        {
            var zero = TimeSpan.Zero;
            Assert.Equal(zero, DurationEchoFunctions.MillisecondsEcho(zero));
            Assert.Equal(zero, DurationEchoFunctions.SecondsEcho(zero));
        }

        [Fact]
        public void Duration5sTest()
        {
            var fiveS = TimeSpan.FromSeconds(5);
            Assert.Equal(fiveS, DurationEchoFunctions.MillisecondsEcho(fiveS));
            Assert.Equal(fiveS, DurationEchoFunctions.SecondsEcho(fiveS));
        }

        [Fact]
        public void Duration250msTest()
        {
            var test = TimeSpan.FromMilliseconds(250);
            Assert.Equal(test, DurationEchoFunctions.MillisecondsEcho(test));
            Assert.Equal(TimeSpan.FromSeconds(0), DurationEchoFunctions.SecondsEcho(test));
        }

        [Fact]
        public void Duration41DaysTest()
        {
            var test = TimeSpan.FromDays(41);
            Assert.Equal(test, DurationEchoFunctions.MillisecondsEcho(test));
            Assert.Equal(test, DurationEchoFunctions.SecondsEcho(test));
        }

        [Fact]
        public void NegativeDurationIsZeroTest()
        {
            Assert.Equal(0UL, DurationEchoFunctions.MillisecondsToCount(TimeSpan.FromMilliseconds(-1)));
            Assert.Equal(0UL, DurationEchoFunctions.SecondsToCount(TimeSpan.FromSeconds(-1)));
        }

        [Fact]
        public void CountAboveTimeSpanMaxSaturatesTest()
        {
            // TimeSpan.MaxValue in whole milliseconds and seconds
            const ulong maxMilliseconds = 922337203685477;
            const ulong maxSeconds = 922337203685;
            Assert.Equal(TimeSpan.FromTicks(9223372036854770000), DurationEchoFunctions.MillisecondsFromCount(maxMilliseconds));
            Assert.Equal(TimeSpan.MaxValue, DurationEchoFunctions.MillisecondsFromCount(maxMilliseconds + 1));
            Assert.Equal(TimeSpan.MaxValue, DurationEchoFunctions.MillisecondsFromCount(ulong.MaxValue));
            Assert.Equal(TimeSpan.FromTicks(9223372036850000000), DurationEchoFunctions.SecondsFromCount(maxSeconds));
            Assert.Equal(TimeSpan.MaxValue, DurationEchoFunctions.SecondsFromCount(maxSeconds + 1));
            Assert.Equal(TimeSpan.MaxValue, DurationEchoFunctions.SecondsFromCount(ulong.MaxValue));
        }

        [Fact]
        public void DurationTruncatesToWholeUnitsTest()
        {
            // one tick short of a billion seconds, which a double rounds up
            var test = TimeSpan.FromTicks(9_999_999_999_999_999);
            Assert.Equal(999_999_999_999UL, DurationEchoFunctions.MillisecondsToCount(test));
            Assert.Equal(999_999_999UL, DurationEchoFunctions.SecondsToCount(test));
        }
    }
}
