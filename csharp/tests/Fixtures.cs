using System.Globalization;

namespace RiceMath.Cheb.Tests;

/// <summary>Helpers of the tests: the tab separated files of tests/fixtures and the checks.</summary>
internal static class Fixtures
{
    internal const double Eps64 = 2.220446049250313e-16;
    internal const double Eps32 = 1.1920928955078125e-07;

    internal static string Root
    {
        get
        {
            string? env = Environment.GetEnvironmentVariable("CHEB_REPO");
            if (!string.IsNullOrEmpty(env))
            {
                return env;
            }

            var dir = new DirectoryInfo(AppContext.BaseDirectory);
            while (dir is not null && !File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_cheb.h")))
            {
                dir = dir.Parent;
            }

            return dir?.FullName ?? throw new InvalidOperationException("The repository root is not found. Set CHEB_REPO.");
        }
    }

    internal static List<Dictionary<string, string>> Read(string name)
    {
        string path = Path.Combine(Root, "tests", "fixtures", name + ".tsv");
        var rows = new List<Dictionary<string, string>>();
        string[]? head = null;
        foreach (string line in File.ReadAllLines(path))
        {
            if (line.StartsWith('#') || string.IsNullOrWhiteSpace(line))
            {
                continue;
            }

            string[] cells = line.Split('\t');
            if (head is null)
            {
                head = cells;
                continue;
            }

            var row = new Dictionary<string, string>();
            for (int i = 0; i < head.Length; i++)
            {
                row[head[i]] = cells[i];
            }

            rows.Add(row);
        }

        return rows;
    }

    internal static double Num(Dictionary<string, string> row, string key)
    {
        return double.Parse(row[key], CultureInfo.InvariantCulture);
    }

    internal static double[] List64(string s)
    {
        return s.Split(',').Select(p => double.Parse(p, CultureInfo.InvariantCulture)).ToArray();
    }

    internal static float[] List32(string s)
    {
        return List64(s).Select(d => (float)d).ToArray();
    }

    internal static void Check(bool ok, string what)
    {
        if (!ok)
        {
            throw new InvalidOperationException(what);
        }
    }

    internal static void Near(double got, double want, double tol, string what)
    {
        Check(Math.Abs(got - want) <= tol, $"{what}: got {got}, want {want}, tolerance {tol}");
    }
}
