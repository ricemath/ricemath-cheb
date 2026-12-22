package com.ricemath.cheb;

/**
 * A closed interval of float values.
 *
 * @param a the lower end; it must be finite and below {@code b}
 * @param b the upper end; it must be finite and above {@code a}
 */
public record IntervalF32(float a, float b) {
    /**
     * Gives the unit interval from -1 to 1.
     *
     * @return the unit interval
     */
    public static IntervalF32 unit() {
        return new IntervalF32(-1.0f, 1.0f);
    }
}
