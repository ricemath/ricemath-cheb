# Methods: interval

An interval `[a, b]` with `a < b`. `mid = a/2 + b/2` and `half = b/2 - a/2`.

## Interval::new

**Definition.** The interval `[a, b]`. Errors: `a` or `b` not finite; `b <= a`; half width 0 in the type.

## Interval::unit

**Definition.** The interval `[-1, 1]`.

## Interval::a

**Definition.** The left end.

## Interval::b

**Definition.** The right end.

## Interval::mid

**Definition.** The middle `a/2 + b/2`.

## Interval::half_width

**Definition.** The half width `b/2 - a/2`, greater than 0.

## Interval::from_unit

**Definition.** `t = mid + half x` for `x` in `[-1, 1]`; `-1` gives `a` and `1` gives `b` exactly. Other `x` use the same formula.

## Interval::to_unit

**Definition.** `x = (t - mid) / half`; `a` gives `-1` and `b` gives `1` exactly.
