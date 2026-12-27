using System;
using Xunit;
using foo;
using System.Linq;
using System.Collections;
using System.Collections.Generic;
using System.Runtime.CompilerServices;

namespace foo.Tests
{
    // yields one item, then throws
    class FailingCollection : ICollection<string>
    {
        public int Count => 2;
        public bool IsReadOnly => true;

        public IEnumerator<string> GetEnumerator()
        {
            yield return "Hello";
            throw new InvalidOperationException();
        }

        IEnumerator IEnumerable.GetEnumerator() => GetEnumerator();
        public void Add(string item) => throw new NotSupportedException();
        public void Clear() => throw new NotSupportedException();
        public bool Contains(string item) => throw new NotSupportedException();
        public void CopyTo(string[] array, int arrayIndex) => throw new NotSupportedException();
        public bool Remove(string item) => throw new NotSupportedException();
    }

    // the only class that creates collections, so its tests, which run one at a time, can count them
    public class CollectionTest
    {
        [Fact]
        public void StringCollectionTest()
        {
            var strings = new List<string>();
            strings.Add("Hello");
            strings.Add("World!");
            strings.Add("Émile");

            Assert.Equal((uint)strings.Count, StringCollectionTestMethods.GetSize(strings));
            Assert.Equal("Hello", StringCollectionTestMethods.GetValue(strings, 0));
            Assert.Equal("World!", StringCollectionTestMethods.GetValue(strings, 1));
            Assert.Equal("Émile", StringCollectionTestMethods.GetValue(strings, 2));
        }

        [Fact]
        public void StringCollectionWithReserveTest()
        {
            var strings = new List<string>();
            strings.Add("Hello");
            strings.Add("World!");
            strings.Add("Émile");

            Assert.Equal((uint)strings.Count, StringCollectionTestMethods.GetSizeWithReserve(strings));
            Assert.Equal("Hello", StringCollectionTestMethods.GetValueWithReserve(strings, 0));
            Assert.Equal("World!", StringCollectionTestMethods.GetValueWithReserve(strings, 1));
            Assert.Equal("Émile", StringCollectionTestMethods.GetValueWithReserve(strings, 2));
        }

        // catches a native collection that nothing frees when enumerating the application's throws
        [Fact]
        public void FailedEnumerationFreesCollection()
        {
            Assert.Throws<InvalidOperationException>(() => StringCollectionTestMethods.GetSize(new FailingCollection()));

            Assert.Equal(0u, StringCollectionTestMethods.GetLiveCollections());
        }

        // catches a null item that's only noticed while it's converted, or not at all
        [Fact]
        public void NullItemThrows()
        {
            var strings = new List<string> { "Hello", null };

            var ex = Assert.Throws<ArgumentNullException>(() => StringCollectionTestMethods.GetSize(strings));

            Assert.Equal("item", ex.ParamName);
            Assert.Equal(0u, StringCollectionTestMethods.GetLiveCollections());
        }

        // not inlined, so the callback is unreachable once it returns
        [MethodImpl(MethodImplOptions.NoInlining)]
        private static void FailToConvertSecond(Counters counters)
        {
            var callback = new CallbackFinalizerCounterImpl(counters);
            var first = new List<string> { "Hello" };
            Assert.Throws<InvalidOperationException>(() => StringCollectionTestMethods.GetTotalSize(callback, first, new FailingCollection()));
        }

        // catches an earlier argument that isn't freed when a later one fails to convert, and a
        // callback converted before an argument that can still fail
        [Fact]
        public void FailedConversionFreesEarlierArguments()
        {
            var counters = new Counters();

            FailToConvertSecond(counters);

            GC.Collect();
            GC.WaitForPendingFinalizers();

            Assert.Equal(0u, StringCollectionTestMethods.GetLiveCollections());
            Assert.Equal(1, counters.numConstructorsCalled);
            Assert.Equal(1, counters.numFinalizersCalled);
        }

        // catches an argument that's converted before a later one is checked for null
        [Fact]
        public void ChecksEveryArgumentBeforeConvertingAny()
        {
            var callback = new CallbackImpl();

            var ex = Assert.Throws<ArgumentNullException>(() => StringCollectionTestMethods.GetTotalSize(callback, new FailingCollection(), null));

            Assert.Equal("second", ex.ParamName);
        }
    }
}
