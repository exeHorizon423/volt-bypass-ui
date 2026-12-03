package dev.volt.voice.core;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import org.junit.jupiter.api.Test;

class GainTest {
    @Test
    void closeIsFull() {
        assertEquals(255, Gain.forDistance(0, 48));
    }

    @Test
    void edgeOfRangeIsAtLeastEight() {
        assertEquals(8, Gain.forDistance(48, 48));
        assertEquals(8, Gain.forDistance(47.99, 48));
    }

    @Test
    void curveMatchesFormula() {
        // half range: 255 * 0.5^1.5 = 90.15 -> 90
        assertEquals(90, Gain.forDistance(24, 48));
        // quarter range: 255 * 0.75^1.5 = 165.6 -> 165
        assertEquals(165, Gain.forDistance(12, 48));
    }

    @Test
    void neverDecreasesCloser() {
        int prev = 256;
        for (double d = 0; d <= 48; d += 0.5) {
            int g = Gain.forDistance(d, 48);
            assertTrue(g <= prev, "gain must not grow with distance");
            assertTrue(g >= 8 && g <= 255);
            prev = g;
        }
    }
}
