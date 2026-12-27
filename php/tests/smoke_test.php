<?php

declare(strict_types=1);

use RiceMath\Cheb\Cheb;
use RiceMath\Cheb\Interval;

require __DIR__ . '/lib.php';

// Call each function that the replay does not cover, in double and in float, and check a known result.
runTest('smoke', static function (): void {
    check(Cheb::version() !== '', 'version');
    $iv = new Interval(-1.0, 1.0);
    $sq = [0.5, 0.0, 0.5]; // x squared
    foreach (['' => 1e-12, 'F32' => 1e-5] as $f => $tol) {
        $c = static fn (string $name, mixed ...$a): mixed => Cheb::{$name . $f}(...$a);
        $w = $c('clenshawCurtisWeights', 5);
        near(array_sum($w), 2.0, $tol * 10, "clenshaw curtis sum $f");
        near(array_sum($c('fejerWeights', 5)), 2.0, $tol * 10, "fejer sum $f");
        near($c('derivativeAt', $iv, $sq, 0.5), 1.0, $tol, "derivative_at $f");
        near($c('integralBetween', $iv, $sq, -1.0, 1.0), 2 / 3, $tol, "integral_between $f");
        near($c('barycentricDerivative', [1.0, 0.0, 1.0], 0.5), 1.0, $tol * 10, "barycentric_derivative $f");
        near($c('barycentricDerivativeFirst', [1.0, 1.0, 1.0], 0.5), 0.0, $tol * 10, "barycentric_derivative_first $f");
        $d = $c('derivative', $iv, $sq);
        near($d[1], 2.0, $tol, "derivative $f");
        $i = $c('integral', $iv, $sq);
        check(count($i) === 4, "integral length $f");
        $dn = $c('derivativeN', $iv, $sq, 2);
        near($dn[0], 2.0, $tol, "derivative_n $f");
        $v = $c('coeffsToValues', $sq);
        near($v[0], 1.0, $tol, "coeffs_to_values $f");
        $v1 = $c('coeffsToValuesFirst', $sq);
        check(count($v1) === 3, "coeffs_to_values_first $f");
        $m = $c('seriesMultiply', [1.0, 1.0], [1.0, 1.0]);
        near($m[0], 1.5, $tol, "series_multiply $f");
        near($c('seriesAdd', [1.0], [1.0, 2.0])[1], 2.0, $tol, "series_add $f");
        near($c('seriesMultiplyX', [1.0])[1], 1.0, $tol, "series_multiply_x $f");
        near($c('seriesFromMonomial', [0.0, 0.0, 1.0])[2], 0.5, $tol, "series_from_monomial $f");
        near($c('seriesToMonomial', $sq)[2], 1.0, $tol, "series_to_monomial $f");
        near($c('seriesQuotient', [1.0, 0.0, 0.0], [1.0, 0.0, 0.0])[0], 1.0, $tol, "series_quotient $f");
        near($c('seriesCompose', [0.0, 1.0], [0.0, 1.0])[1], 1.0, $tol, "series_compose $f");
        $x = $c('seriesExtrema', $iv, $sq);
        near($x->minValue, 0.0, $tol, "series_extrema min $f");
        near($x->maxValue, 1.0, $tol, "series_extrema max $f");
        $r = $c('roots', $iv, [0.0, 1.0]);
        check(count($r) === 1 && abs($r[0]) < $tol, "roots $f");
        $e = $c('hessenbergEigenvalues', [2.0, 0.0, 0.0, 3.0], 2);
        near($e->re[1], 3.0, $tol, "hessenberg $f");
        $ap = $c('amplitudePhase', 3.0, 0.0, 4.0, 0.0);
        near($ap->amplitude, 5.0, $tol * 10, "amplitude $f");
        check($c('fastWorkLen', 3) > 0, "fast_work_len $f");
        foreach (['valuesToCoeffsFast', 'valuesFirstToCoeffsFast', 'coeffsToValuesFast', 'coeffsToValuesFirstFast'] as $n) {
            check(count($c($n, [1.0, 0.0, 1.0])) === 3, "$n $f");
        }
        $a = $c('fromFn', static fn (float $t): float => $t * $t, $iv, 3);
        near($a[2], 0.5, $tol * 10, "from_fn $f");
        $ad = $c('fromFnAdaptive', static fn (float $t): float => $t * $t, $iv, $tol, 129);
        check(count($ad) >= 3 && count($ad) < 129, "from_fn_adaptive length $f");
        check($c('minimaxWorkLen', 3) > 0, "minimax_work_len $f");
        $mm = $c('minimax', static fn (float $t): float => $t * $t * $t, $iv, 1e-3, 20, 1);
        check(count($mm->coefficients) === 2 && $mm->statusName !== '', "minimax $f");
        $mw = $c('minimaxWeighted', static fn (float $t): float => $t * $t * $t, static fn (float $t): float => 1.0, $iv, 1e-3, 20, 1);
        check($mw->levelledError > 0, "minimax_weighted $f");
        $z = [0.0, 0.0, 0.0];
        $u = $c('evalSeriesU', $sq, $z, 0.5);
        near($u->value, -0.0 + 0.5 * 0.5 * 0 + (0.5 + 0.5 * (2 * 0.25 - 1)), $tol, "eval_series_u $f");
    }
});
