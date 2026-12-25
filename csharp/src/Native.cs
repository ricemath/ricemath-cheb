using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Cheb;

/// <summary>The functions of the C library, one for one.</summary>
internal static unsafe partial class Native
{
    private const string Lib = "ricemath_cheb_capi";

    [LibraryImport(Lib, EntryPoint = "rm_cheb_chebyshev_points_first")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebChebyshevPointsFirst(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_chebyshev_points_first_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebChebyshevPointsFirstF32(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_chebyshev_points_second")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebChebyshevPointsSecond(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_chebyshev_points_second_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebChebyshevPointsSecondF32(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_eval_series")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebEvalSeries(NSlice coeffs, double x, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_eval_series_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebEvalSeriesF32(NSlice coeffs, float x, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_eval_series_on")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebEvalSeriesOn(Interval interval, NSlice coeffs, double t, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_eval_series_on_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebEvalSeriesOnF32(IntervalF32 interval, NSlice coeffs, float t, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_to_coeffs")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesToCoeffs(NSlice values, NSlice coeffs, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_to_coeffs_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesToCoeffsF32(NSlice values, NSlice coeffs, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValues(NSlice coeffs, NSlice values, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesF32(NSlice coeffs, NSlice values, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_first_to_coeffs")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesFirstToCoeffs(NSlice values, NSlice coeffs, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_first_to_coeffs_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesFirstToCoeffsF32(NSlice values, NSlice coeffs, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_first")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesFirst(NSlice coeffs, NSlice values, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_first_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesFirstF32(NSlice coeffs, NSlice values, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_weights_first")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricWeightsFirst(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_weights_first_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricWeightsFirstF32(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_weights_second")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricWeightsSecond(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_weights_second_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricWeightsSecondF32(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_eval")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricEval(NSlice values, double x, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_eval_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricEvalF32(NSlice values, float x, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_eval_first")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricEvalFirst(NSlice values, double x, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_eval_first_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricEvalFirstF32(NSlice values, float x, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_derivative")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDerivative(Interval interval, NSlice coeffs, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_derivative_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDerivativeF32(IntervalF32 interval, NSlice coeffs, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_integral")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebIntegral(Interval interval, NSlice coeffs, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_integral_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebIntegralF32(IntervalF32 interval, NSlice coeffs, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_definite_integral")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDefiniteIntegral(Interval interval, NSlice coeffs, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_definite_integral_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDefiniteIntegralF32(IntervalF32 interval, NSlice coeffs, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_add")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesAdd(NSlice a, NSlice b, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_add_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesAddF32(NSlice a, NSlice b, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_multiply")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesMultiply(NSlice a, NSlice b, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_multiply_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesMultiplyF32(NSlice a, NSlice b, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_hessenberg_eigenvalues")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebHessenbergEigenvalues(NSlice h, nuint n, NSlice re, NSlice im, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_hessenberg_eigenvalues_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebHessenbergEigenvaluesF32(NSlice h, nuint n, NSlice re, NSlice im, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_to_coeffs_fast")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesToCoeffsFast(NSlice values, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_to_coeffs_fast_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesToCoeffsFastF32(NSlice values, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_first_to_coeffs_fast")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesFirstToCoeffsFast(NSlice values, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_first_to_coeffs_fast_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesFirstToCoeffsFastF32(NSlice values, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_fast")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesFast(NSlice coeffs, NSlice values, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_fast_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesFastF32(NSlice coeffs, NSlice values, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_first_fast")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesFirstFast(NSlice coeffs, NSlice values, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_first_fast_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesFirstFastF32(NSlice coeffs, NSlice values, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_to_coeffs_u")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesToCoeffsU(NSlice values, NSlice stdDev, NSlice coeffs, NSlice coeffsStd, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_values_to_coeffs_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebValuesToCoeffsUF32(NSlice values, NSlice stdDev, NSlice coeffs, NSlice coeffsStd, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_u")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesU(NSlice coeffs, NSlice stdDev, NSlice values, NSlice valuesStd, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_coeffs_to_values_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebCoeffsToValuesUF32(NSlice coeffs, NSlice stdDev, NSlice values, NSlice valuesStd, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_eval_series_u")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebEvalSeriesU(NSlice coeffs, NSlice stdDev, double x, double* output, double* outStd, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_eval_series_u_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebEvalSeriesUF32(NSlice coeffs, NSlice stdDev, float x, float* output, float* outStd, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_amplitude_phase")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebAmplitudePhase(double re, double reStd, double im, double imStd, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_amplitude_phase_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebAmplitudePhaseF32(float re, float reStd, float im, float imStd, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_fast_work_len")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFastWorkLen(nuint n, nuint* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_fast_work_len_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFastWorkLenF32(nuint n, nuint* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_roots")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebRoots(Interval interval, NSlice coeffs, NSlice output, NSlice work, nuint* count, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_roots_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebRootsF32(IntervalF32 interval, NSlice coeffs, NSlice output, NSlice work, nuint* count, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_derivative")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricDerivative(NSlice values, double x, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_derivative_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricDerivativeF32(NSlice values, float x, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_derivative_first")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricDerivativeFirst(NSlice values, double x, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_barycentric_derivative_first_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebBarycentricDerivativeFirstF32(NSlice values, float x, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_extrema")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesExtrema(Interval interval, NSlice coeffs, NSlice output, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_extrema_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesExtremaF32(IntervalF32 interval, NSlice coeffs, NSlice output, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_quotient")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesQuotient(NSlice a, NSlice b, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_quotient_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesQuotientF32(NSlice a, NSlice b, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_compose")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesCompose(NSlice f, NSlice g, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_compose_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesComposeF32(NSlice f, NSlice g, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_multiply_x")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesMultiplyX(NSlice coeffs, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_multiply_x_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesMultiplyXF32(NSlice coeffs, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_from_monomial")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesFromMonomial(NSlice a, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_from_monomial_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesFromMonomialF32(NSlice a, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_to_monomial")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesToMonomial(NSlice coeffs, NSlice output, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_series_to_monomial_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebSeriesToMonomialF32(NSlice coeffs, NSlice output, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_derivative_at")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDerivativeAt(Interval interval, NSlice coeffs, double t, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_derivative_at_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDerivativeAtF32(IntervalF32 interval, NSlice coeffs, float t, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_derivative_n")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDerivativeN(Interval interval, NSlice coeffs, nuint m, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_derivative_n_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebDerivativeNF32(IntervalF32 interval, NSlice coeffs, nuint m, NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_integral_between")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebIntegralBetween(Interval interval, NSlice coeffs, double u, double v, double* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_integral_between_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebIntegralBetweenF32(IntervalF32 interval, NSlice coeffs, float u, float v, float* output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_clenshaw_curtis_weights")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebClenshawCurtisWeights(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_clenshaw_curtis_weights_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebClenshawCurtisWeightsF32(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_fejer_weights")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFejerWeights(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_fejer_weights_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFejerWeightsF32(NSlice output, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_from_fn")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFromFn(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, Interval interval, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_from_fn_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFromFnF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, IntervalF32 interval, NSlice coeffs, NSlice work, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_from_fn_adaptive")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFromFnAdaptive(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, Interval interval, double tol, NSlice coeffs, NSlice work, nuint* len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_from_fn_adaptive_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebFromFnAdaptiveF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, IntervalF32 interval, float tol, NSlice coeffs, NSlice work, nuint* len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_minimax_work_len")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebMinimaxWorkLen(nuint degree, nuint* len, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_minimax")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebMinimax(delegate* unmanaged[Cdecl]<double, void*, double> f, void* ctx, Interval interval, double tol, nuint maxIter, NSlice coeffs, NSlice work, MinimaxResult* result, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_minimax_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebMinimaxF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* ctx, IntervalF32 interval, float tol, nuint maxIter, NSlice coeffs, NSlice work, MinimaxResultF32* result, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_minimax_weighted")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebMinimaxWeighted(delegate* unmanaged[Cdecl]<double, void*, double> f, void* fctx, delegate* unmanaged[Cdecl]<double, void*, double> w, void* wctx, Interval interval, double tol, nuint maxIter, NSlice coeffs, NSlice work, MinimaxResult* result, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_minimax_weighted_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int RmChebMinimaxWeightedF32(delegate* unmanaged[Cdecl]<float, void*, float> f, void* fctx, delegate* unmanaged[Cdecl]<float, void*, float> w, void* wctx, IntervalF32 interval, float tol, nuint maxIter, NSlice coeffs, NSlice work, MinimaxResultF32* result, Detail* detail);

    [LibraryImport(Lib, EntryPoint = "rm_cheb_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial byte* RmChebVersion();
}
