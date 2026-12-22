package com.ricemath.cheb;

/**
 * A closed interval of double values.
 *
 * @param a the lower end; it must be finite and below {@code b}
 * @param b the upper end; it must be finite and above {@code a}
 */
public record Interval(double a, double b) {
    /**
     * Gives the unit interval from -1 to 1.
     *
     * @return the unit interval
     */
    public static Interval unit() {
        return new Interval(-1.0, 1.0);
    }
}
