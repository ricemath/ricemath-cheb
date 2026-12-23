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
