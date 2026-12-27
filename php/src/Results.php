<?php

declare(strict_types=1);

namespace RiceMath\Cheb;

/** A value with its standard deviation, both in the unit of the value. */
final readonly class Uncertain
{
    public function __construct(public float $value, public float $stdDev)
    {
    }
}

/**
 * A list of values with a list of standard deviations of the same length.
 *
 * @phpstan-type FloatList list<float>
 */
final readonly class UncertainSeries
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDev
     */
    public function __construct(public array $values, public array $stdDev)
    {
    }
}

/** The size and the angle of a complex number, with their standard deviations. */
final readonly class AmplitudePhase
{
    public function __construct(
        public float $amplitude,
        public float $amplitudeStd,
        public float $phase,
        public float $phaseStd,
    ) {
    }
}

/** The smallest and the largest value of a series on its interval, with the places. */
final readonly class Extrema
{
    public function __construct(
        public float $minLocation,
        public float $minValue,
        public float $maxLocation,
        public float $maxValue,
    ) {
    }
}

/** The eigenvalues of a matrix: real parts and imaginary parts. */
final readonly class Eigenvalues
{
    /**
     * @param list<float> $re
     * @param list<float> $im
     */
    public function __construct(public array $re, public array $im)
    {
    }
}

/** The result of a minimax call: the coefficients, the errors, the steps and the stop reason. */
final readonly class MinimaxResult
{
    /** @param list<float> $coefficients */
    public function __construct(
        public array $coefficients,
        public float $levelledError,
        public float $maxError,
        public int $iterations,
        public int $status,
        public string $statusName,
    ) {
    }
}

/** A C array and the C struct that points to it. The object keeps the array alive. */
final readonly class Buf
{
    public function __construct(public \FFI\CData $data, public \FFI\CData $struct, public int $length)
    {
    }

    /**
     * Copy the first values of the C array into a PHP list.
     *
     * @return list<float>
     */
    public function toList(?int $count = null): array
    {
        $n = \min($count ?? $this->length, $this->length);
        $out = [];
        for ($i = 0; $i < $n; $i++) {
            $out[] = (float) $this->data[$i];
        }

        return $out;
    }
}
