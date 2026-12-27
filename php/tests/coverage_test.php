<?php

declare(strict_types=1);

require __DIR__ . '/lib.php';

runTest('coverage', static function (): void {
    $root = repoRoot();
    $header = (string) file_get_contents($root . '/capi/include/ricemath_cheb.h');
    $wrapper = (string) file_get_contents($root . '/php/src/Cheb.php');
    $tsv = (string) file_get_contents($root . '/php/not-in-this-package.tsv');
    $names = headerFunctions($header);
    check($names !== [], 'the header gives no function name');
    $missing = uncovered($header, $wrapper, $tsv);
    check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
    foreach (array_keys(exclusions($tsv)) as $name) {
        check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which the header does not declare");
    }
    // A function that the header gains and the package does not know must be named.
    $fake = $header . "\nint32_t rm_cheb_zz_new_bulk_call(void);\n";
    check(uncovered($fake, $wrapper, $tsv) === ['rm_cheb_zz_new_bulk_call'], 'the check does not find a new function');
    // The declarations of the C file must name each function too.
    $decl = (string) file_get_contents($root . '/php/src/declarations.h');
    foreach ($names as $name) {
        check(str_contains($decl, $name . '('), "declarations.h lacks $name");
    }
    echo 'checked ' . count($names) . " header functions\n";
});
