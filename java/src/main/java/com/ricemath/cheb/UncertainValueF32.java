package com.ricemath.cheb;

/**
 * A value with its standard deviation.
 *
 * @param value the value
 * @param stdDev the standard deviation of the value
 */
public record UncertainValueF32(float value, float stdDev) {
}
