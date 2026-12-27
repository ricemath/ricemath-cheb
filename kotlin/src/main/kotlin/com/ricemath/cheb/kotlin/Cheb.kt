// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.
@file:JvmName("ChebKotlin")

package com.ricemath.cheb.kotlin

import java.util.function.DoubleUnaryOperator
import com.ricemath.cheb.FloatUnaryOperator

typealias AmplitudePhase = com.ricemath.cheb.AmplitudePhase
typealias AmplitudePhaseF32 = com.ricemath.cheb.AmplitudePhaseF32
typealias ChebException = com.ricemath.cheb.ChebException
typealias ErrorKind = com.ricemath.cheb.ErrorKind
typealias Interval = com.ricemath.cheb.Interval
typealias IntervalF32 = com.ricemath.cheb.IntervalF32
typealias MinimaxResult = com.ricemath.cheb.MinimaxResult
typealias MinimaxResultF32 = com.ricemath.cheb.MinimaxResultF32
typealias UncertainValue = com.ricemath.cheb.UncertainValue
typealias UncertainValueF32 = com.ricemath.cheb.UncertainValueF32

/**
 * Gives the version text of the C library.
 *
 * @return the version
 */
fun version(): String =
    com.ricemath.cheb.Cheb.version()

/**
 * Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun chebyshevPointsFirst(out: DoubleArray) =
    com.ricemath.cheb.Cheb.chebyshevPointsFirst(out)

/**
 * Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function. This is the float form.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun chebyshevPointsFirst(out: FloatArray) =
    com.ricemath.cheb.Cheb.chebyshevPointsFirst(out)

/**
 * Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun chebyshevPointsSecond(out: DoubleArray) =
    com.ricemath.cheb.Cheb.chebyshevPointsSecond(out)

/**
 * Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function. This is the float form.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun chebyshevPointsSecond(out: FloatArray) =
    com.ricemath.cheb.Cheb.chebyshevPointsSecond(out)

/**
 * Tells you the value of a series at one point, when the series lives on the range -1 to 1.
 *
 * @param coeffs the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun evalSeries(coeffs: DoubleArray, x: Double): Double =
    com.ricemath.cheb.Cheb.evalSeries(coeffs, x)

/**
 * Tells you the value of a series at one point, when the series lives on the range -1 to 1. This is the float form.
 *
 * @param coeffs the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun evalSeries(coeffs: FloatArray, x: Float): Float =
    com.ricemath.cheb.Cheb.evalSeries(coeffs, x)

/**
 * Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param t a number of the call
 * @return the result
 */
fun evalSeriesOn(interval: Interval = Interval.unit(), coeffs: DoubleArray, t: Double): Double =
    com.ricemath.cheb.Cheb.evalSeriesOn(interval, coeffs, t)

/**
 * Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param t a number of the call
 * @return the result
 */
fun evalSeriesOn(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, t: Float): Float =
    com.ricemath.cheb.Cheb.evalSeriesOn(interval, coeffs, t)

/**
 * Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
 *
 * @param values the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 */
fun valuesToCoeffs(values: DoubleArray, coeffs: DoubleArray) =
    com.ricemath.cheb.Cheb.valuesToCoeffs(values, coeffs)

/**
 * Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points. This is the float form.
 *
 * @param values the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 */
fun valuesToCoeffs(values: FloatArray, coeffs: FloatArray) =
    com.ricemath.cheb.Cheb.valuesToCoeffs(values, coeffs)

/**
 * Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
 *
 * @param coeffs the input array; the call does not change it
 * @param values the array to fill; it holds the result after the call
 */
fun coeffsToValues(coeffs: DoubleArray, values: DoubleArray) =
    com.ricemath.cheb.Cheb.coeffsToValues(coeffs, values)

/**
 * Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples. This is the float form.
 *
 * @param coeffs the input array; the call does not change it
 * @param values the array to fill; it holds the result after the call
 */
fun coeffsToValues(coeffs: FloatArray, values: FloatArray) =
    com.ricemath.cheb.Cheb.coeffsToValues(coeffs, values)

/**
 * Turns n readings with an uncertainty into the n numbers of a series, each with its standard deviation.
 *
 * @param values the readings; the call does not change them
 * @param stdDev the standard deviation of each reading; the call does not change it
 * @param coeffs the array to fill with the numbers of the series
 * @param coeffsStd the array to fill with the standard deviation of each number
 */
