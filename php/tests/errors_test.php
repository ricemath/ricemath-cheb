<?php

declare(strict_types=1);

use RiceMath\Cheb\Cheb;
use RiceMath\Cheb\ChebException;
use RiceMath\Cheb\ErrorKind;
use RiceMath\Cheb\Interval;

require __DIR__ . '/lib.php';

/** Run a call that must fail; give the exception. */
function failure(callable $call): ChebException
{
    try {
        $call();
    } catch (ChebException $e) {
        return $e;
    }
    throw new RuntimeException('FAIL the call did not throw');
}

runTest('errors', static function (): void {
    $e = failure(static fn () => Cheb::chebyshevPointsFirst(0));
    check($e->kind === ErrorKind::EmptySlice, 'kind of an empty array: ' . $e->kind->name);
    check($e->argumentPosition === 0 && $e->field === 'out', 'position and field of the empty array');
    check(str_contains($e->getMessage(), 'EmptySlice'), 'the message names the kind');

    $e = failure(static fn () => Cheb::evalSeries([1.0, 2.0], NAN));
    check($e->kind === ErrorKind::InvalidInput, 'kind of a number that is not finite: ' . $e->kind->name);

    $e = failure(static fn () => Cheb::evalSeriesOn(new Interval(1.0, 0.0), [1.0], 0.5));
    check($e->kind === ErrorKind::InvalidInput, 'kind of a bad interval');

    $e = failure(static fn () => Cheb::chebyshevPointsFirstF32(Cheb::class === '' ? 1 : 5000));
    check($e->kind === ErrorKind::TooLarge, 'kind of a too long array: ' . $e->kind->name);
    check($e->expected !== null || $e->found !== null, 'the detail numbers of a too long array');

    $e = failure(static fn () => Cheb::seriesQuotient([1.0], [0.0]));
    check($e->kind !== ErrorKind::Load, 'a zero divisor is an error of the library');

    // An exception of your function comes out of the call unchanged.
    try {
        Cheb::fromFn(static function (float $t): float {
            throw new LogicException('stop here');
        }, Interval::unit(), 8);
        check(false, 'the exception of the function was lost');
    } catch (LogicException $e) {
        check($e->getMessage() === 'stop here', 'the exception of the function changed');
    }
    // A function that gives a number that is not finite is an error of the library.
    $e = failure(static fn () => Cheb::fromFn(static fn (float $t): float => INF, Interval::unit(), 8));
    check($e->kind === ErrorKind::InvalidInput, 'kind of a function that gives INF');
    check(ErrorKind::fromNumber(77) === ErrorKind::UnknownError, 'an unknown number gives UnknownError');
});
