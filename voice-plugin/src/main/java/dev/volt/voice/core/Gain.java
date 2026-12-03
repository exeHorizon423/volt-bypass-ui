package dev.volt.voice.core;

public final class Gain {
    private Gain() {}

    public static final int MIN_IN_RANGE = 8;

    /**
     * {@code 255 * (1 - dist/range)^1.5}, truncated, at least 8 for anyone in range,
     * at most 255. The caller decides who is in range ({@code dist <= range}).
     */
    public static int forDistance(double dist, double range) {
        if (range <= 0 || Double.isNaN(dist)) {
            return MIN_IN_RANGE;
        }
        double t = 1.0 - dist / range;
        if (t <= 0) {
            return MIN_IN_RANGE;
        }
        int g = (int) Math.floor(255.0 * Math.pow(t, 1.5));
        return Math.max(MIN_IN_RANGE, Math.min(255, g));
    }
}
