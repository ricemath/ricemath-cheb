using System.Runtime.InteropServices;

namespace RiceMath.Cheb;

public static partial class Cheb
{
    static Cheb()
    {
        Loader.Install();
    }

    /// <summary>Gets the version text of the C library.</summary>
    /// <returns>The version, for example "0.1.0".</returns>
    public static unsafe string Version()
    {
        return Marshal.PtrToStringUTF8((nint)Native.RmChebVersion()) ?? string.Empty;
    }
}
