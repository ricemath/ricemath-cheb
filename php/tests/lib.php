<?php

declare(strict_types=1);

// Helpers of the test programs. Every PHP message (notice, warning, deprecation) stops the test.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $msg, string $file, int $line): bool {
    throw new ErrorException($msg, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

/** Give the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Stop the test with exit code 1 when the condition is false. */
function check(bool $ok, string $what): void
{
    if (!$ok) {
        throw new RuntimeException('FAIL ' . $what);
    }
}

/** Check that two numbers are at most $tol apart. */
function near(float $got, float $want, float $tol, string $what): void
{
    check(abs($got - $want) <= $tol, "$what: got $got, want $want, tolerance $tol");
}

/**
 * Read a tab separated file of tests/fixtures into a list of rows.
 *
 * @return list<array<string, string>>
 */
function fixtureRows(string $name): array
{
    $lines = file(repoRoot() . '/tests/fixtures/' . $name . '.tsv', FILE_IGNORE_NEW_LINES);
    check($lines !== false, "cannot read fixture $name");
    $head = null;
    $rows = [];
    foreach ($lines as $line) {
        if ($line === '' || $line[0] === '#' || trim($line) === '') {
            continue;
        }
        $cells = explode("\t", $line);
        if ($head === null) {
            $head = $cells;
            continue;
        }
        $rows[] = array_combine($head, array_slice($cells, 0, count($head)));
    }

    return $rows;
}

/**
 * Split a comma separated list of numbers.
 *
 * @return list<float>
 */
function numbers(string $text): array
{
    return array_map('floatval', explode(',', $text));
}

/** Run a test body; print PASS or the failure and exit with code 1 on a failure. */
function runTest(string $name, callable $body): void
{
    try {
        $body();
    } catch (Throwable $e) {
        fwrite(STDERR, $name . ': ' . $e->getMessage() . "\n" . $e->getTraceAsString() . "\n");
        exit(1);
    }
    echo "PASS $name\n";
}

/**
 * Give the function names that the C header declares.
 *
 * @return list<string>
 */
function headerFunctions(string $header): array
{
    $text = preg_replace('~/\*.*?\*/~s', '', $header) ?? '';
    preg_match_all('~\b(rm_cheb_\w+)\s*\(~', $text, $m);

    return array_values(array_unique($m[1]));
}

/**
 * Read php/not-in-this-package.tsv: function name to reason.
 *
 * @return array<string, string>
 */
function exclusions(string $tsv): array
{
    $out = [];
    foreach (explode("\n", $tsv) as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $cells = explode("\t", $line);
        check(count($cells) === 2 && trim($cells[1]) !== '', "bad line in not-in-this-package.tsv: $line");
        $out[$cells[0]] = $cells[1];
    }

    return $out;
}

/**
 * Give the functions of the header that the wrapper does not call and the file does not list.
 *
 * @return list<string>
 */
function uncovered(string $header, string $wrapper, string $tsv): array
{
    $skip = exclusions($tsv);
    $missing = [];
    foreach (headerFunctions($header) as $name) {
        if (!str_contains($wrapper, "'$name'") && !str_contains($wrapper, "$name(") && !isset($skip[$name])) {
            $missing[] = $name;
        }
    }

    return $missing;
}
