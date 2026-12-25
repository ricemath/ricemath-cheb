using System.Diagnostics;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Cheb;
using RiceMath.Cheb.Tests;
using static RiceMath.Cheb.Tests.Fixtures;

if (args.Length > 0 && args[0] == "--loader-probe")
{
    try
    {
        _ = Cheb.Version();
        return 2;
    }
    catch (DllNotFoundException e)
    {
        Console.WriteLine(e.Message);
        return 0;
    }
}

#if !PACKAGE_TEST
if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_CHEB_LIB")))
{
    string built = Path.Combine(Root, "target", "release", "libricemath_cheb_capi.so");
    if (File.Exists(built))
    {
        Environment.SetEnvironmentVariable("RICEMATH_CHEB_LIB", built);
    }
}
#endif

var tests = new (string Name, Action Body)[]
{
    ("Coverage", Coverage),
    ("Version", () => Check(Cheb.Version().Length > 0, "empty version")),
    ("Replay", ReplayTests.Run),
    ("Errors", Errors),
    ("Callback", Callback),
    ("Minimax", Minimax),
    ("Threads", Threads),
    ("LoaderMessage", LoaderMessage),
};

int failed = 0;
foreach (var (name, body) in tests)
{
    try
    {
        body();
        Console.WriteLine("PASS " + name);
    }
    catch (Exception e)
    {
        failed++;
        Console.Error.WriteLine($"FAIL {name}: {e}");
    }
}

return failed == 0 ? 0 : 1;

