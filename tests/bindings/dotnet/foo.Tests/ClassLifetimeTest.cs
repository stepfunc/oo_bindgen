using System;
using System.Linq;
using System.Runtime.CompilerServices;
using Xunit;
using foo;

namespace foo.Tests
{
    // captures nothing, so it keeps no instance alive
    class Collector : ICollector
    {
        public void Collect()
        {
            GC.Collect();
            GC.WaitForPendingFinalizers();
        }
    }

    // Each instance is used last by the call under test, so only the bindings keep it alive while
    // native code runs
    public class ClassLifetimeTest
    {
        // catches an instance freed while a method that was called on it is still running
        [Fact]
        public void ReceiverOutlivesCollectionDuringCall()
        {
            Assert.False(ReceiverDestroyedDuringCall());
        }

        // catches an argument freed while the function it was passed to is still running
        [Fact]
        public void ArgumentOutlivesCollectionDuringCall()
        {
            Assert.False(ArgumentDestroyedDuringCall());
        }

        // catches an instance freed while a result borrowed from the call is still being converted
        [Fact]
        public void ReceiverOutlivesCollectionDuringResultConversion()
        {
            Assert.Equal(new bool[] { false }, ReceiverDestroyedDuringConversion());
        }

        [MethodImpl(MethodImplOptions.NoInlining)]
        private static bool ReceiverDestroyedDuringCall()
        {
            return Observed().DestroyedDuringCall(new Collector());
        }

        [MethodImpl(MethodImplOptions.NoInlining)]
        private static bool ArgumentDestroyedDuringCall()
        {
            return TestClass.ArgDestroyedDuringCall(Observed(), new Collector());
        }

        [MethodImpl(MethodImplOptions.NoInlining)]
        private static bool[] ReceiverDestroyedDuringConversion()
        {
            return Observed().DestroyedDuringConversion(new Collector()).Destroyed.ToArray();
        }

        // the flag is dropped too: the instance holds its own reference to what it sets
        [MethodImpl(MethodImplOptions.NoInlining)]
        private static TestClass Observed()
        {
            var instance = new TestClass(0);
            instance.ObserveDestruction(new DestructionFlag());
            return instance;
        }
    }
}
