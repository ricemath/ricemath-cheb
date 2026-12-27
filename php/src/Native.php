<?php

declare(strict_types=1);

namespace RiceMath\Cheb;

/** Load the C library and call it. This class is for the package, not for users. */
final class Native
{
    public const MAX_LEN = 4097;

    private static ?\FFI $ffi = null;

    /** Give the FFI object of the C library; load it at the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi === null) {
            self::$ffi = self::load(self::candidates());
        }

        return self::$ffi;
    }

    /** Forget the loaded library. The tests use it. */
    public static function reset(): void
    {
        self::$ffi = null;
    }

    /**
     * Give the places that the loader tries, in order.
     *
     * @return list<string>
     */
    public static function candidates(?string $env = null, ?string $libDir = null): array
    {
        $file = match (\PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_cheb_capi.dylib',
            'Windows' => 'ricemath_cheb_capi.dll',
            default => 'libricemath_cheb_capi.so',
        };
        $list = [];
        $env ??= \getenv('RICEMATH_CHEB_LIB');
        if (\is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = ($libDir ?? \dirname(__DIR__) . '/lib') . '/' . $file;
        $list[] = $file;

        return $list;
    }

    /**
     * Load the first library of the list that works.
     *
     * @param list<string> $candidates
     */
    public static function load(array $candidates): \FFI
    {
        $declarations = \file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new ChebException('cannot read declarations.h', ErrorKind::Load);
        }
        $tried = [];
        foreach ($candidates as $path) {
            if (\str_contains($path, '/') && !\is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        $text = 'cannot load the C library ricemath_cheb_capi. Tried, in order: ' . \implode('; ', $tried)
            . '. Set RICEMATH_CHEB_LIB to the file, or put it in php/lib/. Check that ffi.enable is 1 or preload.';
        throw new ChebException($text, ErrorKind::Load);
    }

    /**
     * Make a C array from a PHP list and the slice struct that points to it.
     *
     * @param array<array-key, int|float> $values
     */
    public static function input(\FFI $ffi, string $ctype, array $values, string $struct): Buf
    {
        $n = \count($values);
        $data = $ffi->new($ctype . '[' . \max(1, $n) . ']');
        $i = 0;
        foreach ($values as $v) {
            $data[$i++] = (float) $v;
        }

        return self::wrap($ffi, $ctype, $data, $n, $struct);
    }

    /** Make an empty C array of a given length and the slice struct that points to it. */
    public static function output(\FFI $ffi, string $ctype, int $n, string $struct): Buf
    {
        if ($n < 0) {
            throw new ChebException('a length is negative: ' . $n, ErrorKind::InvalidInput);
        }
        $data = $ffi->new($ctype . '[' . \max(1, $n) . ']');

        return self::wrap($ffi, $ctype, $data, $n, $struct);
    }

    private static function wrap(\FFI $ffi, string $ctype, \FFI\CData $data, int $n, string $struct): Buf
    {
        $slice = $ffi->new($struct);
        $slice->ptr = $ffi->cast($ctype . ' *', $data);
        $slice->len = $n;

        return new Buf($data, $slice, $n);
    }

    /** Make the C struct of an interval. */
    public static function interval(\FFI $ffi, Interval $interval, string $struct): \FFI\CData
    {
        $s = $ffi->new($struct);
        $s->a = $interval->a;
        $s->b = $interval->b;

        return $s;
    }

    /**
     * Wrap a PHP function for the library. An exception of the function is kept in $thrown.
     *
     * @param array<int, \Throwable> $thrown
     */
    public static function callback(callable $f, array &$thrown): \Closure
    {
        return static function (float $t, mixed $ctx) use ($f, &$thrown): float {
            try {
                return (float) $f($t);
            } catch (\Throwable $e) {
                $thrown[] = $e;

                return \NAN;
            }
        };
    }

    /**
     * Call a C function and turn a status number into an exception.
     *
     * @param list<mixed> $args
     * @param array<int, \Throwable> $thrown
     */
    public static function call(\FFI $ffi, string $name, array $args, array &$thrown = []): void
    {
        $detail = $ffi->new('rm_cheb_error_detail');
        $args[] = \FFI::addr($detail);
        $code = $ffi->$name(...$args);
        if ($thrown !== []) {
            throw $thrown[0];
        }
        if ($code !== 0) {
            throw self::exception($code, $detail);
        }
    }

    private static function exception(int $code, \FFI\CData $d): ChebException
    {
        $kind = ErrorKind::fromNumber($code & 0xFF);
        $pos = ($code >> 8) > 0 ? ($code >> 8) - 1 : null;
        $set = (int) $d->set;
        $field = \FFI::string($d->field);
        $reason = \FFI::string($d->reason);
        $text = $kind->name . ($field !== '' ? ' at ' . $field : '')
            . ($pos !== null ? ' (argument ' . $pos . ')' : '')
            . ($reason !== '' ? ': ' . $reason : '');

        return new ChebException(
            $text,
            $kind,
            $pos,
            $field,
            $reason,
            ($set & 1) !== 0 ? (int) $d->expected : null,
            ($set & 2) !== 0 ? (int) $d->found : null,
            ($set & 4) !== 0 ? (int) $d->index : null,
            ($set & 8) !== 0 ? (float) $d->expected_value : null,
            ($set & 16) !== 0 ? (float) $d->found_value : null,
        );
    }

    /** Give the work length that adaptive construction needs for a capacity: 17, 33, 65, and so on. */
    public static function adaptiveWork(int $capacity): int
    {
        $size = 17;
        while ($size * 2 - 1 <= \min($capacity, self::MAX_LEN)) {
            $size = $size * 2 - 1;
        }

        return $size;
    }

    /** Give a C string that the library owns as a PHP string. */
    public static function text(\FFI\CData $s): string
    {
        return \FFI::string($s);
    }
}
