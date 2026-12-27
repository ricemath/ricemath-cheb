<?php

declare(strict_types=1);

use RiceMath\Cheb\Cheb;
use RiceMath\Cheb\Interval;

require __DIR__ . '/lib.php';

// Replay the files of tests/fixtures that the Java ReplayTest replays, at the same tolerances.
function replayRows(bool $f32): int
{
    $sfx = $f32 ? '_f32' : '';
    $eps = 2.0 ** ($f32 ? -23 : -52);
    $f = $f32 ? 'F32' : '';
    $call = static fn (string $name, mixed ...$args): mixed => Cheb::{$name . $f}(...$args);
    $rows = 0;
    foreach (fixtureRows('points' . $sfx) as $r) {
        $n = (int) $r['n'];
        $j = (int) $r['j'];
        $first = $r['kind'] === 'first';
        $tol = (float) $r['k'] * $eps;
        $p = $call($first ? 'chebyshevPointsFirst' : 'chebyshevPointsSecond', $n);
        $q = $call($first ? 'barycentricWeightsFirst' : 'barycentricWeightsSecond', $n);
        near($p[$j], (float) $r['x'], $tol, "points {$r['kind']} n=$n j=$j");
        near($q[$j], (float) $r['w'], $tol, "weights {$r['kind']} n=$n j=$j");
        $rows++;
    }
    foreach (fixtureRows('eval' . $sfx) as $r) {
        $tol = (float) $r['k'] * $eps * ((float) $r['csum'] + (float) $r['dterm']);
        $got = $call('evalSeriesOn', new Interval((float) $r['a'], (float) $r['b']), numbers($r['coeffs']), (float) $r['t']);
        near($got, (float) $r['o'], $tol, "eval {$r['set']} t={$r['t']}");
        $rows++;
    }
    foreach (fixtureRows('interp' . $sfx) as $r) {
        $tol = (float) $r['k'] * $eps * (float) $r['lam'];
        $name = $r['kind'] === 'first' ? 'barycentricEvalFirst' : 'barycentricEval';
        near($call($name, numbers($r['values']), (float) $r['x']), (float) $r['o'], $tol, "interp {$r['function']} x={$r['x']}");
        $rows++;
    }
    foreach (fixtureRows('coeffs' . $sfx) as $r) {
        $want = numbers($r['coeffs']);
        $tol = (float) $r['k_vc'] * $eps * (float) $r['vscale'];
        $name = $r['kind'] === 'first' ? 'valuesFirstToCoeffs' : 'valuesToCoeffs';
        $got = $call($name, numbers($r['values']));
        foreach ($want as $i => $w) {
            near($got[$i], $w, $tol, "coeffs {$r['function']} {$r['kind']} i=$i");
        }
        $rows++;
    }
    foreach (fixtureRows('calculus' . $sfx) as $r) {
        if ($r['op'] !== 'definite_integral') {
            continue;
        }
        $tol = (float) $r['k'] * (float) $r['unit'];
        $got = $call('definiteIntegral', new Interval((float) $r['a'], (float) $r['b']), numbers($r['coeffs']));
        near($got, (float) $r['o'], $tol, "definite_integral {$r['set']}");
        $rows++;
    }

    return $rows + replayUncertain($f32, $eps);
}

// The uncertain forms with a standard deviation of zero must give the plain result and a zero deviation.
function replayUncertain(bool $f32, float $eps): int
{
    $sfx = $f32 ? '_f32' : '';
    $f = $f32 ? 'F32' : '';
    $count = 0;
    foreach (fixtureRows('coeffs' . $sfx) as $r) {
        if ($r['kind'] !== 'second') {
            continue;
        }
        $want = numbers($r['coeffs']);
        $values = numbers($r['values']);
        $n = count($want);
        $zero = array_fill(0, $n, 0.0);
        $tol = (float) $r['k_vc'] * $eps * (float) $r['vscale'];
        $got = Cheb::{'valuesToCoeffsU' . $f}($values, $zero);
        $back = Cheb::{'coeffsToValuesU' . $f}($want, $zero);
        $vmax = max(array_map('abs', $values));
        for ($i = 0; $i < $n; $i++) {
            near($got->values[$i], $want[$i], $tol, "values_to_coeffs_u {$r['function']} i=$i");
            near($got->stdDev[$i], 0.0, 0.0, "values_to_coeffs_u std {$r['function']} i=$i");
            near($back->values[$i], $values[$i], $tol * $n + $eps * 8 * $vmax, "coeffs_to_values_u {$r['function']} i=$i");
            near($back->stdDev[$i], 0.0, 0.0, "coeffs_to_values_u std {$r['function']} i=$i");
        }
        $u = Cheb::{'evalSeriesU' . $f}($want, $zero, 0.25);
        near($u->value, Cheb::{'evalSeries' . $f}($want, 0.25), 0.0, "eval_series_u {$r['function']}");
        near($u->stdDev, 0.0, 0.0, "eval_series_u std {$r['function']}");
        $count += 3;
    }

    return $count;
}

runTest('replay', static function (): void {
    $rows = replayRows(false) + replayRows(true);
    check($rows > 1000, "replayed rows: $rows");
    echo "replayed $rows rows in double and float\n";
    // Functions with no replay data are named, with the reason. This is not a failure.
    $header = (string) file_get_contents(repoRoot() . '/capi/include/ricemath_cheb.h');
    $replayed = ['chebyshev_points_first', 'chebyshev_points_second', 'barycentric_weights_first',
        'barycentric_weights_second', 'eval_series_on', 'eval_series', 'barycentric_eval', 'barycentric_eval_first',
        'values_to_coeffs', 'values_first_to_coeffs', 'definite_integral', 'values_to_coeffs_u',
        'coeffs_to_values_u', 'eval_series_u'];
    $skip = exclusions((string) file_get_contents(repoRoot() . '/php/not-in-this-package.tsv'));
    $named = [];
    foreach (headerFunctions($header) as $name) {
        $base = preg_replace('/_f32$/', '', substr($name, 8));
        if (!in_array($base, $replayed, true) && !isset($skip[$name]) && !isset($named[$base])) {
            $named[$base] = true;
            echo "NO REPLAY DATA: $base: the Java replay has no rows for it; smoke_test.php calls it\n";
        }
    }
});
