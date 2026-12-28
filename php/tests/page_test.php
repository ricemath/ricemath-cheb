<?php

declare(strict_types=1);

require __DIR__ . '/lib.php';

// Check the page php/README.md: no "in preparation" mark, the table and the example with its output.
runTest('page', static function (): void {
    $root = repoRoot();
    $page = (string) file_get_contents($root . '/php/README.md');
    check(!str_contains($page, 'package: in preparation'), 'the page still has the in preparation mark');
    foreach (['## Install', '## Quick start', '## Errors', '## Functions', '## Release notes', 'ffi.enable', 'opcache.preload'] as $word) {
        check(str_contains($page, $word), "the page lacks $word");
    }
    foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $word) {
        check(!str_contains($page, $word), "the page must not say $word");
    }

    // Each method of the wrapper has its name in the table.
    $table = substr($page, (int) strpos($page, '<!-- functions-table:begin -->'), (int) strpos($page, '<!-- functions-table:end -->'));
    check($table !== '', 'the page has no function table');
    preg_match_all('/public static function (\w+)\(/', (string) file_get_contents($root . '/php/src/Cheb.php'), $m);
    check($m[1] !== [], 'the wrapper has no method');
    foreach ($m[1] as $name) {
        $base = preg_replace('/F32$/', '', $name);
        check(str_contains($table, "`$base`"), "the table has no line for $base");
    }

    // The example and its output come from the page.
    check(preg_match('/```php\n(.*?)```\n\nOutput:\n\n```text\n(.*?)```/s', $page, $parts) === 1, 'the page has no example with output');
    $code = str_replace(
        "require __DIR__ . '/vendor/autoload.php';",
        'require ' . var_export($root . '/php/src/autoload.php', true) . ';',
        $parts[1],
    );
    check($code !== $parts[1], 'the example does not load the package with the expected line');
    $dir = $root . '/target/php';
    is_dir($dir) || mkdir($dir, 0o777, true);
    file_put_contents($dir . '/example.php', $code);
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=E_ALL -d display_errors=1 ' . escapeshellarg($dir . '/example.php') . ' 2>&1';
    $out = (string) shell_exec($cmd);
    if (getenv('PAGE_PRINT_OUTPUT') !== false) {
        echo $out;
    }
    check($out === $parts[2], "the example output differs from the page.\n--- got\n$out--- page\n{$parts[2]}");
});
