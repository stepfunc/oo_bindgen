package io.stepfunc.foo_test;

import io.stepfunc.foo.StringCollectionTestMethods;
import org.junit.jupiter.api.Test;

import java.util.AbstractList;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Iterator;
import java.util.List;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;
import static org.joou.Unsigned.uint;

public class CollectionTest {
    @Test
    public void StringCollectionTest() {
        List<String> strings = new ArrayList<>();
        strings.add("Hello");
        strings.add("World!");
        strings.add("Émile");

        assertThat(StringCollectionTestMethods.getSize(strings)).isEqualTo(uint(3));
        assertThat(StringCollectionTestMethods.getValue(strings, uint(0))).isEqualTo("Hello");
        assertThat(StringCollectionTestMethods.getValue(strings, uint(1))).isEqualTo("World!");
        assertThat(StringCollectionTestMethods.getValue(strings, uint(2))).isEqualTo("Émile");
    }

    @Test
    public void StringCollectionWithReserveTest() {
        List<String> strings = new ArrayList<>();
        strings.add("Hello");
        strings.add("World!");
        strings.add("Émile");

        assertThat(StringCollectionTestMethods.getSizeWithReserve(strings)).isEqualTo(uint(3));
        assertThat(StringCollectionTestMethods.getValueWithReserve(strings, uint(0))).isEqualTo("Hello");
        assertThat(StringCollectionTestMethods.getValueWithReserve(strings, uint(1))).isEqualTo("World!");
        assertThat(StringCollectionTestMethods.getValueWithReserve(strings, uint(2))).isEqualTo("Émile");
    }

    @Test
    public void NegativeSizeWithReserveThrows() {
        // a broken list must not reach the native library as a reserve of about 4 billion
        List<String> strings = new AbstractList<String>() {
            public String get(int index) { return "Hello"; }
            public int size() { return -1; }
            public Iterator<String> iterator() { return Arrays.asList("Hello", "World!").iterator(); }
        };

        assertThatThrownBy(() -> StringCollectionTestMethods.getSizeWithReserve(strings))
                .isInstanceOf(RuntimeException.class);
    }

    @Test
    public void ExceptionFromIteratorPropagates() {
        // the generated Java checks the items for null with a first iterator, then native code
        // converts them with a second one, which fails on its second item
        List<String> strings = new AbstractList<String>() {
            private int iterators = 0;
            public String get(int index) { return "Hello"; }
            public int size() { return 2; }
            public Iterator<String> iterator() {
                iterators++;
                if (iterators == 1) {
                    return Arrays.asList("Hello", "World!").iterator();
                }
                return new Iterator<String>() {
                    private int returned = 0;
                    public boolean hasNext() { return returned < 2; }
                    public String next() {
                        if (returned++ == 1) {
                            throw new IllegalStateException("iterator fails");
                        }
                        return "Hello";
                    }
                };
            }
        };

        // rather than ending the list at the failure, giving the native library one item
        assertThatThrownBy(() -> StringCollectionTestMethods.getSize(strings))
                .isInstanceOf(IllegalStateException.class);
    }
}
