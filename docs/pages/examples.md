# Worked examples

These examples show daily tasks with real numbers. Each Rust block and each Python block gives the same result.

## Find the total load on a beam

A beam is 4 m long. The load starts at 0 kN/m at one end and rises to 4 kN/m at the other end. The load series has the coefficients 2 and 2 on the span from 0 m to 4 m.

```rust
use ricemath_cheb::{Interval, definite_integral};
let span = Interval::new(0.0_f64, 4.0)?;
let load = [2.0, 2.0];
let total = definite_integral(span, &load)?;
let line = format!("total load {total:.1} kN");
println!("{line}");
```

```python
from pyrmathcheb import definite_integral
total = definite_integral((0.0, 4.0), [2.0, 2.0])
print(f"total load {total:.1f} kN")
```

```text
total load 8.0 kN
```

The beam carries 8 kN in total. This is the area under the load curve.

## Estimate the flow between three readings

A pump is read at 0 min, 1 min and 2 min. The readings are 0 L/min, 1 L/min and 4 L/min. The three readings sit at the Chebyshev points of the second kind on the window from 0 min to 2 min.

```rust
use ricemath_cheb::{Interval, chebyshev_points_second, eval_series_on, values_to_coeffs};
let window = Interval::new(0.0_f64, 2.0)?;
let mut x = [0.0; 3];
chebyshev_points_second(&mut x)?;
let minutes = x.map(|x| window.from_unit(x));
let flow = minutes.map(|t| t * t);
let mut coeffs = [0.0; 3];
values_to_coeffs(&flow, &mut coeffs)?;
let at = eval_series_on(window, &coeffs, 1.5)?;
let line = format!("flow at 1.5 min: {at:.2} L/min");
println!("{line}");
```

```python
from pyrmathcheb import chebyshev_points_second, eval_series_on, values_to_coeffs
window = (0.0, 2.0)
x = [0.0] * 3
chebyshev_points_second(x)
minutes = [window[0] + (v + 1.0) / 2.0 * (window[1] - window[0]) for v in x]
flow = [t * t for t in minutes]
coeffs = [0.0] * 3
values_to_coeffs(flow, coeffs)
at = eval_series_on(window, coeffs, 1.5)
print(f"flow at 1.5 min: {at:.2f} L/min")
```

```text
flow at 1.5 min: 2.25 L/min
```

The series gives 2.25 L/min at 1.5 min. You can read the flow at any time in the window without another measurement.

## Find where a temperature offset crosses zero

A bar is 4 m long. The temperature offset along the bar is a Chebyshev series with the coefficients 0.25, 0 and 0.5. The offset is in degrees Celsius and the position is in metres.

```rust
use ricemath_cheb::{Interval, roots};
let bar = Interval::new(0.0_f64, 4.0)?;
let offset = [0.25, 0.0, 0.5];
let mut out = [0.0; 2];
let mut work = [0.0; 8];
let count = roots(bar, &offset, &mut out, &mut work)?;
let found = out.get(..count).ok_or("count")?;
let places: Vec<String> = found.iter().map(|r| format!("{r:.2} m")).collect();
let line = format!("{count} zero crossings at {}", places.join(" and "));
println!("{line}");
```

```python
from pyrmathcheb import roots
out = [0.0] * 2
work = [0.0] * 8
count = roots((0.0, 4.0), [0.25, 0.0, 0.5], out, work)
places = [f"{r:.2f} m" for r in out[:count]]
print(f"{count} zero crossings at {' and '.join(places)}")
```

```text
2 zero crossings at 1.00 m and 3.00 m
```

The offset is zero at 1.00 m and at 3.00 m. Check these two places first when you look for the change of sign.
