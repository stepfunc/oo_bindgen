using System;
using Xunit;
using foo;

namespace foo.Tests
{
    // Each test catches a reference that the generated method doesn't check, or reports by another
    // name
    public class NullArgumentTest
    {
        private static string NullArgument(Action call)
        {
            return Assert.Throws<ArgumentNullException>(call).ParamName;
        }

        [Fact]
        public void Interface()
        {
            var source = new CallbackSource();
            Assert.Equal("cb", NullArgument(() => source.SetInterface(null)));
        }

        [Fact]
        public void DelegateInConstructor()
        {
            Assert.Equal("receiver", NullArgument(() => new ThreadClass(42, null)));
        }

        [Fact]
        public void InterfaceInStruct()
        {
            var credentials = new Credentials(null, "12345", new Names("John", "Smith"));
            Assert.Equal("credentials.Audit", NullArgument(() => ClassWithPassword.CheckCredentials(new CallbackImpl(), credentials)));
        }

        [Fact]
        public void StringInNestedStruct()
        {
            var credentials = new Credentials(new CallbackImpl(), "12345", new Names("John", null));
            Assert.Equal("credentials.Owner.LastName", NullArgument(() => ClassWithPassword.CheckCredentials(new CallbackImpl(), credentials)));
        }

        [Fact]
        public void Struct()
        {
            Assert.Equal("credentials", NullArgument(() => ClassWithPassword.CheckCredentials(new CallbackImpl(), null)));
        }

        [Fact]
        public void StructByReference()
        {
            Assert.Equal("value", NullArgument(() => UniversalInterfaceTests.GetInnerValue(null)));
        }

        [Fact]
        public void StructInStructByReference()
        {
            var value = new UniversalOuterStruct();
            Assert.Equal(-42, UniversalInterfaceTests.GetInnerValue(value));

            value.Inner = null;
            Assert.Equal("value.Inner", NullArgument(() => UniversalInterfaceTests.GetInnerValue(value)));
        }

        [Fact]
        public void Class()
        {
            Assert.Equal("instance", NullArgument(() => TestClass.ArgDestroyedDuringCall(null, new Collector())));
        }

        [Fact]
        public void String()
        {
            Assert.Equal("value", NullArgument(() => StringClass.GetLength(null)));
        }
    }
}
