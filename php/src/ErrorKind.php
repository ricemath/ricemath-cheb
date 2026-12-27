<?php

declare(strict_types=1);

namespace RiceMath\Cheb;

/** The kind of an error of the C library, or Load when the library file cannot be loaded. */
enum ErrorKind: int
{
    case Load = 0;
    case InvalidInput = 1;
    case TooLarge = 2;
    case LengthMismatch = 3;
    case SliceTooShort = 4;
    case EmptySlice = 5;
    case NoConvergence = 6;
    case NullPointer = 7;
    case Panic = 8;
    case UnknownError = 9;

    /** Give the kind for a number of the C library; a number that is not known gives UnknownError. */
    public static function fromNumber(int $number): self
    {
        return self::tryFrom($number) ?? self::UnknownError;
    }
}
