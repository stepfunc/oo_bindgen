package io.stepfunc.foo_test;

import io.stepfunc.foo.StringClass;
import org.junit.jupiter.api.Test;

import java.io.UnsupportedEncodingException;
import java.nio.charset.StandardCharsets;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

public class StringTest {
    final String ENGLISH_SENTENCE_1 = "I like to be home with my monkey and my dog";
    final String ENGLISH_SENTENCE_2 = "Don't care, shut up, play the record!";
    final String FRENCH_SENTENCE_1 = "Devant mon miroir j'ai rêvé d'être une star, j'ai rêvé d'être immortellement belle";
    final String FRENCH_SENTENCE_2 = "Ce soir j'irai voir à travers le miroir, si la vie est éternelle";

    @Test
    public void EnglishTest() {
        StringClass stringclass = new StringClass();
        assertThat(stringclass.echo(ENGLISH_SENTENCE_1)).isEqualTo(ENGLISH_SENTENCE_1);
        assertThat(stringclass.echo(ENGLISH_SENTENCE_2)).isEqualTo(ENGLISH_SENTENCE_2);
    }

    @Test
    public void FrenchTest() {
        StringClass stringclass = new StringClass();
        assertThat(stringclass.echo(FRENCH_SENTENCE_1)).isEqualTo(FRENCH_SENTENCE_1);
        assertThat(stringclass.echo(FRENCH_SENTENCE_2)).isEqualTo(FRENCH_SENTENCE_2);
    }

    @Test
    public void LengthTest() throws UnsupportedEncodingException {
        assertThat(StringClass.getLength(ENGLISH_SENTENCE_1).intValue()).isEqualTo(ENGLISH_SENTENCE_1.getBytes(StandardCharsets.UTF_8).length);
        assertThat(StringClass.getLength(ENGLISH_SENTENCE_2).intValue()).isEqualTo(ENGLISH_SENTENCE_2.getBytes(StandardCharsets.UTF_8).length);
        assertThat(StringClass.getLength(FRENCH_SENTENCE_1).intValue()).isEqualTo(FRENCH_SENTENCE_1.getBytes(StandardCharsets.UTF_8).length);
        assertThat(StringClass.getLength(FRENCH_SENTENCE_2).intValue()).isEqualTo(FRENCH_SENTENCE_2.getBytes(StandardCharsets.UTF_8).length);
    }

    // catches a string passed in Java's modified UTF-8, which encodes an emoji in 6 bytes, and one
    // refused for a replacement character that it really contains
    @Test
    public void EmojiIsPassedAsUtf8Test() {
        final String emoji = "pump \uD83D\uDE00 \uFFFD 1";
        assertThat(new StringClass().echo(emoji)).isEqualTo(emoji);
        assertThat(StringClass.getLength(emoji).intValue()).isEqualTo(emoji.getBytes(StandardCharsets.UTF_8).length);
    }

    // catches a string cut at the NUL, and an unpaired surrogate replaced by another character
    @Test
    public void StringsThatCannotBePassedUnchangedAreRejectedTest() {
        StringClass stringclass = new StringClass();
        for (String value : new String[]{"a\0b", "cut \uD83D", "\uDE00 cut", "\uD83D\uDE00 \uD83D"}) {
            assertThatThrownBy(() -> stringclass.echo(value)).isInstanceOf(IllegalArgumentException.class);
        }
        assertThat(stringclass.echo("next")).isEqualTo("next");
    }
}
