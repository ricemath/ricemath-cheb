<?php

// DO NOT EDIT. Made by tools/gen_php.py from capi/include/ricemath_cheb.h.

declare(strict_types=1);

namespace RiceMath\Cheb;

/**
 * The functions of the C library. Each function ending in F32 is the float form.
 * A float form rounds in float; the result is a PHP float.
 */
final class Cheb
{
    /** Give the version text of the C library. */
    public static function version(): string
    {
        $ffi = Native::ffi();

        return $ffi->rm_cheb_version();
    }

    /** Gives the n sample points of the first kind on the interval from -1 to 1. */
    public static function chebyshevPointsFirst(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_chebyshev_points_first', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the n sample points of the first kind on the interval from -1 to 1. */
    public static function chebyshevPointsFirstF32(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_chebyshev_points_first_f32', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the n sample points of the second kind on the interval from -1 to 1. */
    public static function chebyshevPointsSecond(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_chebyshev_points_second', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the n sample points of the second kind on the interval from -1 to 1. */
    public static function chebyshevPointsSecondF32(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_chebyshev_points_second_f32', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Reads the value of a series at one point x from -1 to 1. */
    public static function evalSeries(array $coeffs, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_eval_series', [$bCoeffs->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the value of a series at one point x from -1 to 1. */
    public static function evalSeriesF32(array $coeffs, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_eval_series_f32', [$bCoeffs->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the value of a series at one point of an interval. */
    public static function evalSeriesOn(Interval $interval, array $coeffs, float $t): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_eval_series_on', [$iInterval, $bCoeffs->struct, $t, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the value of a series at one point of an interval. */
    public static function evalSeriesOnF32(Interval $interval, array $coeffs, float $t): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_eval_series_on_f32', [$iInterval, $bCoeffs->struct, $t, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Turns readings of a curve at the points of the second kind into the numbers of its series. */
    public static function valuesToCoeffs(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', \count($values), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_values_to_coeffs', [$bValues->struct, $bCoeffs->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns readings of a curve at the points of the second kind into the numbers of its series. */
    public static function valuesToCoeffsF32(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', \count($values), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_values_to_coeffs_f32', [$bValues->struct, $bCoeffs->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns the numbers of a series into readings at the points of the second kind. */
    public static function coeffsToValues(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bValues = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_coeffs_to_values', [$bCoeffs->struct, $bValues->struct], $thrown);
        return $bValues->toList();
    }

    /** Turns the numbers of a series into readings at the points of the second kind. */
    public static function coeffsToValuesF32(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bValues = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_f32', [$bCoeffs->struct, $bValues->struct], $thrown);
        return $bValues->toList();
    }

    /** Turns readings at the points of the first kind into the numbers of a series. */
    public static function valuesFirstToCoeffs(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', \count($values), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_values_first_to_coeffs', [$bValues->struct, $bCoeffs->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns readings at the points of the first kind into the numbers of a series. */
    public static function valuesFirstToCoeffsF32(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', \count($values), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_values_first_to_coeffs_f32', [$bValues->struct, $bCoeffs->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns the numbers of a series into readings at the points of the first kind. */
    public static function coeffsToValuesFirst(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bValues = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_first', [$bCoeffs->struct, $bValues->struct], $thrown);
        return $bValues->toList();
    }

    /** Turns the numbers of a series into readings at the points of the first kind. */
    public static function coeffsToValuesFirstF32(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bValues = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_first_f32', [$bCoeffs->struct, $bValues->struct], $thrown);
        return $bValues->toList();
    }

    /** Gives the weights for interpolation at the points of the first kind. */
    public static function barycentricWeightsFirst(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_barycentric_weights_first', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the weights for interpolation at the points of the first kind. */
    public static function barycentricWeightsFirstF32(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_barycentric_weights_first_f32', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the weights for interpolation at the points of the second kind. */
    public static function barycentricWeightsSecond(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_barycentric_weights_second', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the weights for interpolation at the points of the second kind. */
    public static function barycentricWeightsSecondF32(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_barycentric_weights_second_f32', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Reads the curve between the readings at the points of the second kind, at one point x. */
    public static function barycentricEval(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_barycentric_eval', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the curve between the readings at the points of the second kind, at one point x. */
    public static function barycentricEvalF32(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_barycentric_eval_f32', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the curve between the readings at the points of the first kind, at one point x. */
    public static function barycentricEvalFirst(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_barycentric_eval_first', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the curve between the readings at the points of the first kind, at one point x. */
    public static function barycentricEvalFirstF32(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_barycentric_eval_first_f32', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Gives the series of the slope of a curve. */
    public static function derivative(Interval $interval, array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_derivative', [$iInterval, $bCoeffs->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the series of the slope of a curve. */
    public static function derivativeF32(Interval $interval, array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_derivative_f32', [$iInterval, $bCoeffs->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the series of the area under a curve, from the left end. */
    public static function integral(Interval $interval, array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \count($coeffs) + 1, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_integral', [$iInterval, $bCoeffs->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the series of the area under a curve, from the left end. */
    public static function integralF32(Interval $interval, array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \count($coeffs) + 1, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_integral_f32', [$iInterval, $bCoeffs->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Tells you the total area under a curve from its left end to its right end. */
    public static function definiteIntegral(Interval $interval, array $coeffs): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_definite_integral', [$iInterval, $bCoeffs->struct, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Tells you the total area under a curve from its left end to its right end. */
    public static function definiteIntegralF32(Interval $interval, array $coeffs): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_definite_integral_f32', [$iInterval, $bCoeffs->struct, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Adds two series. */
    public static function seriesAdd(array $a, array $b): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bA = Native::input($ffi, 'double', $a, 'rm_cheb_slice');
        $bB = Native::input($ffi, 'double', $b, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \max(\count($a), \count($b)), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_add', [$bA->struct, $bB->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Adds two series. */
    public static function seriesAddF32(array $a, array $b): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bA = Native::input($ffi, 'float', $a, 'rm_cheb_slice_f32');
        $bB = Native::input($ffi, 'float', $b, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \max(\count($a), \count($b)), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_add_f32', [$bA->struct, $bB->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Multiplies two series. */
    public static function seriesMultiply(array $a, array $b): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bA = Native::input($ffi, 'double', $a, 'rm_cheb_slice');
        $bB = Native::input($ffi, 'double', $b, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \max(1, \min(Native::MAX_LEN, \count($a) + \count($b) - 1)), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_multiply', [$bA->struct, $bB->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Multiplies two series. */
    public static function seriesMultiplyF32(array $a, array $b): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bA = Native::input($ffi, 'float', $a, 'rm_cheb_slice_f32');
        $bB = Native::input($ffi, 'float', $b, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \max(1, \min(Native::MAX_LEN, \count($a) + \count($b) - 1)), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_multiply_f32', [$bA->struct, $bB->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Finds the eigenvalues of a square matrix in upper Hessenberg form. */
    public static function hessenbergEigenvalues(array $h, int $n): Eigenvalues
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bH = Native::input($ffi, 'double', $h, 'rm_cheb_slice_mut');
        $bRe = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        $bIm = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_hessenberg_eigenvalues', [$bH->struct, $n, $bRe->struct, $bIm->struct], $thrown);
        return new Eigenvalues($bRe->toList(), $bIm->toList());
    }

    /** Finds the eigenvalues of a square matrix in upper Hessenberg form. */
    public static function hessenbergEigenvaluesF32(array $h, int $n): Eigenvalues
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bH = Native::input($ffi, 'float', $h, 'rm_cheb_slice_mut_f32');
        $bRe = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        $bIm = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_hessenberg_eigenvalues_f32', [$bH->struct, $n, $bRe->struct, $bIm->struct], $thrown);
        return new Eigenvalues($bRe->toList(), $bIm->toList());
    }

    /** Turns readings into the numbers of a series with a fast cosine transform. */
    public static function valuesToCoeffsFast(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', \count($values), 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', self::fastWorkLen(\count($values)), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_values_to_coeffs_fast', [$bValues->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns readings into the numbers of a series with a fast cosine transform. */
    public static function valuesToCoeffsFastF32(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', \count($values), 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', self::fastWorkLenF32(\count($values)), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_values_to_coeffs_fast_f32', [$bValues->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns readings at the points of the first kind into the numbers of a series, with a fast transform. */
    public static function valuesFirstToCoeffsFast(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', \count($values), 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', self::fastWorkLen(\count($values)), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_values_first_to_coeffs_fast', [$bValues->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns readings at the points of the first kind into the numbers of a series, with a fast transform. */
    public static function valuesFirstToCoeffsFastF32(array $values): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', \count($values), 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', self::fastWorkLenF32(\count($values)), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_values_first_to_coeffs_fast_f32', [$bValues->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Turns the numbers of a series into readings, with a fast transform. */
    public static function coeffsToValuesFast(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bValues = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', self::fastWorkLen(\count($coeffs)), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_fast', [$bCoeffs->struct, $bValues->struct, $bWork->struct], $thrown);
        return $bValues->toList();
    }

    /** Turns the numbers of a series into readings, with a fast transform. */
    public static function coeffsToValuesFastF32(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bValues = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', self::fastWorkLenF32(\count($coeffs)), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_fast_f32', [$bCoeffs->struct, $bValues->struct, $bWork->struct], $thrown);
        return $bValues->toList();
    }

    /** Turns the numbers of a series into readings at the points of the first kind, with a fast transform. */
    public static function coeffsToValuesFirstFast(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bValues = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', self::fastWorkLen(\count($coeffs)), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_first_fast', [$bCoeffs->struct, $bValues->struct, $bWork->struct], $thrown);
        return $bValues->toList();
    }

    /** Turns the numbers of a series into readings at the points of the first kind, with a fast transform. */
    public static function coeffsToValuesFirstFastF32(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bValues = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', self::fastWorkLenF32(\count($coeffs)), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_first_fast_f32', [$bCoeffs->struct, $bValues->struct, $bWork->struct], $thrown);
        return $bValues->toList();
    }

    /** Does the work of `valuesToCoeffs` and carries the standard deviation of each reading to the result. */
    public static function valuesToCoeffsU(array $values, array $stdDev): UncertainSeries
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $bStdDev = Native::input($ffi, 'double', $stdDev, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', \count($values), 'rm_cheb_slice_mut');
        $bCoeffsStd = Native::output($ffi, 'double', \count($values), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_values_to_coeffs_u', [$bValues->struct, $bStdDev->struct, $bCoeffs->struct, $bCoeffsStd->struct], $thrown);
        return new UncertainSeries($bCoeffs->toList(), $bCoeffsStd->toList());
    }

    /** Does the work of `valuesToCoeffs` and carries the standard deviation of each reading to the result. */
    public static function valuesToCoeffsUF32(array $values, array $stdDev): UncertainSeries
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $bStdDev = Native::input($ffi, 'float', $stdDev, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', \count($values), 'rm_cheb_slice_mut_f32');
        $bCoeffsStd = Native::output($ffi, 'float', \count($values), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_values_to_coeffs_u_f32', [$bValues->struct, $bStdDev->struct, $bCoeffs->struct, $bCoeffsStd->struct], $thrown);
        return new UncertainSeries($bCoeffs->toList(), $bCoeffsStd->toList());
    }

    /** Does the work of `coeffsToValues` and carries the standard deviation of each coefficient to the result. */
    public static function coeffsToValuesU(array $coeffs, array $stdDev): UncertainSeries
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bStdDev = Native::input($ffi, 'double', $stdDev, 'rm_cheb_slice');
        $bValues = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        $bValuesStd = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_u', [$bCoeffs->struct, $bStdDev->struct, $bValues->struct, $bValuesStd->struct], $thrown);
        return new UncertainSeries($bValues->toList(), $bValuesStd->toList());
    }

    /** Does the work of `coeffsToValues` and carries the standard deviation of each coefficient to the result. */
    public static function coeffsToValuesUF32(array $coeffs, array $stdDev): UncertainSeries
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bStdDev = Native::input($ffi, 'float', $stdDev, 'rm_cheb_slice_f32');
        $bValues = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        $bValuesStd = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_coeffs_to_values_u_f32', [$bCoeffs->struct, $bStdDev->struct, $bValues->struct, $bValuesStd->struct], $thrown);
        return new UncertainSeries($bValues->toList(), $bValuesStd->toList());
    }

    /** Does the work of `evalSeries` and carries the standard deviation of each coefficient to the result. */
    public static function evalSeriesU(array $coeffs, array $stdDev, float $x): Uncertain
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bStdDev = Native::input($ffi, 'double', $stdDev, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        $oOutStd = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_eval_series_u', [$bCoeffs->struct, $bStdDev->struct, $x, $oOut, $oOutStd], $thrown);
        return new Uncertain((float) $oOut[0], (float) $oOutStd[0]);
    }

    /** Does the work of `evalSeries` and carries the standard deviation of each coefficient to the result. */
    public static function evalSeriesUF32(array $coeffs, array $stdDev, float $x): Uncertain
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bStdDev = Native::input($ffi, 'float', $stdDev, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        $oOutStd = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_eval_series_u_f32', [$bCoeffs->struct, $bStdDev->struct, $x, $oOut, $oOutStd], $thrown);
        return new Uncertain((float) $oOut[0], (float) $oOutStd[0]);
    }

    /** Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number. */
    public static function amplitudePhase(float $re, float $reStd, float $im, float $imStd): AmplitudePhase
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', 4, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_amplitude_phase', [$re, $reStd, $im, $imStd, $bOut->struct], $thrown);
        return new AmplitudePhase(...$bOut->toList());
    }

    /** Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number. */
    public static function amplitudePhaseF32(float $re, float $reStd, float $im, float $imStd): AmplitudePhase
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', 4, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_amplitude_phase_f32', [$re, $reStd, $im, $imStd, $bOut->struct], $thrown);
        return new AmplitudePhase(...$bOut->toList());
    }

    /** Gives the length of the work area that the fast transforms need for n values. */
    public static function fastWorkLen(int $n): int
    {
        $ffi = Native::ffi();
        $thrown = [];
        $oOut = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_fast_work_len', [$n, $oOut], $thrown);
        return (int) $oOut[0];
    }

    /** Gives the length of the work area that the fast transforms need for n values. */
    public static function fastWorkLenF32(int $n): int
    {
        $ffi = Native::ffi();
        $thrown = [];
        $oOut = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_fast_work_len_f32', [$n, $oOut], $thrown);
        return (int) $oOut[0];
    }

    /** Finds the places where a curve equals zero. */
    public static function roots(Interval $interval, array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $d = \max(1, \count($coeffs) - 1);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', $d, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', $d * $d + 2 * $d, 'rm_cheb_slice_mut');
        $oCount = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_roots', [$iInterval, $bCoeffs->struct, $bOut->struct, $bWork->struct, $oCount], $thrown);
        return $bOut->toList((int) $oCount[0]);
    }

    /** Finds the places where a curve equals zero. */
    public static function rootsF32(Interval $interval, array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $d = \max(1, \count($coeffs) - 1);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', $d, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', $d * $d + 2 * $d, 'rm_cheb_slice_mut_f32');
        $oCount = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_roots_f32', [$iInterval, $bCoeffs->struct, $bOut->struct, $bWork->struct, $oCount], $thrown);
        return $bOut->toList((int) $oCount[0]);
    }

    /** Reads the slope of the curve at one point x, from readings at the points of the second kind. */
    public static function barycentricDerivative(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_barycentric_derivative', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the slope of the curve at one point x, from readings at the points of the second kind. */
    public static function barycentricDerivativeF32(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_barycentric_derivative_f32', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the slope of the curve at one point x, from readings at the points of the first kind. */
    public static function barycentricDerivativeFirst(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'double', $values, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_barycentric_derivative_first', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the slope of the curve at one point x, from readings at the points of the first kind. */
    public static function barycentricDerivativeFirstF32(array $values, float $x): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bValues = Native::input($ffi, 'float', $values, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_barycentric_derivative_first_f32', [$bValues->struct, $x, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Finds the smallest and the largest value of a curve on its interval, and where they are. */
    public static function seriesExtrema(Interval $interval, array $coeffs): Extrema
    {
        $ffi = Native::ffi();
        $thrown = [];
        $d = \max(1, \count($coeffs) - 1);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', 4, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', \count($coeffs) + $d * $d + 2 * $d, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_extrema', [$iInterval, $bCoeffs->struct, $bOut->struct, $bWork->struct], $thrown);
        return new Extrema(...$bOut->toList());
    }

    /** Finds the smallest and the largest value of a curve on its interval, and where they are. */
    public static function seriesExtremaF32(Interval $interval, array $coeffs): Extrema
    {
        $ffi = Native::ffi();
        $thrown = [];
        $d = \max(1, \count($coeffs) - 1);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', 4, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', \count($coeffs) + $d * $d + 2 * $d, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_extrema_f32', [$iInterval, $bCoeffs->struct, $bOut->struct, $bWork->struct], $thrown);
        return new Extrema(...$bOut->toList());
    }

    /** Divides one series by another. */
    public static function seriesQuotient(array $a, array $b): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $m = \max(\count($a), \count($b));
        $bA = Native::input($ffi, 'double', $a, 'rm_cheb_slice');
        $bB = Native::input($ffi, 'double', $b, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', $m, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', 2 * $m, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_quotient', [$bA->struct, $bB->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Divides one series by another. */
    public static function seriesQuotientF32(array $a, array $b): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $m = \max(\count($a), \count($b));
        $bA = Native::input($ffi, 'float', $a, 'rm_cheb_slice_f32');
        $bB = Native::input($ffi, 'float', $b, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', $m, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', 2 * $m, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_quotient_f32', [$bA->struct, $bB->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Puts one series into another: f of g. */
    public static function seriesCompose(array $f, array $g): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $m = \max(\count($f), \count($g));
        $bF = Native::input($ffi, 'double', $f, 'rm_cheb_slice');
        $bG = Native::input($ffi, 'double', $g, 'rm_cheb_slice');
        $bCoeffs = Native::output($ffi, 'double', $m, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', 2 * $m, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_compose', [$bF->struct, $bG->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Puts one series into another: f of g. */
    public static function seriesComposeF32(array $f, array $g): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $m = \max(\count($f), \count($g));
        $bF = Native::input($ffi, 'float', $f, 'rm_cheb_slice_f32');
        $bG = Native::input($ffi, 'float', $g, 'rm_cheb_slice_f32');
        $bCoeffs = Native::output($ffi, 'float', $m, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', 2 * $m, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_compose_f32', [$bF->struct, $bG->struct, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Multiplies a series by the variable x. */
    public static function seriesMultiplyX(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \count($coeffs) + 1, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_multiply_x', [$bCoeffs->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Multiplies a series by the variable x. */
    public static function seriesMultiplyXF32(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \count($coeffs) + 1, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_multiply_x_f32', [$bCoeffs->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Turns the numbers of a plain polynomial (powers of x) into a Chebyshev series. */
    public static function seriesFromMonomial(array $a): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bA = Native::input($ffi, 'double', $a, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \count($a), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_from_monomial', [$bA->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Turns the numbers of a plain polynomial (powers of x) into a Chebyshev series. */
    public static function seriesFromMonomialF32(array $a): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bA = Native::input($ffi, 'float', $a, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \count($a), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_from_monomial_f32', [$bA->struct, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Turns a Chebyshev series into the numbers of a plain polynomial (powers of x). */
    public static function seriesToMonomial(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', 2 * \count($coeffs), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_series_to_monomial', [$bCoeffs->struct, $bOut->struct, $bWork->struct], $thrown);
        return $bOut->toList();
    }

    /** Turns a Chebyshev series into the numbers of a plain polynomial (powers of x). */
    public static function seriesToMonomialF32(array $coeffs): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', 2 * \count($coeffs), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_series_to_monomial_f32', [$bCoeffs->struct, $bOut->struct, $bWork->struct], $thrown);
        return $bOut->toList();
    }

    /** Reads the slope of a curve at one point of its interval. */
    public static function derivativeAt(Interval $interval, array $coeffs, float $t): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_derivative_at', [$iInterval, $bCoeffs->struct, $t, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Reads the slope of a curve at one point of its interval. */
    public static function derivativeAtF32(Interval $interval, array $coeffs, float $t): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_derivative_at_f32', [$iInterval, $bCoeffs->struct, $t, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Gives the series of the m-th slope of a curve. */
    public static function derivativeN(Interval $interval, array $coeffs, int $m): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $bOut = Native::output($ffi, 'double', \count($coeffs), 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_derivative_n', [$iInterval, $bCoeffs->struct, $m, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the series of the m-th slope of a curve. */
    public static function derivativeNF32(Interval $interval, array $coeffs, int $m): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $bOut = Native::output($ffi, 'float', \count($coeffs), 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_derivative_n_f32', [$iInterval, $bCoeffs->struct, $m, $bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Tells you the area under a curve between two points of its interval. */
    public static function integralBetween(Interval $interval, array $coeffs, float $u, float $v): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::input($ffi, 'double', $coeffs, 'rm_cheb_slice');
        $oOut = $ffi->new('double[1]');
        Native::call($ffi, 'rm_cheb_integral_between', [$iInterval, $bCoeffs->struct, $u, $v, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Tells you the area under a curve between two points of its interval. */
    public static function integralBetweenF32(Interval $interval, array $coeffs, float $u, float $v): float
    {
        $ffi = Native::ffi();
        $thrown = [];
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::input($ffi, 'float', $coeffs, 'rm_cheb_slice_f32');
        $oOut = $ffi->new('float[1]');
        Native::call($ffi, 'rm_cheb_integral_between_f32', [$iInterval, $bCoeffs->struct, $u, $v, $oOut], $thrown);
        return (float) $oOut[0];
    }

    /** Gives the weights of the Clenshaw-Curtis rule for n points. */
    public static function clenshawCurtisWeights(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_clenshaw_curtis_weights', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the weights of the Clenshaw-Curtis rule for n points. */
    public static function clenshawCurtisWeightsF32(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_clenshaw_curtis_weights_f32', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the weights of the Fejer rule for n points. */
    public static function fejerWeights(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_fejer_weights', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Gives the weights of the Fejer rule for n points. */
    public static function fejerWeightsF32(int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $bOut = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_fejer_weights_f32', [$bOut->struct], $thrown);
        return $bOut->toList();
    }

    /** Builds a series from a function, with a number of terms that you choose. */
    public static function fromFn(callable $f, Interval $interval, int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', $n, 'rm_cheb_slice_mut');
        Native::call($ffi, 'rm_cheb_from_fn', [$cF, null, $iInterval, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Builds a series from a function, with a number of terms that you choose. */
    public static function fromFnF32(callable $f, Interval $interval, int $n): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', $n, 'rm_cheb_slice_mut_f32');
        Native::call($ffi, 'rm_cheb_from_fn_f32', [$cF, null, $iInterval, $bCoeffs->struct, $bWork->struct], $thrown);
        return $bCoeffs->toList();
    }

    /** Builds a series from a function, and picks the number of terms for you. */
    public static function fromFnAdaptive(callable $f, Interval $interval, float $tol, int $capacity = 129): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::output($ffi, 'double', $capacity, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', Native::adaptiveWork($capacity), 'rm_cheb_slice_mut');
        $oLen = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_from_fn_adaptive', [$cF, null, $iInterval, $tol, $bCoeffs->struct, $bWork->struct, $oLen], $thrown);
        return $bCoeffs->toList((int) $oLen[0]);
    }

    /** Builds a series from a function, and picks the number of terms for you. */
    public static function fromFnAdaptiveF32(callable $f, Interval $interval, float $tol, int $capacity = 129): array
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::output($ffi, 'float', $capacity, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', Native::adaptiveWork($capacity), 'rm_cheb_slice_mut_f32');
        $oLen = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_from_fn_adaptive_f32', [$cF, null, $iInterval, $tol, $bCoeffs->struct, $bWork->struct, $oLen], $thrown);
        return $bCoeffs->toList((int) $oLen[0]);
    }

    /** Gives the length of the work area that `minimax` needs for a degree. */
    public static function minimaxWorkLen(int $degree): int
    {
        $ffi = Native::ffi();
        $thrown = [];
        $oLen = $ffi->new('size_t[1]');
        Native::call($ffi, 'rm_cheb_minimax_work_len', [$degree, $oLen], $thrown);
        return (int) $oLen[0];
    }

    /** Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method). */
    public static function minimax(callable $f, Interval $interval, float $tol, int $maxIter, int $degree): MinimaxResult
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::output($ffi, 'double', $degree + 1, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', self::minimaxWorkLen($degree), 'rm_cheb_slice_mut');
        $oResult = $ffi->new('rm_cheb_minimax_result *[1]');
        Native::call($ffi, 'rm_cheb_minimax', [$cF, null, $iInterval, $tol, $maxIter, $bCoeffs->struct, $bWork->struct, $oResult], $thrown);
        return new MinimaxResult($bCoeffs->toList(), (float) $oResult[0]->levelled_error, (float) $oResult[0]->max_error, (int) $oResult[0]->iterations, (int) $oResult[0]->status, $ffi->rm_cheb_status_name((int) $oResult[0]->status));
    }

    /** Finds the polynomial of a given degree with the smallest largest error on an interval (the Remez method). */
    public static function minimaxF32(callable $f, Interval $interval, float $tol, int $maxIter, int $degree): MinimaxResult
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::output($ffi, 'float', $degree + 1, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', self::minimaxWorkLen($degree), 'rm_cheb_slice_mut_f32');
        $oResult = $ffi->new('rm_cheb_minimax_result_f32 *[1]');
        Native::call($ffi, 'rm_cheb_minimax_f32', [$cF, null, $iInterval, $tol, $maxIter, $bCoeffs->struct, $bWork->struct, $oResult], $thrown);
        return new MinimaxResult($bCoeffs->toList(), (float) $oResult[0]->levelled_error, (float) $oResult[0]->max_error, (int) $oResult[0]->iterations, (int) $oResult[0]->status, $ffi->rm_cheb_status_name((int) $oResult[0]->status));
    }

    /** Does the work of `minimax` with a weight w, for a relative error. */
    public static function minimaxWeighted(callable $f, callable $w, Interval $interval, float $tol, int $maxIter, int $degree): MinimaxResult
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $cW = Native::callback($w, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval');
        $bCoeffs = Native::output($ffi, 'double', $degree + 1, 'rm_cheb_slice_mut');
        $bWork = Native::output($ffi, 'double', self::minimaxWorkLen($degree), 'rm_cheb_slice_mut');
        $oResult = $ffi->new('rm_cheb_minimax_result *[1]');
        Native::call($ffi, 'rm_cheb_minimax_weighted', [$cF, null, $cW, null, $iInterval, $tol, $maxIter, $bCoeffs->struct, $bWork->struct, $oResult], $thrown);
        return new MinimaxResult($bCoeffs->toList(), (float) $oResult[0]->levelled_error, (float) $oResult[0]->max_error, (int) $oResult[0]->iterations, (int) $oResult[0]->status, $ffi->rm_cheb_status_name((int) $oResult[0]->status));
    }

    /** Does the work of `minimax` with a weight w, for a relative error. */
    public static function minimaxWeightedF32(callable $f, callable $w, Interval $interval, float $tol, int $maxIter, int $degree): MinimaxResult
    {
        $ffi = Native::ffi();
        $thrown = [];
        $cF = Native::callback($f, $thrown);
        $cW = Native::callback($w, $thrown);
        $iInterval = Native::interval($ffi, $interval, 'rm_cheb_interval_f32');
        $bCoeffs = Native::output($ffi, 'float', $degree + 1, 'rm_cheb_slice_mut_f32');
        $bWork = Native::output($ffi, 'float', self::minimaxWorkLen($degree), 'rm_cheb_slice_mut_f32');
        $oResult = $ffi->new('rm_cheb_minimax_result_f32 *[1]');
        Native::call($ffi, 'rm_cheb_minimax_weighted_f32', [$cF, null, $cW, null, $iInterval, $tol, $maxIter, $bCoeffs->struct, $bWork->struct, $oResult], $thrown);
        return new MinimaxResult($bCoeffs->toList(), (float) $oResult[0]->levelled_error, (float) $oResult[0]->max_error, (int) $oResult[0]->iterations, (int) $oResult[0]->status, $ffi->rm_cheb_status_name((int) $oResult[0]->status));
    }
}
