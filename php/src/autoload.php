<?php

declare(strict_types=1);

// Load the package without Composer: require this file once.
foreach (['ErrorKind', 'ChebException', 'Interval', 'Results', 'Native', 'Cheb'] as $name) {
    require_once __DIR__ . '/' . $name . '.php';
}
