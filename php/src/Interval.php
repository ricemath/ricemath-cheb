<?php

declare(strict_types=1);

namespace RiceMath\Cheb;

/** An interval [a, b] of the real line, with a less than b, in the unit of your x axis. */
final readonly class Interval
{
    public function __construct(public float $a, public float $b)
    {
    }

    /** Give the interval [-1, 1]. */
    public static function unit(): self
    {
        return new self(-1.0, 1.0);
    }
}
