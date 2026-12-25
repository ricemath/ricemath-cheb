package com.ricemath.cheb;

/**
 * The result of {@code minimax} in single precision.
 *
 * @param levelledError the levelled error, a lower bound of the best error
 * @param maxError the largest measured error, an upper bound of the best error
 * @param iterations the number of solves of the reference system
 * @param status 0 when the iteration converged, 1 at the rounding limit
 */
public record MinimaxResultF32(float levelledError, float maxError, long iterations, int status) {
}
