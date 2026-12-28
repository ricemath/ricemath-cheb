<?php

declare(strict_types=1);

use RiceMath\Cheb\ChebException;
use RiceMath\Cheb\ErrorKind;
use RiceMath\Cheb\Native;

require __DIR__ . '/lib.php';

/** Run a PHP snippet in a new process with a given environment; give its output. */
function inNewProcess(string $code, string $lib, string $ffiEnable): string
{
    $cmd = 'RICEMATH_CHEB_LIB=' . escapeshellarg($lib) . ' ' . escapeshellarg(PHP_BINARY)
        . ' -d ffi.enable=' . $ffiEnable . ' -d error_reporting=E_ALL -d display_errors=1 -r '
        . escapeshellarg('require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';' . $code) . ' 2>&1';

    return (string) shell_exec($cmd);
}

runTest('loader', static function (): void {
    $built = getenv('RICEMATH_CHEB_LIB');
    check(is_string($built) && is_file($built), 'RICEMATH_CHEB_LIB must name the built library for this test');

    // The order: the variable, then php/lib/, then the system search.
    $list = Native::candidates('/x/env.so', '/x/lib');
    check($list[0] === '/x/env.so', 'the variable comes first');
    check(str_starts_with($list[1], '/x/lib/'), 'php/lib/ comes second');
    check(!str_contains($list[2], '/'), 'the system search comes last');
    check(count(Native::candidates('', '/x/lib')) === 2, 'an empty variable is not tried');

    // A library in a folder that stands in for php/lib/.
    $dir = sys_get_temp_dir() . '/cheb-loader-' . getmypid();
    mkdir($dir);
    $copy = $dir . '/' . basename(Native::candidates('', $dir)[0]);
    copy($built, $copy);
    $ffi = Native::load(['/no/such/file.so', ...Native::candidates('', $dir)]);
    check($ffi->rm_cheb_version() !== '', 'the library of the folder loads');
    unlink($copy);
    rmdir($dir);

    // Nothing loads: the exception names what was tried.
    try {
        Native::load(['/no/such/file.so', '/no/such/dir/lib.so']);
        check(false, 'a missing library did not throw');
    } catch (ChebException $e) {
        check($e->kind === ErrorKind::Load, 'kind Load');
        foreach (['/no/such/file.so', '/no/such/dir/lib.so', 'RICEMATH_CHEB_LIB', 'ffi.enable'] as $word) {
            check(str_contains($e->getMessage(), $word), "the message names $word: " . $e->getMessage());
        }
    }

    // A new process: a wrong variable value, and ffi.enable off.
    $out = inNewProcess('try { RiceMath\Cheb\Cheb::version(); } catch (Throwable $e) { echo get_class($e), "|", $e->getMessage(); }', '/no/such/lib.so', '1');
    check(str_contains($out, 'ChebException') && str_contains($out, '/no/such/lib.so'), "wrong variable: $out");
    check(!str_contains($out, 'Deprecated') && !str_contains($out, 'Warning'), "PHP message: $out");
    $out = inNewProcess('try { RiceMath\Cheb\Cheb::version(); } catch (Throwable $e) { echo get_class($e), "|", $e->getMessage(); }', $built, '0');
    check(str_contains($out, 'ChebException') && str_contains($out, 'ffi.enable'), "ffi.enable off: $out");
    $out = inNewProcess('echo RiceMath\Cheb\Cheb::version();', $built, '1');
    check($out !== '' && !str_contains($out, 'Fatal') && !str_contains($out, 'Deprecated'), "good load: $out");
});
