package com.ricemath.cheb;

/**
 * The result of {@code amplitudePhase}: the size and the angle of a complex number, with their standard deviations. This is the float form.
 *
 * @param amplitude the size of the number, in the unit of the input
 * @param amplitudeStd the standard deviation of the amplitude
 * @param phase the angle in radians, from -pi to pi
 * @param phaseStd the standard deviation of the phase, in radians
 */
public record AmplitudePhaseF32(float amplitude, float amplitudeStd, float phase, float phaseStd) {
}
