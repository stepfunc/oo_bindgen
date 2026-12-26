using System;
using System.Collections.Generic;
using Xunit;
using foo;

namespace foo.Tests
{
    // A throwing callback must not terminate the process: native code receives the callback's fallback
    public class CallbackFailureTest
    {
        class FailingCallbacks : ICallbackInterface
        {
            public int namesCalls = 0;

            public uint OnValue(uint value)
            {
                throw new InvalidOperationException("OnValue failed on purpose");
            }

            public TimeSpan OnDuration(TimeSpan value)
            {
                return value;
            }

            public void OnNames(Names names)
            {
                namesCalls++;
                throw new InvalidOperationException("OnNames failed on purpose");
            }

            public void OnSeveralNames(ICollection<Names> names) {}
        }

        class FailingDefaults : IDefaultedInterface
        {
            public bool throwing = true;

            public bool GetBoolValue() { return true; }
            public int GetI32Value() { return 42; }
            public uint GetU32Value() { return 42; }
            public TimeSpan GetDurationMs() { return TimeSpan.FromMilliseconds(42); }
            public SwitchPosition GetSwitchPosition() { return SwitchPosition.On; }
            public void DoNothing(uint value) {}

            public WrappedNumber GetWrappedNumber()
            {
                if (throwing)
                {
                    throw new InvalidOperationException("GetWrappedNumber failed on purpose");
                }
                return null;
            }
        }

        class UnprintableException : Exception
        {
            public override string ToString()
            {
                throw new InvalidOperationException("ToString failed on purpose");
            }
        }

        class UnprintableFailure : ICallbackInterface
        {
            public uint OnValue(uint value) { throw new UnprintableException(); }
            public TimeSpan OnDuration(TimeSpan value) { return value; }
            public void OnNames(Names names) {}
            public void OnSeveralNames(ICollection<Names> names) {}
        }

        [Fact]
        public void UnprintableExceptionReturnsItsFallback()
        {
            // reporting the failure calls ToString(), which throws again inside the catch block
            var source = new CallbackSource();
            source.SetInterface(new UnprintableFailure());
            Assert.Equal(uint.MaxValue, source.SetValue(76));
        }

        [Fact]
        public void ThrowingCallbackReturnsItsFallback()
        {
            var source = new CallbackSource();
            source.SetInterface(new FailingCallbacks());

            // the schema declares u32::MAX as the fallback of OnValue
            Assert.Equal(uint.MaxValue, source.SetValue(76));
        }

        [Fact]
        public void ThrowingVoidCallbackReturnsToNativeCode()
        {
            var callbacks = new FailingCallbacks();
            var source = new CallbackSource();
            source.SetInterface(callbacks);

            source.InvokeOnNames(new Names("John", "Smith"));
            source.InvokeOnNames(new Names("Jane", "Doe"));

            Assert.Equal(2, callbacks.namesCalls);
        }

        [Fact]
        public void ThrowingCallbackWithDefaultReturnsTheDefault()
        {
            // the default implementation returns 42, while a zeroed struct would hold 0
            Assert.Equal(42, DefaultInterfaceTest.GetWrappedNumber(new FailingDefaults()).Num);
        }

        [Fact]
        public void CallbackReturningNullReturnsItsFallback()
        {
            // null can't be converted to the native struct
            var callbacks = new FailingDefaults();
            callbacks.throwing = false;
            Assert.Equal(42, DefaultInterfaceTest.GetWrappedNumber(callbacks).Num);
        }
    
        class FailingFallbackValues : IFallbackValues
        {
            static Exception Fail() { return new InvalidOperationException("failed on purpose"); }
            public ulong GetU64() { throw Fail(); }
            public long GetS64() { throw Fail(); }
            public int GetS32() { throw Fail(); }
            public bool GetBool() { throw Fail(); }
            public TimeSpan GetMs() { throw Fail(); }
            public TimeSpan GetS() { throw Fail(); }
            public float GetNan() { throw Fail(); }
            public double GetNegInf() { throw Fail(); }
            public float GetFrac() { throw Fail(); }
            public FallbackEnum GetEnum() { throw Fail(); }
            public double GetDefaultNan() { throw Fail(); }
            public ulong GetDefaultU64() { throw Fail(); }
            public bool GetDefaultWithFallback() { throw Fail(); }
            public FallbackStruct GetStruct() { throw Fail(); }
        }

        [Fact]
        public void FallbacksReachNativeCodeUnchanged()
        {
            // e.g. durations that TimeSpan can't represent, NaN and the integer extremes, alone
            // and in a struct
            Assert.Equal(0u, FallbackChecker.Check(new FailingFallbackValues()));
        }

        // returns enum values that aren't defined, and fails the other callbacks
        class UndefinedFallbackValues : FailingFallbackValues, IFallbackValues
        {
            public new FallbackEnum GetEnum() { return (FallbackEnum)7; }

            public new FallbackStruct GetStruct()
            {
                var value = new FallbackStruct();
                value.Choice = (FallbackEnum)7;
                return value;
            }
        }

        // catches an undefined enum value, alone or in a struct, that reaches native code, which
        // aborts the test process when it converts the one that's alone
        [Fact]
        public void CallbackReturningUndefinedEnumReturnsItsFallback()
        {
            Assert.Equal(0u, FallbackChecker.Check(new UndefinedFallbackValues()));
        }

        class DefinedFallbackValues : FailingFallbackValues, IFallbackValues
        {
            public new FallbackEnum GetEnum() { return FallbackEnum.Zero; }
            public new FallbackStruct GetStruct() { return new FallbackStruct(); }
        }

        // catches a check that refuses a defined value, alone or in a struct
        [Fact]
        public void CallbackReturningDefinedEnumReturnsIt()
        {
            // the bit of GetEnum and those of the struct, whose fields all differ from their fallback but the nested one
            Assert.Equal(1u << 9 | 0x1FFu << 14, FallbackChecker.Check(new DefinedFallbackValues()));
        }
}
}
