using System.Runtime.InteropServices;

namespace RiceMath.Cheb;

/// <summary>A closed range [A, B] of double numbers. A must be less than B.</summary>
/// <param name="A">The left end.</param>
/// <param name="B">The right end.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Interval(double A, double B);

/// <summary>A closed range [A, B] of float numbers. A must be less than B.</summary>
/// <param name="A">The left end.</param>
/// <param name="B">The right end.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct IntervalF32(float A, float B);

/// <summary>A value with its standard deviation (double form).</summary>
/// <param name="Value">The value.</param>
/// <param name="StdDev">The standard deviation of the value.</param>
public readonly record struct UncertainValue(double Value, double StdDev);

/// <summary>A value with its standard deviation (float form).</summary>
/// <param name="Value">The value.</param>
/// <param name="StdDev">The standard deviation of the value.</param>
public readonly record struct UncertainValueF32(float Value, float StdDev);

/// <summary>A pointer and a length, as the C library takes a slice.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NSlice
{
    public void* Ptr;
    public nuint Len;

    public NSlice(void* ptr, nuint len)
    {
        Ptr = ptr;
        Len = len;
    }
}

/// <summary>The result of <c>Minimax</c>: errors, number of solves and stop reason (0 converged, 1 rounding limit).</summary>
/// <param name="LevelledError">The levelled error, a lower bound of the best error.</param>
/// <param name="MaxError">The largest measured error, an upper bound of the best error.</param>
/// <param name="Iterations">The number of solves of the reference system.</param>
/// <param name="Status">0 for converged, 1 for the rounding limit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MinimaxResult(double LevelledError, double MaxError, nuint Iterations, int Status);

/// <summary>The result of <c>Minimax</c> in single precision.</summary>
/// <param name="LevelledError">The levelled error, a lower bound of the best error.</param>
/// <param name="MaxError">The largest measured error, an upper bound of the best error.</param>
/// <param name="Iterations">The number of solves of the reference system.</param>
/// <param name="Status">0 for converged, 1 for the rounding limit.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MinimaxResultF32(float LevelledError, float MaxError, nuint Iterations, int Status);

/// <summary>The error detail struct of the C library.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct Detail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>The function of the caller and the exception that it threw, if any.</summary>
internal sealed class CallbackState<T>
{
    private System.Runtime.ExceptionServices.ExceptionDispatchInfo? error;

    public CallbackState(Func<T, T> f)
    {
        F = f;
    }

    public Func<T, T> F { get; }

    public bool Failed => error is not null;

    public void Fail(Exception e)
    {
        error ??= System.Runtime.ExceptionServices.ExceptionDispatchInfo.Capture(e);
    }

    public void Rethrow()
    {
        error?.Throw();
    }
}

/// <summary>The C callbacks. An exception never leaves them: it is kept and the solve stops.</summary>
internal static unsafe class Callbacks
{
    [UnmanagedCallersOnly(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    public static double Call64(double t, void* ctx)
    {
        var state = (CallbackState<double>)GCHandle.FromIntPtr((nint)ctx).Target!;
        if (state.Failed)
        {
            return double.NaN;
        }

        try
        {
            return state.F(t);
        }
        catch (Exception e)
        {
            state.Fail(e);
            return double.NaN;
        }
    }

    [UnmanagedCallersOnly(CallConvs = [typeof(System.Runtime.CompilerServices.CallConvCdecl)])]
    public static float CallF32(float t, void* ctx)
    {
        var state = (CallbackState<float>)GCHandle.FromIntPtr((nint)ctx).Target!;
        if (state.Failed)
        {
            return float.NaN;
        }

        try
        {
            return state.F(t);
        }
        catch (Exception e)
        {
            state.Fail(e);
            return float.NaN;
        }
    }
}
