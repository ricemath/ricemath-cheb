package com.ricemath.cheb;

import java.lang.foreign.MemorySegment;
import java.util.function.DoubleUnaryOperator;

/**
 * Chebyshev series routines. Each method has a double form and a float form. A method throws
 * {@link ChebException} when the C library rejects the input. Each call uses its own memory and
 * keeps nothing after it, so the methods are safe to call from more than one thread.
 */
@SuppressWarnings("restricted")
public final class Cheb {
    private Cheb() {
    }

    /**
     * Gives the version text of the C library.
     *
     * @return the version
     */
    public static String version() {
        try {
            MemorySegment fn = Native.lookup().find("rm_cheb_version")
                    .orElseThrow(() -> new UnsatisfiedLinkError("Symbol not found: rm_cheb_version"));
            MemorySegment p = (MemorySegment) java.lang.foreign.Linker.nativeLinker().downcallHandle(fn,
                    java.lang.foreign.FunctionDescriptor.of(java.lang.foreign.ValueLayout.ADDRESS)).invokeWithArguments();
            return p.reinterpret(256).getString(0);
        } catch (RuntimeException | Error e) {
            throw e;
        } catch (Throwable e) {
            throw new IllegalStateException(e);
        }
    }

    /**
     * Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void chebyshevPointsFirst(double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_chebyshev_points_first", fr.sliceMut(out));
        }
    }

    /**
     * Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function. This is the float form.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void chebyshevPointsFirst(float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_chebyshev_points_first_f32", fr.sliceMut(out));
        }
    }

    /**
     * Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void chebyshevPointsSecond(double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_chebyshev_points_second", fr.sliceMut(out));
        }
    }

    /**
     * Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function. This is the float form.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void chebyshevPointsSecond(float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_chebyshev_points_second_f32", fr.sliceMut(out));
        }
    }

    /**
     * Tells you the value of a series at one point, when the series lives on the range -1 to 1.
     *
     * @param coeffs the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double evalSeries(double[] coeffs, double x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_eval_series", fr.slice(coeffs), fr.value(x), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Tells you the value of a series at one point, when the series lives on the range -1 to 1. This is the float form.
     *
     * @param coeffs the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float evalSeries(float[] coeffs, float x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_eval_series_f32", fr.slice(coeffs), fr.value(x), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param t a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double evalSeriesOn(Interval interval, double[] coeffs, double t) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_eval_series_on", fr.interval(interval), fr.slice(coeffs), fr.value(t), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param t a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float evalSeriesOn(IntervalF32 interval, float[] coeffs, float t) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_eval_series_on_f32", fr.interval(interval), fr.slice(coeffs), fr.value(t), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
     *
     * @param values the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void valuesToCoeffs(double[] values, double[] coeffs) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_to_coeffs", fr.slice(values), fr.sliceMut(coeffs));
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points. This is the float form.
     *
     * @param values the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void valuesToCoeffs(float[] values, float[] coeffs) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_to_coeffs_f32", fr.slice(values), fr.sliceMut(coeffs));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
     *
     * @param coeffs the input array; the call does not change it
     * @param values the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValues(double[] coeffs, double[] values) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values", fr.slice(coeffs), fr.sliceMut(values));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples. This is the float form.
     *
     * @param coeffs the input array; the call does not change it
     * @param values the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValues(float[] coeffs, float[] values) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_f32", fr.slice(coeffs), fr.sliceMut(values));
        }
    }

    /**
     * Turns n readings with an uncertainty into the n numbers of a series, each with its standard deviation.
     *
     * @param values the readings; the call does not change them
     * @param stdDev the standard deviation of each reading; the call does not change it
     * @param coeffs the array to fill with the numbers of the series
     * @param coeffsStd the array to fill with the standard deviation of each number
     * @throws ChebException when the library rejects the input
     */
    public static void valuesToCoeffsU(double[] values, double[] stdDev, double[] coeffs, double[] coeffsStd) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_to_coeffs_u", fr.slice(values), fr.slice(stdDev), fr.sliceMut(coeffs),
                    fr.sliceMut(coeffsStd));
        }
    }

    /**
     * Turns the numbers of a series, each with an uncertainty, back into readings with their standard deviation.
     *
     * @param coeffs the numbers of the series; the call does not change them
     * @param stdDev the standard deviation of each number; the call does not change it
     * @param values the array to fill with the readings
     * @param valuesStd the array to fill with the standard deviation of each reading
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesU(double[] coeffs, double[] stdDev, double[] values, double[] valuesStd) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_u", fr.slice(coeffs), fr.slice(stdDev), fr.sliceMut(values),
                    fr.sliceMut(valuesStd));
        }
    }

    /**
     * Tells you the value of a series at one point, and the standard deviation of that value, when each number of the series has a standard deviation.
     *
     * @param coeffs the numbers of the series; the call does not change them
     * @param stdDev the standard deviation of each number; the call does not change it
     * @param x the point
     * @return the value and its standard deviation
     * @throws ChebException when the library rejects the input
     */
    public static UncertainValue evalSeriesU(double[] coeffs, double[] stdDev, double x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            Frame.Arg s = fr.outDouble();
            fr.call("rm_cheb_eval_series_u", fr.slice(coeffs), fr.slice(stdDev), fr.value(x), o, s);
            return new UncertainValue(fr.readDouble(o), fr.readDouble(s));
        }
    }

    /**
     * Turns n readings with an uncertainty into the n numbers of a series, each with its standard deviation. This is the float form.
     *
     * @param values the readings; the call does not change them
     * @param stdDev the standard deviation of each reading; the call does not change it
     * @param coeffs the array to fill with the numbers of the series
     * @param coeffsStd the array to fill with the standard deviation of each number
     * @throws ChebException when the library rejects the input
     */
    public static void valuesToCoeffsU(float[] values, float[] stdDev, float[] coeffs, float[] coeffsStd) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_to_coeffs_u_f32", fr.slice(values), fr.slice(stdDev), fr.sliceMut(coeffs),
                    fr.sliceMut(coeffsStd));
        }
    }

    /**
     * Turns the numbers of a series, each with an uncertainty, back into readings with their standard deviation. This is the float form.
     *
     * @param coeffs the numbers of the series; the call does not change them
     * @param stdDev the standard deviation of each number; the call does not change it
     * @param values the array to fill with the readings
     * @param valuesStd the array to fill with the standard deviation of each reading
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesU(float[] coeffs, float[] stdDev, float[] values, float[] valuesStd) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_u_f32", fr.slice(coeffs), fr.slice(stdDev), fr.sliceMut(values),
                    fr.sliceMut(valuesStd));
        }
    }

    /**
     * Tells you the value of a series at one point, and the standard deviation of that value, when each number of the series has a standard deviation. This is the float form.
     *
     * @param coeffs the numbers of the series; the call does not change them
     * @param stdDev the standard deviation of each number; the call does not change it
     * @param x the point
     * @return the value and its standard deviation
     * @throws ChebException when the library rejects the input
     */
    public static UncertainValueF32 evalSeriesU(float[] coeffs, float[] stdDev, float x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            Frame.Arg s = fr.outFloat();
            fr.call("rm_cheb_eval_series_u_f32", fr.slice(coeffs), fr.slice(stdDev), fr.value(x), o, s);
            return new UncertainValueF32(fr.readFloat(o), fr.readFloat(s));
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
     *
     * @param values the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void valuesFirstToCoeffs(double[] values, double[] coeffs) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_first_to_coeffs", fr.slice(values), fr.sliceMut(coeffs));
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points. This is the float form.
     *
     * @param values the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void valuesFirstToCoeffs(float[] values, float[] coeffs) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_first_to_coeffs_f32", fr.slice(values), fr.sliceMut(coeffs));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
     *
     * @param coeffs the input array; the call does not change it
     * @param values the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesFirst(double[] coeffs, double[] values) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_first", fr.slice(coeffs), fr.sliceMut(values));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points. This is the float form.
     *
     * @param coeffs the input array; the call does not change it
     * @param values the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesFirst(float[] coeffs, float[] values) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_first_f32", fr.slice(coeffs), fr.sliceMut(values));
        }
    }

    /**
     * Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void barycentricWeightsFirst(double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_barycentric_weights_first", fr.sliceMut(out));
        }
    }

    /**
     * Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples. This is the float form.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void barycentricWeightsFirst(float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_barycentric_weights_first_f32", fr.sliceMut(out));
        }
    }

    /**
     * Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void barycentricWeightsSecond(double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_barycentric_weights_second", fr.sliceMut(out));
        }
    }

    /**
     * Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples. This is the float form.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void barycentricWeightsSecond(float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_barycentric_weights_second_f32", fr.sliceMut(out));
        }
    }

    /**
     * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double barycentricEval(double[] values, double x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_barycentric_eval", fr.slice(values), fr.value(x), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points. This is the float form.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float barycentricEval(float[] values, float x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_barycentric_eval_f32", fr.slice(values), fr.value(x), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double barycentricEvalFirst(double[] values, double x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_barycentric_eval_first", fr.slice(values), fr.value(x), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points. This is the float form.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float barycentricEvalFirst(float[] values, float x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_barycentric_eval_first_f32", fr.slice(values), fr.value(x), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void derivative(Interval interval, double[] coeffs, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_derivative", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out));
        }
    }

    /**
     * Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void derivative(IntervalF32 interval, float[] coeffs, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_derivative_f32", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out));
        }
    }

    /**
     * Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void integral(Interval interval, double[] coeffs, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_integral", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out));
        }
    }

    /**
     * Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void integral(IntervalF32 interval, float[] coeffs, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_integral_f32", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out));
        }
    }

    /**
     * Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double definiteIntegral(Interval interval, double[] coeffs) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_definite_integral", fr.interval(interval), fr.slice(coeffs), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float definiteIntegral(IntervalF32 interval, float[] coeffs) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_definite_integral_f32", fr.interval(interval), fr.slice(coeffs), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Adds two series. Use it when you add two curves that live on the same interval.
     *
     * @param a the input array; the call does not change it
     * @param b the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesAdd(double[] a, double[] b, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_add", fr.slice(a), fr.slice(b), fr.sliceMut(out));
        }
    }

    /**
     * Adds two series. Use it when you add two curves that live on the same interval. This is the float form.
     *
     * @param a the input array; the call does not change it
     * @param b the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesAdd(float[] a, float[] b, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_add_f32", fr.slice(a), fr.slice(b), fr.sliceMut(out));
        }
    }

    /**
     * Multiplies two series. Use it when you multiply two curves that live on the same interval.
     *
     * @param a the input array; the call does not change it
     * @param b the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesMultiply(double[] a, double[] b, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_multiply", fr.slice(a), fr.slice(b), fr.sliceMut(out));
        }
    }

    /**
     * Multiplies two series. Use it when you multiply two curves that live on the same interval. This is the float form.
     *
     * @param a the input array; the call does not change it
     * @param b the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesMultiply(float[] a, float[] b, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_multiply_f32", fr.slice(a), fr.slice(b), fr.sliceMut(out));
        }
    }

    /**
     * Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
     *
     * @param h the array to fill; it holds the result after the call
     * @param n the size or order
     * @param re the array to fill; it holds the result after the call
     * @param im the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void hessenbergEigenvalues(double[] h, long n, double[] re, double[] im) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_hessenberg_eigenvalues", fr.sliceMut(h), fr.size(n), fr.sliceMut(re), fr.sliceMut(im));
        }
    }

    /**
     * Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table. This is the float form.
     *
     * @param h the array to fill; it holds the result after the call
     * @param n the size or order
     * @param re the array to fill; it holds the result after the call
     * @param im the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void hessenbergEigenvalues(float[] h, long n, float[] re, float[] im) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_hessenberg_eigenvalues_f32", fr.sliceMut(h), fr.size(n), fr.sliceMut(re), fr.sliceMut(im));
        }
    }

    /**
     * Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @return the value of count
     * @throws ChebException when the library rejects the input
     */
    public static int roots(Interval interval, double[] coeffs, double[] out, double[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outSize();
            fr.call("rm_cheb_roots", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out), fr.sliceMut(work), o);
            return fr.readSize(o);
        }
    }

    /**
     * Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @return the value of count
     * @throws ChebException when the library rejects the input
     */
    public static int roots(IntervalF32 interval, float[] coeffs, float[] out, float[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outSize();
            fr.call("rm_cheb_roots_f32", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out), fr.sliceMut(work), o);
            return fr.readSize(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_barycentric_derivative}.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double barycentricDerivative(double[] values, double x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_barycentric_derivative", fr.slice(values), fr.value(x), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_barycentric_derivative_f32}. This is the float form.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float barycentricDerivative(float[] values, float x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_barycentric_derivative_f32", fr.slice(values), fr.value(x), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_barycentric_derivative_first}.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double barycentricDerivativeFirst(double[] values, double x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_barycentric_derivative_first", fr.slice(values), fr.value(x), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_barycentric_derivative_first_f32}. This is the float form.
     *
     * @param values the input array; the call does not change it
     * @param x a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float barycentricDerivativeFirst(float[] values, float x) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_barycentric_derivative_first_f32", fr.slice(values), fr.value(x), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_extrema}.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesExtrema(Interval interval, double[] coeffs, double[] out, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_extrema", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_extrema_f32}. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesExtrema(IntervalF32 interval, float[] coeffs, float[] out, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_extrema_f32", fr.interval(interval), fr.slice(coeffs), fr.sliceMut(out), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_quotient}.
     *
     * @param a the input array; the call does not change it
     * @param b the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesQuotient(double[] a, double[] b, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_quotient", fr.slice(a), fr.slice(b), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_quotient_f32}. This is the float form.
     *
     * @param a the input array; the call does not change it
     * @param b the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesQuotient(float[] a, float[] b, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_quotient_f32", fr.slice(a), fr.slice(b), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_compose}.
     *
     * @param f the input array; the call does not change it
     * @param g the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesCompose(double[] f, double[] g, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_compose", fr.slice(f), fr.slice(g), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_compose_f32}. This is the float form.
     *
     * @param f the input array; the call does not change it
     * @param g the input array; the call does not change it
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesCompose(float[] f, float[] g, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_compose_f32", fr.slice(f), fr.slice(g), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_multiply_x}.
     *
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesMultiplyX(double[] coeffs, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_multiply_x", fr.slice(coeffs), fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_multiply_x_f32}. This is the float form.
     *
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesMultiplyX(float[] coeffs, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_multiply_x_f32", fr.slice(coeffs), fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_from_monomial}.
     *
     * @param a the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesFromMonomial(double[] a, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_from_monomial", fr.slice(a), fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_from_monomial_f32}. This is the float form.
     *
     * @param a the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesFromMonomial(float[] a, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_from_monomial_f32", fr.slice(a), fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_to_monomial}.
     *
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesToMonomial(double[] coeffs, double[] out, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_to_monomial", fr.slice(coeffs), fr.sliceMut(out), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_series_to_monomial_f32}. This is the float form.
     *
     * @param coeffs the input array; the call does not change it
     * @param out the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void seriesToMonomial(float[] coeffs, float[] out, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_series_to_monomial_f32", fr.slice(coeffs), fr.sliceMut(out), fr.sliceMut(work));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_derivative_at}.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param t a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double derivativeAt(Interval interval, double[] coeffs, double t) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_derivative_at", fr.interval(interval), fr.slice(coeffs), fr.value(t), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_derivative_at_f32}. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param t a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float derivativeAt(IntervalF32 interval, float[] coeffs, float t) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_derivative_at_f32", fr.interval(interval), fr.slice(coeffs), fr.value(t), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_derivative_n}.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param m the size or order
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void derivativeN(Interval interval, double[] coeffs, long m, double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_derivative_n", fr.interval(interval), fr.slice(coeffs), fr.size(m), fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_derivative_n_f32}. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param m the size or order
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void derivativeN(IntervalF32 interval, float[] coeffs, long m, float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_derivative_n_f32", fr.interval(interval), fr.slice(coeffs), fr.size(m), fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_integral_between}.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param u a number of the call
     * @param v a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static double integralBetween(Interval interval, double[] coeffs, double u, double v) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outDouble();
            fr.call("rm_cheb_integral_between", fr.interval(interval), fr.slice(coeffs), fr.value(u), fr.value(v), o);
            return fr.readDouble(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_integral_between_f32}. This is the float form.
     *
     * @param interval the interval of the series
     * @param coeffs the input array; the call does not change it
     * @param u a number of the call
     * @param v a number of the call
     * @return the result
     * @throws ChebException when the library rejects the input
     */
    public static float integralBetween(IntervalF32 interval, float[] coeffs, float u, float v) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outFloat();
            fr.call("rm_cheb_integral_between_f32", fr.interval(interval), fr.slice(coeffs), fr.value(u), fr.value(v), o);
            return fr.readFloat(o);
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_clenshaw_curtis_weights}.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void clenshawCurtisWeights(double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_clenshaw_curtis_weights", fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_clenshaw_curtis_weights_f32}. This is the float form.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void clenshawCurtisWeights(float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_clenshaw_curtis_weights_f32", fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_fejer_weights}.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void fejerWeights(double[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_fejer_weights", fr.sliceMut(out));
        }
    }

    /**
     * Calls the C routine {@code rm_cheb_fejer_weights_f32}. This is the float form.
     *
     * @param out the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     */
    public static void fejerWeights(float[] out) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_fejer_weights_f32", fr.sliceMut(out));
        }
    }

    /**
     * Builds a series from a function that you can call. Use it when you know how many terms you want.
     *
     * @param f the function to sample; an exception that it throws stops the call and is thrown again
     * @param interval the interval of the series
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static void fromFn(DoubleUnaryOperator f, Interval interval, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_from_fn", fr.callback(f), fr.nullPointer(), fr.interval(interval), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Builds a series from a function that you can call. Use it when you know how many terms you want. This is the float form.
     *
     * @param f the function to sample; an exception that it throws stops the call and is thrown again
     * @param interval the interval of the series
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static void fromFn(FloatUnaryOperator f, IntervalF32 interval, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_from_fn_f32", fr.callbackF32(f), fr.nullPointer(), fr.interval(interval), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
     *
     * @param f the function to sample; an exception that it throws stops the call and is thrown again
     * @param interval the interval of the series
     * @param tol a number of the call
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @return the value of len
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static int fromFnAdaptive(DoubleUnaryOperator f, Interval interval, double tol, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outSize();
            fr.call("rm_cheb_from_fn_adaptive", fr.callback(f), fr.nullPointer(), fr.interval(interval), fr.value(tol), fr.sliceMut(coeffs), fr.sliceMut(work), o);
            return fr.readSize(o);
        }
    }

    /**
     * Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs. This is the float form.
     *
     * @param f the function to sample; an exception that it throws stops the call and is thrown again
     * @param interval the interval of the series
     * @param tol a number of the call
     * @param coeffs the array to fill; it holds the result after the call
     * @param work the array to fill; it holds the result after the call
     * @return the value of len
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static int fromFnAdaptive(FloatUnaryOperator f, IntervalF32 interval, float tol, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outSize();
            fr.call("rm_cheb_from_fn_adaptive_f32", fr.callbackF32(f), fr.nullPointer(), fr.interval(interval), fr.value(tol), fr.sliceMut(coeffs), fr.sliceMut(work), o);
            return fr.readSize(o);
        }
    }

    /**
     * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method).
     *
     * @param f the function to approximate; an exception that it throws stops the call and is thrown again
     * @param interval the interval {@code [a, b]}
     * @param tol stop when the largest error is within this fraction of the levelled error; above 0
     * @param maxIter the most exchange steps, 1 or more
     * @param coeffs the array to fill, {@code degree + 1} Chebyshev coefficients, the degree being 0 to 50
     * @param work the work array, at least {@code minimaxWorkLen(degree)} values
     * @return the errors, the number of solves and the stop reason
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static MinimaxResult minimax(DoubleUnaryOperator f, Interval interval, double tol, long maxIter, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outResult();
            fr.call("rm_cheb_minimax", fr.callback(f), fr.nullPointer(), fr.interval(interval), fr.value(tol), fr.size(maxIter), fr.sliceMut(coeffs), fr.sliceMut(work), o);
            return fr.readResult(o);
        }
    }

    /**
     * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method). This is the float form.
     *
     * @param f the function to approximate; an exception that it throws stops the call and is thrown again
     * @param interval the interval {@code [a, b]}
     * @param tol stop when the largest error is within this fraction of the levelled error; above 0
     * @param maxIter the most exchange steps, 1 or more
     * @param coeffs the array to fill, {@code degree + 1} Chebyshev coefficients, the degree being 0 to 50
     * @param work the work array, at least {@code minimaxWorkLen(degree)} values
     * @return the errors, the number of solves and the stop reason
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static MinimaxResultF32 minimax(FloatUnaryOperator f, IntervalF32 interval, float tol, long maxIter, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outResult();
            fr.call("rm_cheb_minimax_f32", fr.callbackF32(f), fr.nullPointer(), fr.interval(interval), fr.value(tol), fr.size(maxIter), fr.sliceMut(coeffs), fr.sliceMut(work), o);
            return fr.readResultF32(o);
        }
    }

    /**
     * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method), weighted: it minimises the largest value of {@code w(t) (p(t) - f(t))}.
     *
     * @param f the function to approximate; an exception that it throws stops the call and is thrown again
     * @param w the weight; an exception that it throws stops the call and is thrown again; it must return a finite number above 0
     * @param interval the interval {@code [a, b]}
     * @param tol stop when the largest error is within this fraction of the levelled error; above 0
     * @param maxIter the most exchange steps, 1 or more
     * @param coeffs the array to fill, {@code degree + 1} Chebyshev coefficients, the degree being 0 to 50
     * @param work the work array, at least {@code minimaxWorkLen(degree)} values
     * @return the errors, the number of solves and the stop reason
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static MinimaxResult minimaxWeighted(DoubleUnaryOperator f, DoubleUnaryOperator w, Interval interval, double tol, long maxIter, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outResult();
            fr.call("rm_cheb_minimax_weighted", fr.callback(f), fr.nullPointer(), fr.callback(w), fr.nullPointer(), fr.interval(interval), fr.value(tol), fr.size(maxIter), fr.sliceMut(coeffs), fr.sliceMut(work), o);
            return fr.readResult(o);
        }
    }

    /**
     * Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method), weighted: it minimises the largest value of {@code w(t) (p(t) - f(t))}. This is the float form.
     *
     * @param f the function to approximate; an exception that it throws stops the call and is thrown again
     * @param w the weight; an exception that it throws stops the call and is thrown again; it must return a finite number above 0
     * @param interval the interval {@code [a, b]}
     * @param tol stop when the largest error is within this fraction of the levelled error; above 0
     * @param maxIter the most exchange steps, 1 or more
     * @param coeffs the array to fill, {@code degree + 1} Chebyshev coefficients, the degree being 0 to 50
     * @param work the work array, at least {@code minimaxWorkLen(degree)} values
     * @return the errors, the number of solves and the stop reason
     * @throws ChebException when the library rejects the input
     * @throws RuntimeException the exception of the function, thrown again after the call
     */
    public static MinimaxResultF32 minimaxWeighted(FloatUnaryOperator f, FloatUnaryOperator w, IntervalF32 interval, float tol, long maxIter, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outResult();
            fr.call("rm_cheb_minimax_weighted_f32", fr.callbackF32(f), fr.nullPointer(), fr.callbackF32(w), fr.nullPointer(), fr.interval(interval), fr.value(tol), fr.size(maxIter), fr.sliceMut(coeffs), fr.sliceMut(work), o);
            return fr.readResultF32(o);
        }
    }

    /**
     * Gives the length of the work array that {@code minimax} needs: {@code 7 (degree + 2) + 2}.
     *
     * @param degree the degree of the polynomial, 0 to 50
     * @return the number of values
     * @throws ChebException when the degree is above 50
     */
    public static int minimaxWorkLen(long degree) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outSize();
            fr.call("rm_cheb_minimax_work_len", fr.size(degree), o);
            return fr.readSize(o);
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of {@code valuesToCoeffs}. The readings come from the second-kind points.
     *
     * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param coeffs the array to fill, with the same length as values; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of values
     * @throws ChebException when the library rejects the input
     */
    public static void valuesToCoeffsFast(double[] values, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_to_coeffs_fast", fr.slice(values), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of {@code valuesToCoeffs}. The readings come from the second-kind points. This is the float form.
     *
     * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param coeffs the array to fill, with the same length as values; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of values
     * @throws ChebException when the library rejects the input
     */
    public static void valuesToCoeffsFast(float[] values, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_to_coeffs_fast_f32", fr.slice(values), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of {@code valuesFirstToCoeffs}. The readings come from the first-kind points.
     *
     * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param coeffs the array to fill, with the same length as values; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of values
     * @throws ChebException when the library rejects the input
     */
    public static void valuesFirstToCoeffsFast(double[] values, double[] coeffs, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_first_to_coeffs_fast", fr.slice(values), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Turns n readings of a function into the n numbers of its series, with a fast cosine transform. It does the work of {@code valuesFirstToCoeffs}. The readings come from the first-kind points. This is the float form.
     *
     * @param values the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param coeffs the array to fill, with the same length as values; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of values
     * @throws ChebException when the library rejects the input
     */
    public static void valuesFirstToCoeffsFast(float[] values, float[] coeffs, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_values_first_to_coeffs_fast_f32", fr.slice(values), fr.sliceMut(coeffs), fr.sliceMut(work));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of {@code coeffsToValues}.
     *
     * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param values the array to fill, with the same length as coeffs; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of coeffs
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesFast(double[] coeffs, double[] values, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_fast", fr.slice(coeffs), fr.sliceMut(values), fr.sliceMut(work));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of {@code coeffsToValues}. This is the float form.
     *
     * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param values the array to fill, with the same length as coeffs; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of coeffs
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesFast(float[] coeffs, float[] values, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_fast_f32", fr.slice(coeffs), fr.sliceMut(values), fr.sliceMut(work));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of {@code coeffsToValuesFirst}.
     *
     * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param values the array to fill, with the same length as coeffs; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of coeffs
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesFirstFast(double[] coeffs, double[] values, double[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_first_fast", fr.slice(coeffs), fr.sliceMut(values), fr.sliceMut(work));
        }
    }

    /**
     * Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of {@code coeffsToValuesFirst}. This is the float form.
     *
     * @param coeffs the input array, 1 to 16777216 finite numbers; the call does not change it
     * @param values the array to fill, with the same length as coeffs; it holds the result after the call
     * @param work the work array, at least {@code fastWorkLen(n)} numbers, where n is the length of coeffs
     * @throws ChebException when the library rejects the input
     */
    public static void coeffsToValuesFirstFast(float[] coeffs, float[] values, float[] work) {
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_coeffs_to_values_first_fast_f32", fr.slice(coeffs), fr.sliceMut(values), fr.sliceMut(work));
        }
    }

    /**
     * Tells you how long the work array of the fast transforms must be.
     *
     * @param n the length of the input, 1 to 16777216
     * @return the number of work values
     * @throws ChebException when n is 0 or above 16777216
     */
    public static int fastWorkLen(long n) {
        try (Frame fr = new Frame()) {
            Frame.Arg o = fr.outSize();
            fr.call("rm_cheb_fast_work_len", fr.size(n), o);
            return fr.readSize(o);
        }
    }

    /**
     * Turns a real and an imaginary part, each with a standard deviation, into the size and the angle of the complex number.
     *
     * @param re the real part, finite
     * @param reStd the standard deviation of {@code re}, finite and not negative
     * @param im the imaginary part, finite
     * @param imStd the standard deviation of {@code im}, finite and not negative
     * @return the amplitude, the phase in radians and their standard deviations
     * @throws ChebException when a number is not finite, a deviation is negative, or the amplitude is not larger than its noise
     */
    public static AmplitudePhase amplitudePhase(double re, double reStd, double im, double imStd) {
        double[] out = new double[4];
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_amplitude_phase", fr.value(re), fr.value(reStd), fr.value(im), fr.value(imStd), fr.sliceMut(out));
        }
        return new AmplitudePhase(out[0], out[1], out[2], out[3]);
    }

    /**
     * Turns a real and an imaginary part, each with a standard deviation, into the size and the angle of the complex number. This is the float form.
     *
     * @param re the real part, finite
     * @param reStd the standard deviation of {@code re}, finite and not negative
     * @param im the imaginary part, finite
     * @param imStd the standard deviation of {@code im}, finite and not negative
     * @return the amplitude, the phase in radians and their standard deviations
     * @throws ChebException when a number is not finite, a deviation is negative, or the amplitude is not larger than its noise
     */
    public static AmplitudePhaseF32 amplitudePhase(float re, float reStd, float im, float imStd) {
        float[] out = new float[4];
        try (Frame fr = new Frame()) {
            fr.call("rm_cheb_amplitude_phase_f32", fr.value(re), fr.value(reStd), fr.value(im), fr.value(imStd), fr.sliceMut(out));
        }
        return new AmplitudePhaseF32(out[0], out[1], out[2], out[3]);
    }

}
