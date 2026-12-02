using System;
using Xunit;
using foo;

namespace foo.Tests
{
    // implements none of the callbacks, so each call uses the interface's default
    class DefaultInterfaceImpl : IDefaultedInterface {}

    public class DefaultInterfaceMethodTest
    {
        [Fact]
        public void UnimplementedCallbacksReturnTheirDefaults()
        {
            IDefaultedInterface di = new DefaultInterfaceImpl();

            DefaultInterfaceTest.InvokeDoNothing(di);

            Assert.True(DefaultInterfaceTest.GetBoolValue(di));
            Assert.Equal(42, DefaultInterfaceTest.GetI32Value(di));
            Assert.Equal(42u, DefaultInterfaceTest.GetU32Value(di));
            Assert.Equal(TimeSpan.FromMilliseconds(42), DefaultInterfaceTest.GetDurationValue(di));
            Assert.Equal(SwitchPosition.On, DefaultInterfaceTest.GetSwitchPos(di));
            Assert.Equal(42, DefaultInterfaceTest.GetWrappedNumber(di).Num);
        }

        // a default that throws would still pass through native code, which gets the same value as
        // the callback's fallback, so call each default directly too
        [Fact]
        public void DefaultsReturnTheirValuesWhenCalledDirectly()
        {
            IDefaultedInterface di = new DefaultInterfaceImpl();

            di.DoNothing(42);
            Assert.True(di.GetBoolValue());
            Assert.Equal(42, di.GetI32Value());
            Assert.Equal(42u, di.GetU32Value());
            Assert.Equal(TimeSpan.FromMilliseconds(42), di.GetDurationMs());
            Assert.Equal(SwitchPosition.On, di.GetSwitchPosition());
            Assert.Equal(42, di.GetWrappedNumber().Num);
        }
    }
}
