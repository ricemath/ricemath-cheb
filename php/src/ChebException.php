<?php

declare(strict_types=1);

namespace RiceMath\Cheb;

/** The one exception of the package: the C library rejected an input, or the library did not load. */
final class ChebException extends \RuntimeException
{
    public function __construct(
        string $message,
        public readonly ErrorKind $kind,
        public readonly ?int $argumentPosition = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message);
    }
}
