using System;
using System.Runtime.CompilerServices;
using Xunit;
using foo;

namespace foo.Tests
{
    public class ClassTest
    {
        [Fact]
        public void ConstructionDestructionTest()
        {
            var flag = new DestructionFlag();
            UseAndDrop(flag);
            Assert.False(flag.IsSet());

            GC.Collect();
            GC.WaitForPendingFinalizers();

            Assert.True(flag.IsSet());
        }

        // not inlined, so the instance is unreachable once it returns
        [MethodImpl(MethodImplOptions.NoInlining)]
        private static void UseAndDrop(DestructionFlag flag)
        {
            var testclass = new TestClass(41);
            testclass.ObserveDestruction(flag);
            Assert.Equal(41u, testclass.GetValue());

            testclass.IncrementValue();
            Assert.Equal(42u, testclass.GetValue());
        }
    }
}
