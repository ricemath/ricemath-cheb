package com.ricemath.cheb;

import java.util.List;
import java.util.Map;

/** Checks the fast transforms against tests/fixtures/coeffs.tsv and amplitudePhase on known numbers. */
public final class FastTest {
    private FastTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static void expectFailure(Runnable r, String what) {
        try {
            r.run();
        } catch (ChebException e) {
            return;
        }
        throw new AssertionError(what + ": no ChebException");
    }

    public static void main(String[] args) throws Exception {
        List<Map<String, String>> table = Fixtures.read("coeffs");
        check(table.size() > 10, "coeffs.tsv has rows");
        for (Map<String, String> r : table) {
            double[] v = Fixtures.list64(r.get("values"));
            double[] c = Fixtures.list64(r.get("coeffs"));
            int n = v.length;
            boolean first = r.get("kind").equals("first");
            double[] work = new double[Cheb.fastWorkLen(n)];
            double[] got = new double[n];
            if (first) {
                Cheb.valuesFirstToCoeffsFast(v, got, work);
            } else {
                Cheb.valuesToCoeffsFast(v, got, work);
            }
            double tolC = Double.parseDouble(r.get("k_vc")) * Fixtures.EPS64 * Math.sqrt(n)
                    * (Double.parseDouble(r.get("vscale")) + 1);
            for (int i = 0; i < n; i++) {
                check(Math.abs(got[i] - c[i]) <= tolC, "coeffs " + r.get("kind") + " n=" + n + " i=" + i);
            }
            double[] back = new double[n];
            if (first) {
                Cheb.coeffsToValuesFirstFast(c, back, work);
            } else {
                Cheb.coeffsToValuesFast(c, back, work);
            }
            double tolV = Double.parseDouble(r.get("k_cv")) * Fixtures.EPS64 * Math.sqrt(n)
                    * (Double.parseDouble(r.get("csum")) + 1);
            for (int i = 0; i < n; i++) {
                check(Math.abs(back[i] - v[i]) <= tolV, "values " + r.get("kind") + " n=" + n + " i=" + i);
            }
        }
        check(Cheb.fastWorkLen(3) == 76, "fastWorkLen(3) is 76");
        float[] f = new float[3];
        Cheb.valuesToCoeffsFast(new float[] {1f, 0f, 1f}, f, new float[76]);
        check(Math.abs(f[0] - 0.5f) < 1e-6f && Math.abs(f[1]) < 1e-6f && Math.abs(f[2] - 0.5f) < 1e-6f, "float form");
        expectFailure(() -> Cheb.valuesToCoeffsFast(new double[0], new double[0], new double[0]), "empty input");
        expectFailure(() -> Cheb.valuesToCoeffsFast(new double[] {1, 2, 3}, new double[3], new double[2]), "short work");
        expectFailure(() -> Cheb.coeffsToValuesFast(new double[] {1, Double.NaN}, new double[2], new double[Cheb.fastWorkLen(2)]), "NaN");
        AmplitudePhase ap = Cheb.amplitudePhase(3.0, 0.0, 4.0, 0.0);
        check(ap.amplitude() == 5.0, "amplitude 5");
        check(Math.abs(ap.phase() - Math.atan2(4, 3)) < 1e-14, "phase");
        AmplitudePhaseF32 apf = Cheb.amplitudePhase(3f, 0f, 4f, 0f);
        check(Math.abs(apf.amplitude() - 5f) < 1e-5f, "float amplitude");
        expectFailure(() -> Cheb.amplitudePhase(0.1, 1.0, 0.1, 1.0), "zero within noise");
        expectFailure(() -> Cheb.amplitudePhase(1.0, -1.0, 1.0, 0.0), "negative deviation");
        System.out.println("FastTest ok");
    }
}
