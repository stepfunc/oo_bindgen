using System;
using System.Collections.Generic;
using Xunit;
using foo;

namespace foo.Tests
{
    public class EnumTest
    {
        [Fact]
        public void EnumZeroToFiveEchoTest()
        {
            var value = EnumZeroToFive.Zero;
            var result = EnumEchoFunctions.EnumZeroToFiveEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(0, (int)result);

            value = EnumZeroToFive.One;
            result = EnumEchoFunctions.EnumZeroToFiveEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(1, (int)result);

            value = EnumZeroToFive.Two;
            result = EnumEchoFunctions.EnumZeroToFiveEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(2, (int)result);

            value = EnumZeroToFive.Three;
            result = EnumEchoFunctions.EnumZeroToFiveEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(3, (int)result);

            value = EnumZeroToFive.Four;
            result = EnumEchoFunctions.EnumZeroToFiveEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(4, (int)result);

            value = EnumZeroToFive.Five;
            result = EnumEchoFunctions.EnumZeroToFiveEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(5, (int)result);
        }

        [Fact]
        public void EnumOneToSixEchoTest()
        {
            var value = EnumOneToSix.One;
            var result = EnumEchoFunctions.EnumOneToSixEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(1, (int)result);

            value = EnumOneToSix.Two;
            result = EnumEchoFunctions.EnumOneToSixEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(2, (int)result);

            value = EnumOneToSix.Three;
            result = EnumEchoFunctions.EnumOneToSixEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(3, (int)result);

            value = EnumOneToSix.Four;
            result = EnumEchoFunctions.EnumOneToSixEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(4, (int)result);

            value = EnumOneToSix.Five;
            result = EnumEchoFunctions.EnumOneToSixEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(5, (int)result);

            value = EnumOneToSix.Six;
            result = EnumEchoFunctions.EnumOneToSixEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(6, (int)result);
        }

        [Fact]
        public void EnumDisjointEchoTest()
        {
            var value = EnumDisjoint.Five;
            var result = EnumEchoFunctions.EnumDisjointEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(5, (int)result);

            value = EnumDisjoint.One;
            result = EnumEchoFunctions.EnumDisjointEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(1, (int)result);

            value = EnumDisjoint.Twenty;
            result = EnumEchoFunctions.EnumDisjointEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(20, (int)result);

            value = EnumDisjoint.Four;
            result = EnumEchoFunctions.EnumDisjointEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(4, (int)result);

            value = EnumDisjoint.Seven;
            result = EnumEchoFunctions.EnumDisjointEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(7, (int)result);

            value = EnumDisjoint.Two;
            result = EnumEchoFunctions.EnumDisjointEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(2, (int)result);
        }

        [Fact]
        public void EnumSingleEchoTest()
        {
            var value = EnumSingle.Single;
            var result = EnumEchoFunctions.EnumSingleEcho(value);
            Assert.Equal(value, result);
            Assert.Equal(0, (int)result);
        }

        // Without its check, native code panics on an undefined value, which aborts the test process
        private static void ThrowsUndefined(string name, object value, Action call)
        {
            var ex = Assert.Throws<ArgumentOutOfRangeException>(call);
            Assert.Equal(name, ex.ParamName);
            Assert.Equal(value, ex.ActualValue);
        }

        // catches a range check, which accepts the gaps between values
        [Fact]
        public void UndefinedArgumentThrows()
        {
            foreach (var value in new[] { -1, 0, 3, 6, 19, 21 })
            {
                var undefined = (EnumDisjoint)value;
                ThrowsUndefined("value", undefined, () => EnumEchoFunctions.EnumDisjointEcho(undefined));
            }
        }

        [Fact]
        public void UndefinedStructFieldThrows()
        {
            var undefined = (EnumDisjoint)3;
            var outer = new EnumOuter(new EnumInner(undefined));

            ThrowsUndefined("outer.Inner.Choice", undefined, () => EnumContainerFunctions.GetByValue(outer));
            ThrowsUndefined("outer.Inner.Choice", undefined, () => EnumContainerFunctions.GetByReference(outer));

            outer.Inner.Choice = EnumDisjoint.Twenty;
            Assert.Equal(EnumDisjoint.Twenty, EnumContainerFunctions.GetByValue(outer));
            Assert.Equal(EnumDisjoint.Twenty, EnumContainerFunctions.GetByReference(outer));
        }

        // catches an enum that's read before the struct that contains it is checked for null
        [Fact]
        public void NullStructAroundEnumThrows()
        {
            var ex = Assert.Throws<ArgumentNullException>(() => EnumContainerFunctions.GetByValue(new EnumOuter(null)));
            Assert.Equal("outer.Inner", ex.ParamName);
        }

        [Fact]
        public void UndefinedCollectionItemThrows()
        {
            var undefined = (EnumDisjoint)3;
            var list = new List<EnumDisjoint> { EnumDisjoint.One, undefined };
            ThrowsUndefined("item", undefined, () => EnumContainerFunctions.ListContains(list, EnumDisjoint.One));

            list[1] = EnumDisjoint.Twenty;
            Assert.True(EnumContainerFunctions.ListContains(list, EnumDisjoint.Twenty));
            Assert.False(EnumContainerFunctions.ListContains(list, EnumDisjoint.Two));
        }

        // catches an enum that's checked after an earlier argument is converted, which would report
        // the list's item
        [Fact]
        public void ChecksEnumBeforeConvertingAnyArgument()
        {
            var undefined = (EnumDisjoint)3;
            var list = new List<EnumDisjoint> { undefined };
            ThrowsUndefined("value", undefined, () => EnumContainerFunctions.ListContains(list, undefined));
        }
    }
}