static void Coverage()
{
    string header = File.ReadAllText(Path.Combine(Root, "capi", "include", "ricemath_cheb.h"));
    string readme = File.ReadAllText(Path.Combine(Root, "csharp", "README.md"));
    var methods = typeof(Cheb).GetMethods(BindingFlags.Public | BindingFlags.Static);
    var missing = new List<string>();
    int count = 0;
    foreach (Match m in Regex.Matches(header, @"^(?:int32_t|const char \*) (rm_cheb_\w+)\(", RegexOptions.Multiline))
    {
        count++;
        string c = m.Groups[1].Value;
        string b = c["rm_cheb_".Length..];
        bool f32 = b.EndsWith("_f32", StringComparison.Ordinal);
        if (f32)
        {
            b = b[..^4];
        }

        string name = string.Concat(b.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
        bool has = f32
            ? methods.Any(x => x.Name == name + "F32" || (x.Name == name && x.ToString()!.Contains("Single")))
            : methods.Any(x => x.Name == name && !x.ToString()!.Contains("Single"));
        bool listed = readme.Contains($"`{c}`", StringComparison.Ordinal) && readme.Contains("Not in C#", StringComparison.Ordinal);
        if (!has && !listed)
        {
            missing.Add(c);
        }
    }

    Check(count > 80, "functions in the header: " + count);
    Check(missing.Count == 0, "no method and no entry in csharp/README.md for: " + string.Join(", ", missing));
}

static void Errors()
{
    var e = Assert<ChebException>(() => Cheb.EvalSeries(ReadOnlySpan<double>.Empty, 0.5));
    Check(e.Kind == ErrorKind.EmptySlice, "kind " + e.Kind);
    Check(e.ArgumentPosition == 0, "position " + e.ArgumentPosition);

    var tooShort = Assert<ChebException>(() => Cheb.ValuesToCoeffs(new double[4], new double[3]));
    Check(tooShort.Kind == ErrorKind.LengthMismatch || tooShort.Kind == ErrorKind.SliceTooShort, "kind " + tooShort.Kind);
    Check(tooShort.Message.Length > 0, "no message");

    var badInterval = Assert<ChebException>(() => Cheb.DefiniteIntegral(new Interval(1, 0), new double[] { 1, 2 }));
    Check(badInterval.Kind == ErrorKind.InvalidInput, "kind " + badInterval.Kind);
    Check(badInterval.Field.Length > 0, "no field");

    var nan = Assert<ChebException>(() => Cheb.EvalSeries(new double[] { 1, 2 }, double.NaN));
    Check(nan.Kind == ErrorKind.InvalidInput, "kind " + nan.Kind);

    double ok = Cheb.EvalSeries(new double[] { 1, 2 }, 0.5);
    Near(ok, 2.0, 1e-15, "process goes on");
}

static void Callback()
{
    var coeffs = new double[33];
    var work = new double[33];
    var thrown = Assert<InvalidOperationException>(() => Cheb.FromFn(t => throw new InvalidOperationException("from the callback"), new Interval(-1, 1), coeffs, work));
    Check(thrown.Message == "from the callback", "message " + thrown.Message);

    var bad = Assert<ChebException>(() => Cheb.FromFn(t => double.NaN, new Interval(-1, 1), coeffs, work));
    Check(bad.Kind == ErrorKind.InvalidInput, "kind " + bad.Kind);

    Cheb.FromFn(t => t * t, new Interval(-1, 1), coeffs, work);
    Near(Cheb.EvalSeries(coeffs, 0.5), 0.25, 1e-14, "x squared at 0.5");

    var big = new double[129];
    var bigWork = new double[129];
    int len = Cheb.FromFnAdaptive(t => Math.Exp(t), new Interval(-1, 1), 1e-12, big, bigWork);
    Check(len > 5 && len < 40, "adaptive length " + len);
    Near(Cheb.EvalSeries(big.AsSpan(0, len), 0.3), Math.Exp(0.3), 1e-11, "exp at 0.3");
}

static void Minimax()
{
    // Reference rows of tests/data/remez.tsv, read in place, with the tolerance of tests/remez.rs.
    static double Bound(string s) => s switch { "pi" => Math.PI, "pi/2" => Math.PI / 2, _ => double.Parse(s, System.Globalization.CultureInfo.InvariantCulture) };
    static double Num(string s) => double.Parse(s, System.Globalization.CultureInfo.InvariantCulture);
    int rows = 0;
    foreach (string line in File.ReadAllLines(Path.Combine(Root, "tests", "data", "remez.tsv")))
    {
        if (line.StartsWith('#'))
        {
            continue;
        }

        var f = line.Split('\t');
        double a = Bound(f[1]), b = Bound(f[2]), eRef = Num(f[4]);
        int n = int.Parse(f[3], System.Globalization.CultureInfo.InvariantCulture);
        var want = f.Length > 5 ? f[5].Split(',', StringSplitOptions.RemoveEmptyEntries).Select(Num).ToArray() : [];
        var coeffs = new double[n + 1];
        var work = new double[Cheb.MinimaxWorkLen(n)];
        int p = n + 1;
        var iv = new Interval(a, b);
        var r = f[0] switch
        {
            "exp" => Cheb.Minimax(Math.Exp, iv, 1e-8, 60, coeffs, work),
            "sin" => Cheb.Minimax(Math.Sin, iv, 1e-8, 60, coeffs, work),
            "abs" => Cheb.Minimax(Math.Abs, iv, 1e-8, 60, coeffs, work),
            "monomial" => Cheb.Minimax(x => Math.Pow(x, p), iv, 1e-8, 60, coeffs, work),
            "exp_rel" => Cheb.MinimaxWeighted(Math.Exp, x => Math.Exp(-x), iv, 1e-8, 60, coeffs, work),
            _ => throw new InvalidOperationException(line),
        };
        double slack = (1e-8 * eRef) + 5e-14;
        Check(r.LevelledError <= eRef + slack && r.MaxError >= eRef - slack, "bounds " + line);
        Check(Math.Abs(r.LevelledError - eRef) <= (2e-8 * eRef) + 5e-14, "levelled " + line);
        for (int k = 0; k < want.Length; k++)
        {
            Check(Math.Abs(coeffs[k] - want[k]) <= (1e-7 * eRef) + 5e-14, "coefficient " + k + " of " + line);
        }

        rows++;
    }

    Check(rows == 29, "rows " + rows);
    var tooLarge = Assert<ChebException>(() => Cheb.MinimaxWorkLen(51));
    Check(tooLarge.Kind == ErrorKind.TooLarge, "kind " + tooLarge.Kind);
    var bad = Assert<ChebException>(() => Cheb.Minimax(t => double.NaN, new Interval(-1, 1), 1e-8, 60, new double[3], new double[30]));
    Check(bad.Kind == ErrorKind.InvalidInput, "kind " + bad.Kind);
    var thrown = Assert<InvalidOperationException>(() => Cheb.Minimax(t => throw new InvalidOperationException("boom"), new Interval(-1, 1), 1e-8, 60, new double[3], new double[30]));
    Check(thrown.Message == "boom", "message " + thrown.Message);
    var single = Cheb.Minimax(t => MathF.Exp(t), new IntervalF32(-1, 1), 1e-3f, 60, new float[5], new float[Cheb.MinimaxWorkLen(4)]);
    Check(single.MaxError < 1e-3f, "f32 error " + single.MaxError);
    var weighted = Cheb.MinimaxWeighted(t => MathF.Exp(t), t => 1f, new IntervalF32(-1, 1), 1e-3f, 60, new float[5], new float[Cheb.MinimaxWorkLen(4)]);
    Check(weighted.MaxError < 1e-3f, "f32 weighted error " + weighted.MaxError);
}

static void Threads()
{
    var failures = new List<string>();
    var threads = Enumerable.Range(0, 4).Select(id => new Thread(() =>
    {
        try
        {
            for (int i = 0; i < 300; i++)
            {
                var c = new double[33];
                var w = new double[33];
                Cheb.FromFn(t => t * t * t + id, new Interval(-1, 1), c, w);
                double x = (i % 20) / 20.0;
                Near(Cheb.EvalSeries(c, x), (x * x * x) + id, 1e-13, "thread " + id);
            }
        }
        catch (Exception e)
        {
            lock (failures)
            {
                failures.Add(e.Message);
            }
        }
    })).ToList();
    threads.ForEach(t => t.Start());
    threads.ForEach(t => t.Join());
    Check(failures.Count == 0, string.Join("; ", failures));
}

static void LoaderMessage()
{
    string dll = typeof(Cheb).Assembly.Location;
    string self = Path.Combine(AppContext.BaseDirectory, Path.GetFileNameWithoutExtension(Environment.GetCommandLineArgs()[0]) + ".dll");
    _ = dll;
    var psi = new ProcessStartInfo(Environment.ProcessPath!, [self, "--loader-probe"])
    {
        RedirectStandardOutput = true,
        UseShellExecute = false,
    };
    psi.Environment["RICEMATH_CHEB_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-ricemath-file");
    using var p = Process.Start(psi)!;
    string output = p.StandardOutput.ReadToEnd();
    p.WaitForExit();
    Check(p.ExitCode == 0, "probe exit code " + p.ExitCode);
    Check(output.Contains("RICEMATH_CHEB_LIB", StringComparison.Ordinal) && output.Contains("ricemath_cheb_capi", StringComparison.Ordinal), "message: " + output);
}

static T Assert<T>(Action a)
    where T : Exception
{
    try
    {
        a();
    }
    catch (T e)
    {
        return e;
    }

    throw new InvalidOperationException("no " + typeof(T).Name + " thrown");
}
