package com.ricemath.cheb;

import static com.ricemath.cheb.Fixtures.check;

import java.util.function.DoubleUnaryOperator;

/** Input that the library rejects gives a Java exception; the process goes on. Callback errors cross no C frame. */
public final class ErrorTest {
    private ErrorTest() {
    }

    public static void main(String[] args) {
        try {
            Cheb.chebyshevPointsFirst(new double[0]);
            throw new AssertionError("no exception for an empty output array");
        } catch (ChebException e) {
            check(e.kind() == ErrorKind.EMPTY_SLICE || e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(e.argumentPosition().isPresent() && e.argumentPosition().getAsInt() == 0, "position");
            check(!e.getMessage().isEmpty(), "message");
            System.out.println("error: " + e.getMessage());
        }
        try {
            Cheb.evalSeries(new double[] {1, 2}, Double.NaN);
            throw new AssertionError("no exception for a NaN point");
        } catch (ChebException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
            check(!e.field().isEmpty(), "field " + e.field());
        }
        try {
            Cheb.seriesAdd(new double[] {1, 2}, new double[] {1}, new double[1]);
            throw new AssertionError("no exception for a short output");
        } catch (ChebException e) {
            check(e.kind() != null, "kind");
            check(e.expected().isPresent() || e.found().isPresent() || e.kind() == ErrorKind.INVALID_INPUT, "detail");
        }
        try {
            Cheb.fromFn(t -> t, new Interval(1, 0), new double[4], new double[16]);
            throw new AssertionError("no exception for a bad interval");
        } catch (ChebException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        try {
            Cheb.evalSeriesU(new double[] {1, 2}, new double[] {0, 0}, Double.NaN);
            throw new AssertionError("no exception for a NaN point in evalSeriesU");
        } catch (ChebException e) {
            check(e.kind() == ErrorKind.INVALID_INPUT, "kind " + e.kind());
        }
        try {
            Cheb.valuesToCoeffsU(new double[] {1, 2}, new double[] {0, 0}, new double[2], new double[1]);
            throw new AssertionError("no exception for a short output in valuesToCoeffsU");
        } catch (ChebException e) {
            check(e.kind() != null, "kind");
        }
        try {
            Cheb.coeffsToValuesU(new double[] {1, 2}, new double[] {0, 0}, new double[1], new double[2]);
            throw new AssertionError("no exception for a short output in coeffsToValuesU");
        } catch (ChebException e) {
            check(e.kind() != null, "kind");
        }
        RuntimeException boom = new IllegalStateException("boom");
        int[] calls = {0};
        DoubleUnaryOperator thrower = t -> {
            calls[0]++;
            throw boom;
        };
        try {
            Cheb.fromFn(thrower, Interval.unit(), new double[8], new double[64]);
            throw new AssertionError("callback exception lost");
        } catch (IllegalStateException e) {
            check(e == boom, "the same exception object");
            check(calls[0] == 1, "the solve stopped after the first exception: " + calls[0]);
        }
        double[] c = new double[17];
        Cheb.fromFn(Math::sin, Interval.unit(), c, new double[64]);
        Fixtures.near(Cheb.evalSeries(c, 0.5), Math.sin(0.5), 1e-14, "fromFn then evalSeries");
        Fixtures.done("ErrorTest");
    }
}
