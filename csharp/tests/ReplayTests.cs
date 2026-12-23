using static RiceMath.Cheb.Tests.Fixtures;

namespace RiceMath.Cheb.Tests;

/// <summary>Replays the files of tests/fixtures through the C# methods, at the tolerance of the files.</summary>
internal static class ReplayTests
{
    internal static void Run()
    {
        int rows = 0;
        foreach (bool f32 in new[] { false, true })
        {
            string sfx = f32 ? "_f32" : string.Empty;
            double eps = f32 ? Eps32 : Eps64;
            rows += Points(Read("points" + sfx), f32, eps);
            rows += Eval(Read("eval" + sfx), f32, eps);
            rows += Interp(Read("interp" + sfx), f32, eps);
            rows += Coeffs(Read("coeffs" + sfx), f32, eps);
            rows += Integrals(Read("calculus" + sfx), f32);
        }

        Check(rows > 1000, "replayed rows: " + rows);
        Console.WriteLine("PASS Replay rows=" + rows);
    }

    private static int Points(List<Dictionary<string, string>> table, bool f32, double eps)
    {
        foreach (var r in table)
        {
            int n = int.Parse(r["n"]);
            int j = int.Parse(r["j"]);
            bool first = r["kind"] == "first";
            double tol = Num(r, "k") * eps;
            double x;
            double w;
            if (f32)
            {
                var p = new float[n];
                var q = new float[n];
                if (first)
                {
                    Cheb.ChebyshevPointsFirst(p);
                    Cheb.BarycentricWeightsFirst(q);
                }
                else
                {
                    Cheb.ChebyshevPointsSecond(p);
                    Cheb.BarycentricWeightsSecond(q);
                }

                x = p[j];
                w = q[j];
            }
            else
            {
                var p = new double[n];
                var q = new double[n];
                if (first)
                {
                    Cheb.ChebyshevPointsFirst(p);
                    Cheb.BarycentricWeightsFirst(q);
                }
                else
                {
                    Cheb.ChebyshevPointsSecond(p);
                    Cheb.BarycentricWeightsSecond(q);
                }

                x = p[j];
                w = q[j];
            }

            Near(x, Num(r, "x"), tol, $"points {r["kind"]} n={n} j={j}");
            Near(w, Num(r, "w"), tol, $"weights {r["kind"]} n={n} j={j}");
        }

        return table.Count;
    }

    private static int Eval(List<Dictionary<string, string>> table, bool f32, double eps)
    {
        foreach (var r in table)
        {
            double tol = Num(r, "k") * eps * (Num(r, "csum") + Num(r, "dterm"));
            double got = f32
                ? Cheb.EvalSeriesOn(new IntervalF32((float)Num(r, "a"), (float)Num(r, "b")), List32(r["coeffs"]), (float)Num(r, "t"))
                : Cheb.EvalSeriesOn(new Interval(Num(r, "a"), Num(r, "b")), List64(r["coeffs"]), Num(r, "t"));
            Near(got, Num(r, "o"), tol, $"eval {r["set"]} t={r["t"]}");
        }

        return table.Count;
    }

    private static int Interp(List<Dictionary<string, string>> table, bool f32, double eps)
    {
        foreach (var r in table)
        {
            double tol = Num(r, "k") * eps * Num(r, "lam");
            bool first = r["kind"] == "first";
            double got;
            if (f32)
            {
                float[] v = List32(r["values"]);
                float x = (float)Num(r, "x");
                got = first ? Cheb.BarycentricEvalFirst(v, x) : Cheb.BarycentricEval(v, x);
            }
            else
            {
                double[] v = List64(r["values"]);
                double x = Num(r, "x");
                got = first ? Cheb.BarycentricEvalFirst(v, x) : Cheb.BarycentricEval(v, x);
            }

            Near(got, Num(r, "o"), tol, $"interp {r["kind"]} {r["function"]} x={r["x"]}");
        }

        return table.Count;
    }

    private static int Coeffs(List<Dictionary<string, string>> table, bool f32, double eps)
    {
        foreach (var r in table)
        {
            bool first = r["kind"] == "first";
            double[] want = List64(r["coeffs"]);
            double tol = Num(r, "k_vc") * eps * Num(r, "vscale");
            var got = new double[want.Length];
            if (f32)
            {
                var g = new float[want.Length];
                float[] v = List32(r["values"]);
                if (first)
                {
                    Cheb.ValuesFirstToCoeffs(v, g);
                }
                else
                {
                    Cheb.ValuesToCoeffs(v, g);
                }

                for (int i = 0; i < g.Length; i++)
                {
                    got[i] = g[i];
                }
            }
            else
            {
                double[] v = List64(r["values"]);
                if (first)
                {
                    Cheb.ValuesFirstToCoeffs(v, got);
                }
                else
                {
                    Cheb.ValuesToCoeffs(v, got);
                }
            }

            for (int i = 0; i < got.Length; i++)
            {
                Near(got[i], want[i], tol, $"coeffs {r["function"]} {r["kind"]} i={i}");
            }
        }

        return table.Count;
    }

    private static int Integrals(List<Dictionary<string, string>> table, bool f32)
    {
        int count = 0;
        foreach (var r in table)
        {
            if (r["op"] != "definite_integral")
            {
                continue;
            }

            double tol = Num(r, "k") * Num(r, "unit");
            double got = f32
                ? Cheb.DefiniteIntegral(new IntervalF32((float)Num(r, "a"), (float)Num(r, "b")), List32(r["coeffs"]))
                : Cheb.DefiniteIntegral(new Interval(Num(r, "a"), Num(r, "b")), List64(r["coeffs"]));
            Near(got, Num(r, "o"), tol, $"definite_integral {r["set"]}");
            count++;
        }

        return count;
    }
}
