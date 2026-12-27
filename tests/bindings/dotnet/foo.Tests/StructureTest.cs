using System;
using Xunit;
using foo;

namespace foo.Tests
{
    class EmptyInterface : IEmptyInterface {}

    class InitializerListener : IInitializerListener {}

    public class StructureTest
    {
        private static void CheckNumbersDefaults(Numbers x)
        {
            Assert.Equal(1u, x.Uint8Value);
            Assert.Equal(-1, x.Int8Value);
            Assert.Equal(2u, x.Uint16Value);
            Assert.Equal(-2, x.Int16Value);
            Assert.Equal(3u, x.Uint32Value);
            Assert.Equal(-3, x.Int32Value);
            Assert.Equal(4u, x.Uint64Value);
            Assert.Equal(-4, x.Int64Value);
            Assert.Equal(12.34f, x.FloatValue);
            Assert.Equal(-56.78, x.DoubleValue);
        }

        private static void CheckInnerStructureDefaults(InnerStructure x)
        {
            Assert.NotNull(x.InterfaceField);
            CheckNumbersDefaults(x.NumbersField);
        }

        private static void CheckStructureDefaults(Structure x)
        {
            Assert.False(x.BooleanFalse);
            Assert.True(x.BooleanTrue);
            Assert.Equal(StructureEnum.Var1, x.EnumVar1);
            Assert.Equal(StructureEnum.Var2, x.EnumVar2);
            Assert.Equal(TimeSpan.FromMilliseconds(4200), x.DurationMillis);
            Assert.Equal(TimeSpan.FromSeconds(76), x.DurationSeconds);
            Assert.Equal("Hello", x.StringHello);
            CheckInnerStructureDefaults(x.InnerStructure);
        }

        [Fact]
        public void StructureConstructorTest()
        {
            var x = new Structure(new InnerStructure(new EmptyInterface()));
            CheckStructureDefaults(x);
        }

        [Fact]
        public void StructureBuilderMethodsTest()
        {
            var x = new Structure(new InnerStructure(new EmptyInterface()))
                .WithBooleanFalse(true) // introducing some chaos
                .WithBooleanTrue(false);

            Assert.True(x.BooleanFalse);
            Assert.False(x.BooleanTrue);
        }

        [Fact]
        public void StaticFullInitializerTest()
        {
            var listener = new InitializerListener();
            var x = StaticOnly.Create(1, 2, listener);
            Assert.Equal(1, x.First);
            Assert.Equal(2, x.Second);
            Assert.Same(listener, x.Listener);
        }

        [Fact]
        public void StaticAndNormalFullInitializersTest()
        {
            var listener = new InitializerListener();

            var x = StaticAndNormal.Create(1, 2, listener);
            Assert.Equal(1, x.First);
            Assert.Equal(2, x.Second);
            Assert.Same(listener, x.Listener);

            var y = new StaticAndNormal(3, 4, listener);
            Assert.Equal(3, y.First);
            Assert.Equal(4, y.Second);
            Assert.Same(listener, y.Listener);
        }

        [Fact]
        public void TwoNormalInitializersTest()
        {
            var x = new TwoNormal("cert.pem", "key.pem", "secret");
            Assert.Equal("cert.pem", x.Certificate);
            Assert.Equal("key.pem", x.PrivateKey);
            Assert.Equal("secret", x.Password);

            var y = new TwoNormal("cert.pem", "key.pem");
            Assert.Equal("cert.pem", y.Certificate);
            Assert.Equal("key.pem", y.PrivateKey);
            Assert.Equal("", y.Password);
        }

        // catches the strings of a struct passed by reference, or of a struct inside it, being freed
        // before native code reads them
        [Fact]
        public void StringsOutliveCallByReferenceTest()
        {
            var value = new TitledNames("Captain", new Names("John", "Smith"));

            Assert.Equal("Captain", TitledNamesHelpers.GetTitle(value));
            Assert.Equal("Smith", TitledNamesHelpers.GetLastName(value));
        }
    }
}
