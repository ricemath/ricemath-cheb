package com.ricemath.cheb;

import static com.ricemath.cheb.Fixtures.check;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.function.DoubleUnaryOperator;

/** Replays tests/data/remez.tsv (read in place) with the tolerance of tests/remez.rs, and tests invalid input. */
public final class MinimaxTest {
    private MinimaxTest() {
    }

    private static double bound(String s) {
        return switch (s) {
            case "pi" -> Math.PI;
            case "pi/2" -> Math.PI / 2;
            default -> Double.parseDouble(s);
        };
    }

    public static void main(String[] args) throws Exception {
        Path root = Path.of(System.getProperty("cheb.repo", "."));
        int rows = 0;
        for (String line : Files.readAllLines(root.resolve("tests/data/remez.tsv"))) {
            if (line.startsWith("#")) {
                continue;
            }
            String[] f = line.split("\t", -1);
            double a = bound(f[1]);
            double b = bound(f[2]);
            int n = Integer.parseInt(f[3]);
            double e = Double.parseDouble(f[4]);
            String[] want = f.length > 5 && !f[5].isEmpty() ? f[5].split(",") : new String[0];
            double[] c = new double[n + 1];
            double[] w = new double[Cheb.minimaxWorkLen(n)];
            Interval iv = new Interval(a, b);
            final double p = n + 1;
            MinimaxResult r = switch (f[0]) {
                case "exp" -> Cheb.minimax(Math::exp, iv, 1e-8, 60, c, w);
                case "sin" -> Cheb.minimax(Math::sin, iv, 1e-8, 60, c, w);
                case "abs" -> Cheb.minimax(Math::abs, iv, 1e-8, 60, c, w);
                case "monomial" -> Cheb.minimax(x -> Math.pow(x, p), iv, 1e-8, 60, c, w);
                case "exp_rel" -> Cheb.minimaxWeighted(Math::exp, x -> Math.exp(-x), iv, 1e-8, 60, c, w);
                default -> throw new AssertionError(line);
            };
            double slack = 1e-8 * e + 5e-14;
            check(r.levelledError() <= e + slack && r.maxError() >= e - slack, "bounds " + line);
            check(Math.abs(r.levelledError() - e) <= 2e-8 * e + 5e-14, "levelled " + line);
            for (int k = 0; k < want.length; k++) {
                check(Math.abs(c[k] - Double.parseDouble(want[k])) <= 1e-7 * e + 5e-14, "c" + k + " " + line);
            }
            rows++;
        }
        check(rows == 29, "rows " + rows);
        try {
            Cheb.minimaxWorkLen(51);
            throw new AssertionError("no exception for degree 51");
        } catch (ChebException ex) {
            check(ex.kind() == ErrorKind.TOO_LARGE, "kind " + ex.kind());
        }
        try {
            Cheb.minimax(t -> Double.NaN, Interval.unit(), 1e-8, 60, new double[3], new double[30]);
            throw new AssertionError("no exception for NaN");
        } catch (ChebException ex) {
            check(ex.kind() == ErrorKind.INVALID_INPUT, "kind " + ex.kind());
        }
        RuntimeException boom = new IllegalStateException("boom");
        DoubleUnaryOperator thrower = t -> {
            throw boom;
        };
        try {
            Cheb.minimax(thrower, Interval.unit(), 1e-8, 60, new double[3], new double[30]);
            throw new AssertionError("callback exception lost");
        } catch (IllegalStateException ex) {
            check(ex == boom, "same exception");
        }
        MinimaxResultF32 s = Cheb.minimax(t -> (float) Math.exp(t), IntervalF32.unit(), 1e-3f, 60, new float[5],
                new float[Cheb.minimaxWorkLen(4)]);
        check(s.maxError() < 1e-3f, "f32 error " + s.maxError());
        System.out.println("minimax: ok");
    }
}
