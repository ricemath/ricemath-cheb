using System.Runtime.InteropServices;

namespace RiceMath.Cheb;

/// <summary>The routines of the library. Each routine has a double form and a float form.</summary>
public static partial class Cheb
{
    /// <summary>Calls <c>rm_cheb_chebyshev_points_first</c>.</summary>
    public static unsafe void ChebyshevPointsFirst(Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebChebyshevPointsFirst(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_chebyshev_points_first_f32</c>.</summary>
    public static unsafe void ChebyshevPointsFirst(Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebChebyshevPointsFirstF32(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_chebyshev_points_second</c>.</summary>
    public static unsafe void ChebyshevPointsSecond(Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebChebyshevPointsSecond(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_chebyshev_points_second_f32</c>.</summary>
    public static unsafe void ChebyshevPointsSecond(Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebChebyshevPointsSecondF32(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_eval_series</c>.</summary>
    public static unsafe double EvalSeries(ReadOnlySpan<double> coeffs, double x)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs)
        {
            status = Native.RmChebEvalSeries(new NSlice(coeffsP, (nuint)coeffs.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_eval_series_f32</c>.</summary>
    public static unsafe float EvalSeries(ReadOnlySpan<float> coeffs, float x)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs)
        {
            status = Native.RmChebEvalSeriesF32(new NSlice(coeffsP, (nuint)coeffs.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_eval_series_on</c>.</summary>
    public static unsafe double EvalSeriesOn(Interval interval, ReadOnlySpan<double> coeffs, double t)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs)
        {
            status = Native.RmChebEvalSeriesOn(interval, new NSlice(coeffsP, (nuint)coeffs.Length), t, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_eval_series_on_f32</c>.</summary>
    public static unsafe float EvalSeriesOn(IntervalF32 interval, ReadOnlySpan<float> coeffs, float t)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs)
        {
            status = Native.RmChebEvalSeriesOnF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), t, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_values_to_coeffs</c>.</summary>
    public static unsafe void ValuesToCoeffs(ReadOnlySpan<double> values, Span<double> coeffs)
    {
        Detail detail = default;
        int status;
        fixed (double* valuesP = values, coeffsP = coeffs)
        {
            status = Native.RmChebValuesToCoeffs(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_to_coeffs_f32</c>.</summary>
    public static unsafe void ValuesToCoeffs(ReadOnlySpan<float> values, Span<float> coeffs)
    {
        Detail detail = default;
        int status;
        fixed (float* valuesP = values, coeffsP = coeffs)
        {
            status = Native.RmChebValuesToCoeffsF32(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values</c>.</summary>
    public static unsafe void CoeffsToValues(ReadOnlySpan<double> coeffs, Span<double> values)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, valuesP = values)
        {
            status = Native.RmChebCoeffsToValues(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_f32</c>.</summary>
    public static unsafe void CoeffsToValues(ReadOnlySpan<float> coeffs, Span<float> values)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, valuesP = values)
        {
            status = Native.RmChebCoeffsToValuesF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_first_to_coeffs</c>.</summary>
    public static unsafe void ValuesFirstToCoeffs(ReadOnlySpan<double> values, Span<double> coeffs)
    {
        Detail detail = default;
        int status;
        fixed (double* valuesP = values, coeffsP = coeffs)
        {
            status = Native.RmChebValuesFirstToCoeffs(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_first_to_coeffs_f32</c>.</summary>
    public static unsafe void ValuesFirstToCoeffs(ReadOnlySpan<float> values, Span<float> coeffs)
    {
        Detail detail = default;
        int status;
        fixed (float* valuesP = values, coeffsP = coeffs)
        {
            status = Native.RmChebValuesFirstToCoeffsF32(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_first</c>.</summary>
    public static unsafe void CoeffsToValuesFirst(ReadOnlySpan<double> coeffs, Span<double> values)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, valuesP = values)
        {
            status = Native.RmChebCoeffsToValuesFirst(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_first_f32</c>.</summary>
    public static unsafe void CoeffsToValuesFirst(ReadOnlySpan<float> coeffs, Span<float> values)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, valuesP = values)
        {
            status = Native.RmChebCoeffsToValuesFirstF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_barycentric_weights_first</c>.</summary>
    public static unsafe void BarycentricWeightsFirst(Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebBarycentricWeightsFirst(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_barycentric_weights_first_f32</c>.</summary>
    public static unsafe void BarycentricWeightsFirst(Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebBarycentricWeightsFirstF32(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_barycentric_weights_second</c>.</summary>
    public static unsafe void BarycentricWeightsSecond(Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebBarycentricWeightsSecond(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_barycentric_weights_second_f32</c>.</summary>
    public static unsafe void BarycentricWeightsSecond(Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebBarycentricWeightsSecondF32(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_barycentric_eval</c>.</summary>
    public static unsafe double BarycentricEval(ReadOnlySpan<double> values, double x)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* valuesP = values)
        {
            status = Native.RmChebBarycentricEval(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_barycentric_eval_f32</c>.</summary>
    public static unsafe float BarycentricEval(ReadOnlySpan<float> values, float x)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* valuesP = values)
        {
            status = Native.RmChebBarycentricEvalF32(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_barycentric_eval_first</c>.</summary>
    public static unsafe double BarycentricEvalFirst(ReadOnlySpan<double> values, double x)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* valuesP = values)
        {
            status = Native.RmChebBarycentricEvalFirst(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_barycentric_eval_first_f32</c>.</summary>
    public static unsafe float BarycentricEvalFirst(ReadOnlySpan<float> values, float x)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* valuesP = values)
        {
            status = Native.RmChebBarycentricEvalFirstF32(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_derivative</c>.</summary>
    public static unsafe void Derivative(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebDerivative(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_derivative_f32</c>.</summary>
    public static unsafe void Derivative(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebDerivativeF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_integral</c>.</summary>
    public static unsafe void Integral(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebIntegral(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_integral_f32</c>.</summary>
    public static unsafe void Integral(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebIntegralF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_definite_integral</c>.</summary>
    public static unsafe double DefiniteIntegral(Interval interval, ReadOnlySpan<double> coeffs)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs)
        {
            status = Native.RmChebDefiniteIntegral(interval, new NSlice(coeffsP, (nuint)coeffs.Length), &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_definite_integral_f32</c>.</summary>
    public static unsafe float DefiniteIntegral(IntervalF32 interval, ReadOnlySpan<float> coeffs)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs)
        {
            status = Native.RmChebDefiniteIntegralF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_series_add</c>.</summary>
    public static unsafe void SeriesAdd(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* aP = a, bP = b, outputP = output)
        {
            status = Native.RmChebSeriesAdd(new NSlice(aP, (nuint)a.Length), new NSlice(bP, (nuint)b.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_add_f32</c>.</summary>
    public static unsafe void SeriesAdd(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* aP = a, bP = b, outputP = output)
        {
            status = Native.RmChebSeriesAddF32(new NSlice(aP, (nuint)a.Length), new NSlice(bP, (nuint)b.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_multiply</c>.</summary>
    public static unsafe void SeriesMultiply(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* aP = a, bP = b, outputP = output)
        {
            status = Native.RmChebSeriesMultiply(new NSlice(aP, (nuint)a.Length), new NSlice(bP, (nuint)b.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_multiply_f32</c>.</summary>
    public static unsafe void SeriesMultiply(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* aP = a, bP = b, outputP = output)
        {
            status = Native.RmChebSeriesMultiplyF32(new NSlice(aP, (nuint)a.Length), new NSlice(bP, (nuint)b.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_hessenberg_eigenvalues</c>.</summary>
    public static unsafe void HessenbergEigenvalues(Span<double> h, long n, Span<double> re, Span<double> im)
    {
        if (n < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(n));
        }

        Detail detail = default;
        int status;
        fixed (double* hP = h, reP = re, imP = im)
        {
            status = Native.RmChebHessenbergEigenvalues(new NSlice(hP, (nuint)h.Length), (nuint)n, new NSlice(reP, (nuint)re.Length), new NSlice(imP, (nuint)im.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_hessenberg_eigenvalues_f32</c>.</summary>
    public static unsafe void HessenbergEigenvalues(Span<float> h, long n, Span<float> re, Span<float> im)
    {
        if (n < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(n));
        }

        Detail detail = default;
        int status;
        fixed (float* hP = h, reP = re, imP = im)
        {
            status = Native.RmChebHessenbergEigenvaluesF32(new NSlice(hP, (nuint)h.Length), (nuint)n, new NSlice(reP, (nuint)re.Length), new NSlice(imP, (nuint)im.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_to_coeffs_fast</c>.</summary>
    public static unsafe void ValuesToCoeffsFast(ReadOnlySpan<double> values, Span<double> coeffs, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* valuesP = values, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebValuesToCoeffsFast(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_to_coeffs_fast_f32</c>.</summary>
    public static unsafe void ValuesToCoeffsFast(ReadOnlySpan<float> values, Span<float> coeffs, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* valuesP = values, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebValuesToCoeffsFastF32(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_first_to_coeffs_fast</c>.</summary>
    public static unsafe void ValuesFirstToCoeffsFast(ReadOnlySpan<double> values, Span<double> coeffs, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* valuesP = values, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebValuesFirstToCoeffsFast(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_first_to_coeffs_fast_f32</c>.</summary>
    public static unsafe void ValuesFirstToCoeffsFast(ReadOnlySpan<float> values, Span<float> coeffs, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* valuesP = values, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebValuesFirstToCoeffsFastF32(new NSlice(valuesP, (nuint)values.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_fast</c>.</summary>
    public static unsafe void CoeffsToValuesFast(ReadOnlySpan<double> coeffs, Span<double> values, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, valuesP = values, workP = work)
        {
            status = Native.RmChebCoeffsToValuesFast(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_fast_f32</c>.</summary>
    public static unsafe void CoeffsToValuesFast(ReadOnlySpan<float> coeffs, Span<float> values, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, valuesP = values, workP = work)
        {
            status = Native.RmChebCoeffsToValuesFastF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_first_fast</c>.</summary>
    public static unsafe void CoeffsToValuesFirstFast(ReadOnlySpan<double> coeffs, Span<double> values, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, valuesP = values, workP = work)
        {
            status = Native.RmChebCoeffsToValuesFirstFast(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_first_fast_f32</c>.</summary>
    public static unsafe void CoeffsToValuesFirstFast(ReadOnlySpan<float> coeffs, Span<float> values, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, valuesP = values, workP = work)
        {
            status = Native.RmChebCoeffsToValuesFirstFastF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(valuesP, (nuint)values.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_to_coeffs_u</c>.</summary>
    public static unsafe void ValuesToCoeffsU(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDev, Span<double> coeffs, Span<double> coeffsStd)
    {
        Detail detail = default;
        int status;
        fixed (double* valuesP = values, stdDevP = stdDev, coeffsP = coeffs, coeffsStdP = coeffsStd)
        {
            status = Native.RmChebValuesToCoeffsU(new NSlice(valuesP, (nuint)values.Length), new NSlice(stdDevP, (nuint)stdDev.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(coeffsStdP, (nuint)coeffsStd.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_values_to_coeffs_u_f32</c>.</summary>
    public static unsafe void ValuesToCoeffsU(ReadOnlySpan<float> values, ReadOnlySpan<float> stdDev, Span<float> coeffs, Span<float> coeffsStd)
    {
        Detail detail = default;
        int status;
        fixed (float* valuesP = values, stdDevP = stdDev, coeffsP = coeffs, coeffsStdP = coeffsStd)
        {
            status = Native.RmChebValuesToCoeffsUF32(new NSlice(valuesP, (nuint)values.Length), new NSlice(stdDevP, (nuint)stdDev.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(coeffsStdP, (nuint)coeffsStd.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_u</c>.</summary>
    public static unsafe void CoeffsToValuesU(ReadOnlySpan<double> coeffs, ReadOnlySpan<double> stdDev, Span<double> values, Span<double> valuesStd)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, stdDevP = stdDev, valuesP = values, valuesStdP = valuesStd)
        {
            status = Native.RmChebCoeffsToValuesU(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(stdDevP, (nuint)stdDev.Length), new NSlice(valuesP, (nuint)values.Length), new NSlice(valuesStdP, (nuint)valuesStd.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_coeffs_to_values_u_f32</c>.</summary>
    public static unsafe void CoeffsToValuesU(ReadOnlySpan<float> coeffs, ReadOnlySpan<float> stdDev, Span<float> values, Span<float> valuesStd)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, stdDevP = stdDev, valuesP = values, valuesStdP = valuesStd)
        {
            status = Native.RmChebCoeffsToValuesUF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(stdDevP, (nuint)stdDev.Length), new NSlice(valuesP, (nuint)values.Length), new NSlice(valuesStdP, (nuint)valuesStd.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_eval_series_u</c>.</summary>
    public static unsafe UncertainValue EvalSeriesU(ReadOnlySpan<double> coeffs, ReadOnlySpan<double> stdDev, double x)
    {
        double output = default;
        double outStd = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, stdDevP = stdDev)
        {
            status = Native.RmChebEvalSeriesU(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(stdDevP, (nuint)stdDev.Length), x, &output, &outStd, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return new UncertainValue(output, outStd);
    }

    /// <summary>Calls <c>rm_cheb_eval_series_u_f32</c>.</summary>
    public static unsafe UncertainValueF32 EvalSeriesU(ReadOnlySpan<float> coeffs, ReadOnlySpan<float> stdDev, float x)
    {
        float output = default;
        float outStd = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, stdDevP = stdDev)
        {
            status = Native.RmChebEvalSeriesUF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(stdDevP, (nuint)stdDev.Length), x, &output, &outStd, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return new UncertainValueF32(output, outStd);
    }

    /// <summary>Calls <c>rm_cheb_amplitude_phase</c>.</summary>
    public static unsafe void AmplitudePhase(double re, double reStd, double im, double imStd, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebAmplitudePhase(re, reStd, im, imStd, new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_amplitude_phase_f32</c>.</summary>
    public static unsafe void AmplitudePhase(float re, float reStd, float im, float imStd, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebAmplitudePhaseF32(re, reStd, im, imStd, new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_fast_work_len</c>.</summary>
    public static unsafe int FastWorkLen(long n)
    {
        if (n < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(n));
        }

        nuint output = default;
        Detail detail = default;
        int status;
        status = Native.RmChebFastWorkLen((nuint)n, &output, &detail);
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)output);
    }

    /// <summary>Calls <c>rm_cheb_fast_work_len_f32</c>.</summary>
    public static unsafe int FastWorkLenF32(long n)
    {
        if (n < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(n));
        }

        nuint output = default;
        Detail detail = default;
        int status;
        status = Native.RmChebFastWorkLenF32((nuint)n, &output, &detail);
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)output);
    }

    /// <summary>Calls <c>rm_cheb_roots</c>.</summary>
    public static unsafe int Roots(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output, Span<double> work)
    {
        nuint count = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output, workP = work)
        {
            status = Native.RmChebRoots(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), new NSlice(workP, (nuint)work.Length), &count, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)count);
    }

    /// <summary>Calls <c>rm_cheb_roots_f32</c>.</summary>
    public static unsafe int Roots(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output, Span<float> work)
    {
        nuint count = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output, workP = work)
        {
            status = Native.RmChebRootsF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), new NSlice(workP, (nuint)work.Length), &count, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)count);
    }

    /// <summary>Calls <c>rm_cheb_barycentric_derivative</c>.</summary>
    public static unsafe double BarycentricDerivative(ReadOnlySpan<double> values, double x)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* valuesP = values)
        {
            status = Native.RmChebBarycentricDerivative(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_barycentric_derivative_f32</c>.</summary>
    public static unsafe float BarycentricDerivative(ReadOnlySpan<float> values, float x)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* valuesP = values)
        {
            status = Native.RmChebBarycentricDerivativeF32(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_barycentric_derivative_first</c>.</summary>
    public static unsafe double BarycentricDerivativeFirst(ReadOnlySpan<double> values, double x)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* valuesP = values)
        {
            status = Native.RmChebBarycentricDerivativeFirst(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_barycentric_derivative_first_f32</c>.</summary>
    public static unsafe float BarycentricDerivativeFirst(ReadOnlySpan<float> values, float x)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* valuesP = values)
        {
            status = Native.RmChebBarycentricDerivativeFirstF32(new NSlice(valuesP, (nuint)values.Length), x, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_series_extrema</c>.</summary>
    public static unsafe void SeriesExtrema(Interval interval, ReadOnlySpan<double> coeffs, Span<double> output, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output, workP = work)
        {
            status = Native.RmChebSeriesExtrema(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_extrema_f32</c>.</summary>
    public static unsafe void SeriesExtrema(IntervalF32 interval, ReadOnlySpan<float> coeffs, Span<float> output, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output, workP = work)
        {
            status = Native.RmChebSeriesExtremaF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_quotient</c>.</summary>
    public static unsafe void SeriesQuotient(ReadOnlySpan<double> a, ReadOnlySpan<double> b, Span<double> coeffs, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* aP = a, bP = b, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebSeriesQuotient(new NSlice(aP, (nuint)a.Length), new NSlice(bP, (nuint)b.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_quotient_f32</c>.</summary>
    public static unsafe void SeriesQuotient(ReadOnlySpan<float> a, ReadOnlySpan<float> b, Span<float> coeffs, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* aP = a, bP = b, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebSeriesQuotientF32(new NSlice(aP, (nuint)a.Length), new NSlice(bP, (nuint)b.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_compose</c>.</summary>
    public static unsafe void SeriesCompose(ReadOnlySpan<double> f, ReadOnlySpan<double> g, Span<double> coeffs, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* fP = f, gP = g, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebSeriesCompose(new NSlice(fP, (nuint)f.Length), new NSlice(gP, (nuint)g.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_compose_f32</c>.</summary>
    public static unsafe void SeriesCompose(ReadOnlySpan<float> f, ReadOnlySpan<float> g, Span<float> coeffs, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* fP = f, gP = g, coeffsP = coeffs, workP = work)
        {
            status = Native.RmChebSeriesComposeF32(new NSlice(fP, (nuint)f.Length), new NSlice(gP, (nuint)g.Length), new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_multiply_x</c>.</summary>
    public static unsafe void SeriesMultiplyX(ReadOnlySpan<double> coeffs, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebSeriesMultiplyX(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_multiply_x_f32</c>.</summary>
    public static unsafe void SeriesMultiplyX(ReadOnlySpan<float> coeffs, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebSeriesMultiplyXF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_from_monomial</c>.</summary>
    public static unsafe void SeriesFromMonomial(ReadOnlySpan<double> a, Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* aP = a, outputP = output)
        {
            status = Native.RmChebSeriesFromMonomial(new NSlice(aP, (nuint)a.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_from_monomial_f32</c>.</summary>
    public static unsafe void SeriesFromMonomial(ReadOnlySpan<float> a, Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* aP = a, outputP = output)
        {
            status = Native.RmChebSeriesFromMonomialF32(new NSlice(aP, (nuint)a.Length), new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_to_monomial</c>.</summary>
    public static unsafe void SeriesToMonomial(ReadOnlySpan<double> coeffs, Span<double> output, Span<double> work)
    {
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output, workP = work)
        {
            status = Native.RmChebSeriesToMonomial(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_series_to_monomial_f32</c>.</summary>
    public static unsafe void SeriesToMonomial(ReadOnlySpan<float> coeffs, Span<float> output, Span<float> work)
    {
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output, workP = work)
        {
            status = Native.RmChebSeriesToMonomialF32(new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(outputP, (nuint)output.Length), new NSlice(workP, (nuint)work.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_derivative_at</c>.</summary>
    public static unsafe double DerivativeAt(Interval interval, ReadOnlySpan<double> coeffs, double t)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs)
        {
            status = Native.RmChebDerivativeAt(interval, new NSlice(coeffsP, (nuint)coeffs.Length), t, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_derivative_at_f32</c>.</summary>
    public static unsafe float DerivativeAt(IntervalF32 interval, ReadOnlySpan<float> coeffs, float t)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs)
        {
            status = Native.RmChebDerivativeAtF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), t, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_derivative_n</c>.</summary>
    public static unsafe void DerivativeN(Interval interval, ReadOnlySpan<double> coeffs, long m, Span<double> output)
    {
        if (m < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(m));
        }

        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebDerivativeN(interval, new NSlice(coeffsP, (nuint)coeffs.Length), (nuint)m, new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_derivative_n_f32</c>.</summary>
    public static unsafe void DerivativeN(IntervalF32 interval, ReadOnlySpan<float> coeffs, long m, Span<float> output)
    {
        if (m < 0)
        {
            throw new ArgumentOutOfRangeException(nameof(m));
        }

        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs, outputP = output)
        {
            status = Native.RmChebDerivativeNF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), (nuint)m, new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_integral_between</c>.</summary>
    public static unsafe double IntegralBetween(Interval interval, ReadOnlySpan<double> coeffs, double u, double v)
    {
        double output = default;
        Detail detail = default;
        int status;
        fixed (double* coeffsP = coeffs)
        {
            status = Native.RmChebIntegralBetween(interval, new NSlice(coeffsP, (nuint)coeffs.Length), u, v, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_integral_between_f32</c>.</summary>
    public static unsafe float IntegralBetween(IntervalF32 interval, ReadOnlySpan<float> coeffs, float u, float v)
    {
        float output = default;
        Detail detail = default;
        int status;
        fixed (float* coeffsP = coeffs)
        {
            status = Native.RmChebIntegralBetweenF32(interval, new NSlice(coeffsP, (nuint)coeffs.Length), u, v, &output, &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
        return output;
    }

    /// <summary>Calls <c>rm_cheb_clenshaw_curtis_weights</c>.</summary>
    public static unsafe void ClenshawCurtisWeights(Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebClenshawCurtisWeights(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_clenshaw_curtis_weights_f32</c>.</summary>
    public static unsafe void ClenshawCurtisWeights(Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebClenshawCurtisWeightsF32(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_fejer_weights</c>.</summary>
    public static unsafe void FejerWeights(Span<double> output)
    {
        Detail detail = default;
        int status;
        fixed (double* outputP = output)
        {
            status = Native.RmChebFejerWeights(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_fejer_weights_f32</c>.</summary>
    public static unsafe void FejerWeights(Span<float> output)
    {
        Detail detail = default;
        int status;
        fixed (float* outputP = output)
        {
            status = Native.RmChebFejerWeightsF32(new NSlice(outputP, (nuint)output.Length), &detail);
        }
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_from_fn</c>.</summary>
    public static unsafe void FromFn(Func<double, double> f, Interval interval, Span<double> coeffs, Span<double> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        Detail detail = default;
        int status;
        var state = new CallbackState<double>(f);
        var handle = GCHandle.Alloc(state);
        try
        {
            fixed (double* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebFromFn(&Callbacks.Call64, (void*)GCHandle.ToIntPtr(handle), interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
            }
        }
        finally
        {
            handle.Free();
        }

        state.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_from_fn_f32</c>.</summary>
    public static unsafe void FromFn(Func<float, float> f, IntervalF32 interval, Span<float> coeffs, Span<float> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        Detail detail = default;
        int status;
        var state = new CallbackState<float>(f);
        var handle = GCHandle.Alloc(state);
        try
        {
            fixed (float* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebFromFnF32(&Callbacks.CallF32, (void*)GCHandle.ToIntPtr(handle), interval, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &detail);
            }
        }
        finally
        {
            handle.Free();
        }

        state.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
    }

    /// <summary>Calls <c>rm_cheb_from_fn_adaptive</c>.</summary>
    public static unsafe int FromFnAdaptive(Func<double, double> f, Interval interval, double tol, Span<double> coeffs, Span<double> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        nuint len = default;
        Detail detail = default;
        int status;
        var state = new CallbackState<double>(f);
        var handle = GCHandle.Alloc(state);
        try
        {
            fixed (double* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebFromFnAdaptive(&Callbacks.Call64, (void*)GCHandle.ToIntPtr(handle), interval, tol, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &len, &detail);
            }
        }
        finally
        {
            handle.Free();
        }

        state.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)len);
    }

    /// <summary>Calls <c>rm_cheb_from_fn_adaptive_f32</c>.</summary>
    public static unsafe int FromFnAdaptive(Func<float, float> f, IntervalF32 interval, float tol, Span<float> coeffs, Span<float> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        nuint len = default;
        Detail detail = default;
        int status;
        var state = new CallbackState<float>(f);
        var handle = GCHandle.Alloc(state);
        try
        {
            fixed (float* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebFromFnAdaptiveF32(&Callbacks.CallF32, (void*)GCHandle.ToIntPtr(handle), interval, tol, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &len, &detail);
            }
        }
        finally
        {
            handle.Free();
        }

        state.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)len);
    }

    /// <summary>Calls <c>rm_cheb_minimax</c>: the best polynomial of degree <c>coeffs.Length - 1</c> (0 to 50). <c>work</c> needs <c>MinimaxWorkLen(degree)</c> values.</summary>
    public static unsafe MinimaxResult Minimax(Func<double, double> f, Interval interval, double tol, int maxIter, Span<double> coeffs, Span<double> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentOutOfRangeException.ThrowIfNegative(maxIter);
        MinimaxResult result = default;
        Detail detail = default;
        int status;
        var state = new CallbackState<double>(f);
        var handle = GCHandle.Alloc(state);
        try
        {
            fixed (double* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebMinimax(&Callbacks.Call64, (void*)GCHandle.ToIntPtr(handle), interval, tol, (nuint)maxIter, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &result, &detail);
            }
        }
        finally
        {
            handle.Free();
        }

        state.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_cheb_minimax_f32</c>: the best polynomial of degree <c>coeffs.Length - 1</c> (0 to 50). <c>work</c> needs <c>MinimaxWorkLen(degree)</c> values.</summary>
    public static unsafe MinimaxResultF32 Minimax(Func<float, float> f, IntervalF32 interval, float tol, int maxIter, Span<float> coeffs, Span<float> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentOutOfRangeException.ThrowIfNegative(maxIter);
        MinimaxResultF32 result = default;
        Detail detail = default;
        int status;
        var state = new CallbackState<float>(f);
        var handle = GCHandle.Alloc(state);
        try
        {
            fixed (float* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebMinimaxF32(&Callbacks.CallF32, (void*)GCHandle.ToIntPtr(handle), interval, tol, (nuint)maxIter, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &result, &detail);
            }
        }
        finally
        {
            handle.Free();
        }

        state.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_cheb_minimax_weighted</c>: the best polynomial of degree <c>coeffs.Length - 1</c> (0 to 50). <c>work</c> needs <c>MinimaxWorkLen(degree)</c> values.</summary>
    public static unsafe MinimaxResult MinimaxWeighted(Func<double, double> f, Func<double, double> w, Interval interval, double tol, int maxIter, Span<double> coeffs, Span<double> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentNullException.ThrowIfNull(w);
        ArgumentOutOfRangeException.ThrowIfNegative(maxIter);
        MinimaxResult result = default;
        Detail detail = default;
        int status;
        var state = new CallbackState<double>(f);
        var handle = GCHandle.Alloc(state);
        var wstate = new CallbackState<double>(w);
        var whandle = GCHandle.Alloc(wstate);
        try
        {
            fixed (double* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebMinimaxWeighted(&Callbacks.Call64, (void*)GCHandle.ToIntPtr(handle), &Callbacks.Call64, (void*)GCHandle.ToIntPtr(whandle), interval, tol, (nuint)maxIter, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &result, &detail);
            }
        }
        finally
        {
            handle.Free();
            whandle.Free();
        }

        state.Rethrow();
        wstate.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_cheb_minimax_weighted_f32</c>: the best polynomial of degree <c>coeffs.Length - 1</c> (0 to 50). <c>work</c> needs <c>MinimaxWorkLen(degree)</c> values.</summary>
    public static unsafe MinimaxResultF32 MinimaxWeighted(Func<float, float> f, Func<float, float> w, IntervalF32 interval, float tol, int maxIter, Span<float> coeffs, Span<float> work)
    {
        ArgumentNullException.ThrowIfNull(f);
        ArgumentNullException.ThrowIfNull(w);
        ArgumentOutOfRangeException.ThrowIfNegative(maxIter);
        MinimaxResultF32 result = default;
        Detail detail = default;
        int status;
        var state = new CallbackState<float>(f);
        var handle = GCHandle.Alloc(state);
        var wstate = new CallbackState<float>(w);
        var whandle = GCHandle.Alloc(wstate);
        try
        {
            fixed (float* coeffsP = coeffs, workP = work)
            {
                status = Native.RmChebMinimaxWeightedF32(&Callbacks.CallF32, (void*)GCHandle.ToIntPtr(handle), &Callbacks.CallF32, (void*)GCHandle.ToIntPtr(whandle), interval, tol, (nuint)maxIter, new NSlice(coeffsP, (nuint)coeffs.Length), new NSlice(workP, (nuint)work.Length), &result, &detail);
            }
        }
        finally
        {
            handle.Free();
            whandle.Free();
        }

        state.Rethrow();
        wstate.Rethrow();
        ChebException.ThrowIfFailed(status, in detail);
        return result;
    }

    /// <summary>Calls <c>rm_cheb_minimax_work_len</c>: the length of <c>work</c> for a degree (0 to 50), <c>7 (degree + 2) + 2</c>.</summary>
    public static unsafe int MinimaxWorkLen(int degree)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(degree);
        nuint len = default;
        Detail detail = default;
        int status = Native.RmChebMinimaxWorkLen((nuint)degree, &len, &detail);
        ChebException.ThrowIfFailed(status, in detail);
        return checked((int)len);
    }
}
