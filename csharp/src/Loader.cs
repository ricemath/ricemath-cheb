using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Cheb;

/// <summary>Finds the C library: the file of RICEMATH_CHEB_LIB, then the package, then the system.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_CHEB_LIB";
    private const string Name = "ricemath_cheb_capi";
    private static readonly object Gate = new();
    private static bool installed;

    internal static string FileName
    {
        get
        {
            if (OperatingSystem.IsWindows())
            {
                return Name + ".dll";
            }

            return OperatingSystem.IsMacOS() ? "lib" + Name + ".dylib" : "lib" + Name + ".so";
        }
    }

    internal static void Install()
    {
        lock (Gate)
        {
            if (installed)
            {
                return;
            }

            NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);
            installed = true;
        }
    }

    private static string RuntimeId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
        return os + "-" + arch;
    }

    private static nint Resolve(string libraryName, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (libraryName != Name)
        {
            return 0;
        }

        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out nint h))
            {
                return h;
            }

            throw new DllNotFoundException($"The file named by {Variable} cannot be loaded: {env}. The expected file name is {FileName}.");
        }

        string baseDir = Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory;
        string[] candidates =
        [
            Path.Combine(baseDir, "runtimes", RuntimeId(), "native", FileName),
            Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeId(), "native", FileName),
            Path.Combine(AppContext.BaseDirectory, FileName),
        ];
        foreach (string c in candidates)
        {
            if (File.Exists(c) && NativeLibrary.TryLoad(c, out nint h))
            {
                return h;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out nint s))
        {
            return s;
        }

        throw new DllNotFoundException($"The C library is not found. Set the environment variable {Variable} to the path of the file {FileName}, or put that file in the folder of the program.");
    }
}
