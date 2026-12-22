package com.ricemath.cheb;

/** A function from float to float, for the float form of the routines that take a function. */
@FunctionalInterface
public interface FloatUnaryOperator {
    /**
     * Gives the value of the function.
     *
     * @param t the point
     * @return the value at {@code t}
     */
    float applyAsFloat(float t);
}