fun valuesToCoeffsU(values: DoubleArray, stdDev: DoubleArray, coeffs: DoubleArray, coeffsStd: DoubleArray) =
    com.ricemath.cheb.Cheb.valuesToCoeffsU(values, stdDev, coeffs, coeffsStd)

/**
 * Turns the numbers of a series, each with an uncertainty, back into readings with their standard deviation.
 *
 * @param coeffs the numbers of the series; the call does not change them
 * @param stdDev the standard deviation of each number; the call does not change it
 * @param values the array to fill with the readings
 * @param valuesStd the array to fill with the standard deviation of each reading
 */
fun coeffsToValuesU(coeffs: DoubleArray, stdDev: DoubleArray, values: DoubleArray, valuesStd: DoubleArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesU(coeffs, stdDev, values, valuesStd)

/**
 * Tells you the value of a series at one point, and the standard deviation of that value, when each number of the series has a standard deviation.
 *
 * @param coeffs the numbers of the series; the call does not change them
 * @param stdDev the standard deviation of each number; the call does not change it
 * @param x the point
 * @return the value and its standard deviation
 */
fun evalSeriesU(coeffs: DoubleArray, stdDev: DoubleArray, x: Double): UncertainValue =
    com.ricemath.cheb.Cheb.evalSeriesU(coeffs, stdDev, x)

/**
 * Turns n readings with an uncertainty into the n numbers of a series, each with its standard deviation. This is the float form.
 *
 * @param values the readings; the call does not change them
 * @param stdDev the standard deviation of each reading; the call does not change it
 * @param coeffs the array to fill with the numbers of the series
 * @param coeffsStd the array to fill with the standard deviation of each number
 */
fun valuesToCoeffsU(values: FloatArray, stdDev: FloatArray, coeffs: FloatArray, coeffsStd: FloatArray) =
    com.ricemath.cheb.Cheb.valuesToCoeffsU(values, stdDev, coeffs, coeffsStd)

/**
 * Turns the numbers of a series, each with an uncertainty, back into readings with their standard deviation. This is the float form.
 *
 * @param coeffs the numbers of the series; the call does not change them
 * @param stdDev the standard deviation of each number; the call does not change it
 * @param values the array to fill with the readings
 * @param valuesStd the array to fill with the standard deviation of each reading
 */
fun coeffsToValuesU(coeffs: FloatArray, stdDev: FloatArray, values: FloatArray, valuesStd: FloatArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesU(coeffs, stdDev, values, valuesStd)

/**
 * Tells you the value of a series at one point, and the standard deviation of that value, when each number of the series has a standard deviation. This is the float form.
 *
 * @param coeffs the numbers of the series; the call does not change them
 * @param stdDev the standard deviation of each number; the call does not change it
 * @param x the point
 * @return the value and its standard deviation
 */
fun evalSeriesU(coeffs: FloatArray, stdDev: FloatArray, x: Float): UncertainValueF32 =
    com.ricemath.cheb.Cheb.evalSeriesU(coeffs, stdDev, x)

/**
 * Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
 *
 * @param values the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 */
fun valuesFirstToCoeffs(values: DoubleArray, coeffs: DoubleArray) =
    com.ricemath.cheb.Cheb.valuesFirstToCoeffs(values, coeffs)

/**
 * Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points. This is the float form.
 *
 * @param values the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 */
fun valuesFirstToCoeffs(values: FloatArray, coeffs: FloatArray) =
    com.ricemath.cheb.Cheb.valuesFirstToCoeffs(values, coeffs)

/**
 * Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
 *
 * @param coeffs the input array; the call does not change it
 * @param values the array to fill; it holds the result after the call
 */
fun coeffsToValuesFirst(coeffs: DoubleArray, values: DoubleArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesFirst(coeffs, values)

/**
 * Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points. This is the float form.
 *
 * @param coeffs the input array; the call does not change it
 * @param values the array to fill; it holds the result after the call
 */
fun coeffsToValuesFirst(coeffs: FloatArray, values: FloatArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesFirst(coeffs, values)

/**
 * Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun barycentricWeightsFirst(out: DoubleArray) =
    com.ricemath.cheb.Cheb.barycentricWeightsFirst(out)

/**
 * Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples. This is the float form.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun barycentricWeightsFirst(out: FloatArray) =
    com.ricemath.cheb.Cheb.barycentricWeightsFirst(out)

/**
 * Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun barycentricWeightsSecond(out: DoubleArray) =
    com.ricemath.cheb.Cheb.barycentricWeightsSecond(out)

/**
 * Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples. This is the float form.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun barycentricWeightsSecond(out: FloatArray) =
    com.ricemath.cheb.Cheb.barycentricWeightsSecond(out)

/**
 * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricEval(values: DoubleArray, x: Double): Double =
    com.ricemath.cheb.Cheb.barycentricEval(values, x)

/**
 * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points. This is the float form.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricEval(values: FloatArray, x: Float): Float =
    com.ricemath.cheb.Cheb.barycentricEval(values, x)

/**
 * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricEvalFirst(values: DoubleArray, x: Double): Double =
    com.ricemath.cheb.Cheb.barycentricEvalFirst(values, x)

/**
 * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points. This is the float form.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricEvalFirst(values: FloatArray, x: Float): Float =
    com.ricemath.cheb.Cheb.barycentricEvalFirst(values, x)

/**
 * Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun derivative(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray) =
    com.ricemath.cheb.Cheb.derivative(interval, coeffs, out)

/**
 * Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun derivative(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray) =
    com.ricemath.cheb.Cheb.derivative(interval, coeffs, out)

/**
 * Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun integral(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray) =
    com.ricemath.cheb.Cheb.integral(interval, coeffs, out)

/**
 * Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun integral(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray) =
    com.ricemath.cheb.Cheb.integral(interval, coeffs, out)

/**
 * Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @return the result
 */
fun definiteIntegral(interval: Interval = Interval.unit(), coeffs: DoubleArray): Double =
    com.ricemath.cheb.Cheb.definiteIntegral(interval, coeffs)

/**
 * Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @return the result
 */
fun definiteIntegral(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray): Float =
    com.ricemath.cheb.Cheb.definiteIntegral(interval, coeffs)

/**
 * Adds two series. Use it when you add two curves that live on the same interval.
 *
 * @param a the input array; the call does not change it
 * @param b the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesAdd(a: DoubleArray, b: DoubleArray, out: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesAdd(a, b, out)

/**
 * Adds two series. Use it when you add two curves that live on the same interval. This is the float form.
 *
 * @param a the input array; the call does not change it
 * @param b the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesAdd(a: FloatArray, b: FloatArray, out: FloatArray) =
    com.ricemath.cheb.Cheb.seriesAdd(a, b, out)

/**
 * Multiplies two series. Use it when you multiply two curves that live on the same interval.
 *
 * @param a the input array; the call does not change it
 * @param b the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesMultiply(a: DoubleArray, b: DoubleArray, out: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesMultiply(a, b, out)

/**
 * Multiplies two series. Use it when you multiply two curves that live on the same interval. This is the float form.
 *
 * @param a the input array; the call does not change it
 * @param b the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesMultiply(a: FloatArray, b: FloatArray, out: FloatArray) =
    com.ricemath.cheb.Cheb.seriesMultiply(a, b, out)

/**
 * Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
 *
 * @param h the array to fill; it holds the result after the call
 * @param n the size or order
 * @param re the array to fill; it holds the result after the call
 * @param im the array to fill; it holds the result after the call
 */
fun hessenbergEigenvalues(h: DoubleArray, n: Long, re: DoubleArray, im: DoubleArray) =
    com.ricemath.cheb.Cheb.hessenbergEigenvalues(h, n, re, im)

/**
 * Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table. This is the float form.
 *
 * @param h the array to fill; it holds the result after the call
 * @param n the size or order
 * @param re the array to fill; it holds the result after the call
 * @param im the array to fill; it holds the result after the call
 */
fun hessenbergEigenvalues(h: FloatArray, n: Long, re: FloatArray, im: FloatArray) =
    com.ricemath.cheb.Cheb.hessenbergEigenvalues(h, n, re, im)

/**
 * Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 * @return the value of count
 */
fun roots(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray, work: DoubleArray): Int =
    com.ricemath.cheb.Cheb.roots(interval, coeffs, out, work)

/**
 * Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 * @return the value of count
 */
fun roots(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray, work: FloatArray): Int =
    com.ricemath.cheb.Cheb.roots(interval, coeffs, out, work)

/**
 * Calls the C routine `rm_cheb_barycentric_derivative`.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricDerivative(values: DoubleArray, x: Double): Double =
    com.ricemath.cheb.Cheb.barycentricDerivative(values, x)

/**
 * Calls the C routine `rm_cheb_barycentric_derivative_f32`. This is the float form.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricDerivative(values: FloatArray, x: Float): Float =
    com.ricemath.cheb.Cheb.barycentricDerivative(values, x)

/**
 * Calls the C routine `rm_cheb_barycentric_derivative_first`.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricDerivativeFirst(values: DoubleArray, x: Double): Double =
    com.ricemath.cheb.Cheb.barycentricDerivativeFirst(values, x)

/**
 * Calls the C routine `rm_cheb_barycentric_derivative_first_f32`. This is the float form.
 *
 * @param values the input array; the call does not change it
 * @param x a number of the call
 * @return the result
 */
fun barycentricDerivativeFirst(values: FloatArray, x: Float): Float =
    com.ricemath.cheb.Cheb.barycentricDerivativeFirst(values, x)

/**
 * Calls the C routine `rm_cheb_series_extrema`.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesExtrema(interval: Interval = Interval.unit(), coeffs: DoubleArray, out: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesExtrema(interval, coeffs, out, work)

/**
 * Calls the C routine `rm_cheb_series_extrema_f32`. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesExtrema(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, out: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.seriesExtrema(interval, coeffs, out, work)

/**
 * Calls the C routine `rm_cheb_series_quotient`.
 *
 * @param a the input array; the call does not change it
 * @param b the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesQuotient(a: DoubleArray, b: DoubleArray, coeffs: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesQuotient(a, b, coeffs, work)

/**
 * Calls the C routine `rm_cheb_series_quotient_f32`. This is the float form.
 *
 * @param a the input array; the call does not change it
 * @param b the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesQuotient(a: FloatArray, b: FloatArray, coeffs: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.seriesQuotient(a, b, coeffs, work)

/**
 * Calls the C routine `rm_cheb_series_compose`.
 *
 * @param f the input array; the call does not change it
 * @param g the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesCompose(f: DoubleArray, g: DoubleArray, coeffs: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesCompose(f, g, coeffs, work)

/**
 * Calls the C routine `rm_cheb_series_compose_f32`. This is the float form.
 *
 * @param f the input array; the call does not change it
 * @param g the input array; the call does not change it
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesCompose(f: FloatArray, g: FloatArray, coeffs: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.seriesCompose(f, g, coeffs, work)

/**
 * Calls the C routine `rm_cheb_series_multiply_x`.
 *
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesMultiplyX(coeffs: DoubleArray, out: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesMultiplyX(coeffs, out)

/**
 * Calls the C routine `rm_cheb_series_multiply_x_f32`. This is the float form.
 *
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesMultiplyX(coeffs: FloatArray, out: FloatArray) =
    com.ricemath.cheb.Cheb.seriesMultiplyX(coeffs, out)

/**
 * Calls the C routine `rm_cheb_series_from_monomial`.
 *
 * @param a the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesFromMonomial(a: DoubleArray, out: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesFromMonomial(a, out)

/**
 * Calls the C routine `rm_cheb_series_from_monomial_f32`. This is the float form.
 *
 * @param a the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 */
fun seriesFromMonomial(a: FloatArray, out: FloatArray) =
    com.ricemath.cheb.Cheb.seriesFromMonomial(a, out)

/**
 * Calls the C routine `rm_cheb_series_to_monomial`.
 *
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesToMonomial(coeffs: DoubleArray, out: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.seriesToMonomial(coeffs, out, work)

/**
 * Calls the C routine `rm_cheb_series_to_monomial_f32`. This is the float form.
 *
 * @param coeffs the input array; the call does not change it
 * @param out the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun seriesToMonomial(coeffs: FloatArray, out: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.seriesToMonomial(coeffs, out, work)

/**
 * Calls the C routine `rm_cheb_derivative_at`.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param t a number of the call
 * @return the result
 */
fun derivativeAt(interval: Interval = Interval.unit(), coeffs: DoubleArray, t: Double): Double =
    com.ricemath.cheb.Cheb.derivativeAt(interval, coeffs, t)

/**
 * Calls the C routine `rm_cheb_derivative_at_f32`. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param t a number of the call
 * @return the result
 */
fun derivativeAt(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, t: Float): Float =
    com.ricemath.cheb.Cheb.derivativeAt(interval, coeffs, t)

/**
 * Calls the C routine `rm_cheb_derivative_n`.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param m the size or order
 * @param out the array to fill; it holds the result after the call
 */
fun derivativeN(interval: Interval = Interval.unit(), coeffs: DoubleArray, m: Long, out: DoubleArray) =
    com.ricemath.cheb.Cheb.derivativeN(interval, coeffs, m, out)

/**
 * Calls the C routine `rm_cheb_derivative_n_f32`. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param m the size or order
 * @param out the array to fill; it holds the result after the call
 */
fun derivativeN(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, m: Long, out: FloatArray) =
    com.ricemath.cheb.Cheb.derivativeN(interval, coeffs, m, out)

/**
 * Calls the C routine `rm_cheb_integral_between`.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param u a number of the call
 * @param v a number of the call
 * @return the result
 */
fun integralBetween(interval: Interval = Interval.unit(), coeffs: DoubleArray, u: Double, v: Double): Double =
    com.ricemath.cheb.Cheb.integralBetween(interval, coeffs, u, v)

/**
 * Calls the C routine `rm_cheb_integral_between_f32`. This is the float form.
 *
 * @param interval the interval of the series
 * @param coeffs the input array; the call does not change it
 * @param u a number of the call
 * @param v a number of the call
 * @return the result
 */
fun integralBetween(interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, u: Float, v: Float): Float =
    com.ricemath.cheb.Cheb.integralBetween(interval, coeffs, u, v)

/**
 * Calls the C routine `rm_cheb_clenshaw_curtis_weights`.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun clenshawCurtisWeights(out: DoubleArray) =
    com.ricemath.cheb.Cheb.clenshawCurtisWeights(out)

/**
 * Calls the C routine `rm_cheb_clenshaw_curtis_weights_f32`. This is the float form.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun clenshawCurtisWeights(out: FloatArray) =
    com.ricemath.cheb.Cheb.clenshawCurtisWeights(out)

/**
 * Calls the C routine `rm_cheb_fejer_weights`.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun fejerWeights(out: DoubleArray) =
    com.ricemath.cheb.Cheb.fejerWeights(out)

/**
 * Calls the C routine `rm_cheb_fejer_weights_f32`. This is the float form.
 *
 * @param out the array to fill; it holds the result after the call
 */
fun fejerWeights(out: FloatArray) =
    com.ricemath.cheb.Cheb.fejerWeights(out)

/**
 * Builds a series from a function that you can call. Use it when you know how many terms you want.
 *
 * @param f the function to sample; an exception that it throws stops the call and is thrown again
 * @param interval the interval of the series
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun fromFn(f: (Double) -> Double, interval: Interval = Interval.unit(), coeffs: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.fromFn(DoubleUnaryOperator { f(it) }, interval, coeffs, work)

/**
 * Builds a series from a function that you can call. Use it when you know how many terms you want. This is the float form.
 *
 * @param f the function to sample; an exception that it throws stops the call and is thrown again
 * @param interval the interval of the series
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 */
fun fromFn(f: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), coeffs: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.fromFn(FloatUnaryOperator { f(it) }, interval, coeffs, work)

/**
 * Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
 *
 * @param f the function to sample; an exception that it throws stops the call and is thrown again
 * @param interval the interval of the series
 * @param tol a number of the call
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 * @return the value of len
 */
fun fromFnAdaptive(f: (Double) -> Double, interval: Interval = Interval.unit(), tol: Double, coeffs: DoubleArray, work: DoubleArray): Int =
    com.ricemath.cheb.Cheb.fromFnAdaptive(DoubleUnaryOperator { f(it) }, interval, tol, coeffs, work)

/**
 * Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs. This is the float form.
 *
 * @param f the function to sample; an exception that it throws stops the call and is thrown again
 * @param interval the interval of the series
 * @param tol a number of the call
 * @param coeffs the array to fill; it holds the result after the call
 * @param work the array to fill; it holds the result after the call
 * @return the value of len
 */
fun fromFnAdaptive(f: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), tol: Float, coeffs: FloatArray, work: FloatArray): Int =
    com.ricemath.cheb.Cheb.fromFnAdaptive(FloatUnaryOperator { f(it) }, interval, tol, coeffs, work)

/**
 * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method).
 *
 * @param f the function to approximate; an exception that it throws stops the call and is thrown again
 * @param interval the interval `[a, b]`
 * @param tol stop when the largest error is within this fraction of the levelled error; above 0
 * @param maxIter the most exchange steps, 1 or more
 * @param coeffs the array to fill, `degree + 1` Chebyshev coefficients, the degree being 0 to 50
 * @param work the work array, at least `minimaxWorkLen(degree)` values
 * @return the errors, the number of solves and the stop reason
 */
fun minimax(f: (Double) -> Double, interval: Interval = Interval.unit(), tol: Double, maxIter: Long, coeffs: DoubleArray, work: DoubleArray): MinimaxResult =
    com.ricemath.cheb.Cheb.minimax(DoubleUnaryOperator { f(it) }, interval, tol, maxIter, coeffs, work)

/**
 * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method). This is the float form.
 *
 * @param f the function to approximate; an exception that it throws stops the call and is thrown again
 * @param interval the interval `[a, b]`
 * @param tol stop when the largest error is within this fraction of the levelled error; above 0
 * @param maxIter the most exchange steps, 1 or more
 * @param coeffs the array to fill, `degree + 1` Chebyshev coefficients, the degree being 0 to 50
 * @param work the work array, at least `minimaxWorkLen(degree)` values
 * @return the errors, the number of solves and the stop reason
 */
fun minimax(f: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), tol: Float, maxIter: Long, coeffs: FloatArray, work: FloatArray): MinimaxResultF32 =
    com.ricemath.cheb.Cheb.minimax(FloatUnaryOperator { f(it) }, interval, tol, maxIter, coeffs, work)

/**
 * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method), weighted: it minimises the largest value of `w(t) (p(t) - f(t))`.
 *
 * @param f the function to approximate; an exception that it throws stops the call and is thrown again
 * @param w the weight; an exception that it throws stops the call and is thrown again; it must return a finite number above 0
 * @param interval the interval `[a, b]`
 * @param tol stop when the largest error is within this fraction of the levelled error; above 0
 * @param maxIter the most exchange steps, 1 or more
 * @param coeffs the array to fill, `degree + 1` Chebyshev coefficients, the degree being 0 to 50
 * @param work the work array, at least `minimaxWorkLen(degree)` values
 * @return the errors, the number of solves and the stop reason
 */
fun minimaxWeighted(f: (Double) -> Double, w: (Double) -> Double, interval: Interval = Interval.unit(), tol: Double, maxIter: Long, coeffs: DoubleArray, work: DoubleArray): MinimaxResult =
    com.ricemath.cheb.Cheb.minimaxWeighted(DoubleUnaryOperator { f(it) }, DoubleUnaryOperator { w(it) }, interval, tol, maxIter, coeffs, work)

/**
 * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method), weighted: it minimises the largest value of `w(t) (p(t) - f(t))`. This is the float form.
 *
 * @param f the function to approximate; an exception that it throws stops the call and is thrown again
 * @param w the weight; an exception that it throws stops the call and is thrown again; it must return a finite number above 0
 * @param interval the interval `[a, b]`
 * @param tol stop when the largest error is within this fraction of the levelled error; above 0
 * @param maxIter the most exchange steps, 1 or more
 * @param coeffs the array to fill, `degree + 1` Chebyshev coefficients, the degree being 0 to 50
 * @param work the work array, at least `minimaxWorkLen(degree)` values
 * @return the errors, the number of solves and the stop reason
 */
fun minimaxWeighted(f: (Float) -> Float, w: (Float) -> Float, interval: IntervalF32 = IntervalF32.unit(), tol: Float, maxIter: Long, coeffs: FloatArray, work: FloatArray): MinimaxResultF32 =
    com.ricemath.cheb.Cheb.minimaxWeighted(FloatUnaryOperator { f(it) }, FloatUnaryOperator { w(it) }, interval, tol, maxIter, coeffs, work)

/**
 * Gives the length of the work array that `minimax` needs: `7 (degree + 2) + 2`.
 *
 * @param degree the degree of the polynomial, 0 to 50
 * @return the number of values
 */
fun minimaxWorkLen(degree: Long): Int =
    com.ricemath.cheb.Cheb.minimaxWorkLen(degree)

/**
 * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesToCoeffs`. The readings come from the second-kind points.
 *
 * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param coeffs the array to fill, with the same length as values; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of values
 */
fun valuesToCoeffsFast(values: DoubleArray, coeffs: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.valuesToCoeffsFast(values, coeffs, work)

/**
 * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesToCoeffs`. The readings come from the second-kind points. This is the float form.
 *
 * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param coeffs the array to fill, with the same length as values; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of values
 */
fun valuesToCoeffsFast(values: FloatArray, coeffs: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.valuesToCoeffsFast(values, coeffs, work)

/**
 * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesFirstToCoeffs`. The readings come from the first-kind points.
 *
 * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param coeffs the array to fill, with the same length as values; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of values
 */
fun valuesFirstToCoeffsFast(values: DoubleArray, coeffs: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.valuesFirstToCoeffsFast(values, coeffs, work)

/**
 * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of `valuesFirstToCoeffs`. The readings come from the first-kind points. This is the float form.
 *
 * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param coeffs the array to fill, with the same length as values; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of values
 */
fun valuesFirstToCoeffsFast(values: FloatArray, coeffs: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.valuesFirstToCoeffsFast(values, coeffs, work)

/**
 * Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of `coeffsToValues`.
 *
 * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param values the array to fill, with the same length as coeffs; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of coeffs
 */
fun coeffsToValuesFast(coeffs: DoubleArray, values: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesFast(coeffs, values, work)

/**
 * Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of `coeffsToValues`. This is the float form.
 *
 * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param values the array to fill, with the same length as coeffs; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of coeffs
 */
fun coeffsToValuesFast(coeffs: FloatArray, values: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesFast(coeffs, values, work)

/**
 * Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of `coeffsToValuesFirst`.
 *
 * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param values the array to fill, with the same length as coeffs; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of coeffs
 */
fun coeffsToValuesFirstFast(coeffs: DoubleArray, values: DoubleArray, work: DoubleArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesFirstFast(coeffs, values, work)

/**
 * Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of `coeffsToValuesFirst`. This is the float form.
 *
 * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
 * @param values the array to fill, with the same length as coeffs; it holds the result after the call
 * @param work the work array, at least `fastWorkLen(n)` numbers, where n is the length of coeffs
 */
fun coeffsToValuesFirstFast(coeffs: FloatArray, values: FloatArray, work: FloatArray) =
    com.ricemath.cheb.Cheb.coeffsToValuesFirstFast(coeffs, values, work)

/**
 * Tells you how long the work array of the fast transforms must be.
 *
 * @param n the length of the input, 1 to 16777216
 * @return the number of work values
 */
fun fastWorkLen(n: Long): Int =
    com.ricemath.cheb.Cheb.fastWorkLen(n)

/**
 * Turns a real and an imaginary part, each with a standard deviation, into the size and the angle of the complex number.
 *
 * @param re the real part, finite
 * @param reStd the standard deviation of `re`, finite and not negative
 * @param im the imaginary part, finite
 * @param imStd the standard deviation of `im`, finite and not negative
 * @return the amplitude, the phase in radians and their standard deviations
 */
fun amplitudePhase(re: Double, reStd: Double, im: Double, imStd: Double): AmplitudePhase =
    com.ricemath.cheb.Cheb.amplitudePhase(re, reStd, im, imStd)

/**
 * Turns a real and an imaginary part, each with a standard deviation, into the size and the angle of the complex number. This is the float form.
 *
 * @param re the real part, finite
 * @param reStd the standard deviation of `re`, finite and not negative
 * @param im the imaginary part, finite
 * @param imStd the standard deviation of `im`, finite and not negative
 * @return the amplitude, the phase in radians and their standard deviations
 */
fun amplitudePhase(re: Float, reStd: Float, im: Float, imStd: Float): AmplitudePhaseF32 =
    com.ricemath.cheb.Cheb.amplitudePhase(re, reStd, im, imStd)
