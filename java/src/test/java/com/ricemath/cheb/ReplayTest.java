package com.ricemath.cheb;

import static com.ricemath.cheb.Fixtures.EPS32;
import static com.ricemath.cheb.Fixtures.EPS64;
import static com.ricemath.cheb.Fixtures.check;
import static com.ricemath.cheb.Fixtures.near;

import java.util.List;
import java.util.Map;

/** Replays the test files of tests/fixtures through the Java methods, at the tolerance of the files. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double num(Map<String, String> r, String k) {
        return Double.parseDouble(r.get(k));
    }

    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (boolean f32 : new boolean[] {false, true}) {
            String sfx = f32 ? "_f32" : "";
            double eps = f32 ? EPS32 : EPS64;
            rows += points(Fixtures.read("points" + sfx), f32, eps);
            rows += eval(Fixtures.read("eval" + sfx), f32, eps);
            rows += interp(Fixtures.read("interp" + sfx), f32, eps);
            rows += coeffs(Fixtures.read("coeffs" + sfx), f32, eps);
            rows += integrals(Fixtures.read("calculus" + sfx), f32, eps);
        }
        check(rows > 1000, "replayed rows: " + rows);
        System.out.println("PASS ReplayTest rows=" + rows);
    }

    private static int points(List<Map<String, String>> table, boolean f32, double eps) {
        for (Map<String, String> r : table) {
            int n = Integer.parseInt(r.get("n"));
            int j = Integer.parseInt(r.get("j"));
            boolean first = r.get("kind").equals("first");
            double tol = num(r, "k") * eps;
            double x;
            double w;
            if (f32) {
                float[] p = new float[n];
                float[] q = new float[n];
                if (first) {
                    Cheb.chebyshevPointsFirst(p);
                    Cheb.barycentricWeightsFirst(q);
                } else {
                    Cheb.chebyshevPointsSecond(p);
                    Cheb.barycentricWeightsSecond(q);
                }
                x = p[j];
                w = q[j];
            } else {
                double[] p = new double[n];
                double[] q = new double[n];
                if (first) {
                    Cheb.chebyshevPointsFirst(p);
                    Cheb.barycentricWeightsFirst(q);
                } else {
                    Cheb.chebyshevPointsSecond(p);
                    Cheb.barycentricWeightsSecond(q);
                }
                x = p[j];
                w = q[j];
            }
            near(x, num(r, "x"), tol, "points " + r.get("kind") + " n=" + n + " j=" + j);
            near(w, num(r, "w"), tol, "weights " + r.get("kind") + " n=" + n + " j=" + j);
        }
        return table.size();
    }

    private static int eval(List<Map<String, String>> table, boolean f32, double eps) {
        for (Map<String, String> r : table) {
            double tol = num(r, "k") * eps * (num(r, "csum") + num(r, "dterm"));
            double got;
            if (f32) {
                got = Cheb.evalSeriesOn(new IntervalF32((float) num(r, "a"), (float) num(r, "b")),
                        Fixtures.list32(r.get("coeffs")), (float) num(r, "t"));
            } else {
                got = Cheb.evalSeriesOn(new Interval(num(r, "a"), num(r, "b")), Fixtures.list64(r.get("coeffs")),
                        num(r, "t"));
            }
            near(got, num(r, "o"), tol, "eval " + r.get("set") + " t=" + r.get("t"));
        }
        return table.size();
    }

    private static int interp(List<Map<String, String>> table, boolean f32, double eps) {
        for (Map<String, String> r : table) {
            double tol = num(r, "k") * eps * num(r, "lam");
            boolean first = r.get("kind").equals("first");
            double got;
            if (f32) {
                float[] v = Fixtures.list32(r.get("values"));
                float x = (float) num(r, "x");
                got = first ? Cheb.barycentricEvalFirst(v, x) : Cheb.barycentricEval(v, x);
            } else {
                double[] v = Fixtures.list64(r.get("values"));
                double x = num(r, "x");
                got = first ? Cheb.barycentricEvalFirst(v, x) : Cheb.barycentricEval(v, x);
            }
            near(got, num(r, "o"), tol, "interp " + r.get("kind") + " " + r.get("function") + " x=" + r.get("x"));
        }
        return table.size();
    }

    private static int coeffs(List<Map<String, String>> table, boolean f32, double eps) {
        for (Map<String, String> r : table) {
            boolean first = r.get("kind").equals("first");
            double[] want = Fixtures.list64(r.get("coeffs"));
            double tol = num(r, "k_vc") * eps * num(r, "vscale");
            double[] got = new double[want.length];
            if (f32) {
                float[] g = new float[want.length];
                float[] v = Fixtures.list32(r.get("values"));
                if (first) {
                    Cheb.valuesFirstToCoeffs(v, g);
                } else {
                    Cheb.valuesToCoeffs(v, g);
                }
                for (int i = 0; i < g.length; i++) {
                    got[i] = g[i];
                }
            } else {
                double[] v = Fixtures.list64(r.get("values"));
                if (first) {
                    Cheb.valuesFirstToCoeffs(v, got);
                } else {
                    Cheb.valuesToCoeffs(v, got);
                }
            }
            for (int i = 0; i < got.length; i++) {
                near(got[i], want[i], tol, "coeffs " + r.get("function") + " " + r.get("kind") + " i=" + i);
            }
        }
        return table.size();
    }

    private static int integrals(List<Map<String, String>> table, boolean f32, double eps) {
        int count = 0;
        for (Map<String, String> r : table) {
            if (!r.get("op").equals("definite_integral")) {
                continue;
            }
            double tol = num(r, "k") * eps * num(r, "unit");
            double got;
            if (f32) {
                got = Cheb.definiteIntegral(new IntervalF32((float) num(r, "a"), (float) num(r, "b")),
                        Fixtures.list32(r.get("coeffs")));
            } else {
                got = Cheb.definiteIntegral(new Interval(num(r, "a"), num(r, "b")), Fixtures.list64(r.get("coeffs")));
            }
            near(got, num(r, "o"), tol, "definite_integral " + r.get("set"));
            count++;
        }
        return count;
    }
}
