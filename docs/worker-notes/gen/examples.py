EX = {}


def ex(name, body):
    EX[name] = body.strip("\n")


ex("quick_ok", """
use ricemath_cheb::{Interval, definite_integral, eval_series_on, from_fn_adaptive};
// Approximate f(t) = t^2 on [0, 2] to 1e-12, then evaluate it and integrate it.
let iv = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0_f64; 33];
let mut work = [0.0_f64; 33];
let len = from_fn_adaptive(|t| t * t, iv, 1e-12, &mut coeffs, &mut work)?;
let series = coeffs.get(..len).ok_or("length")?;
let y = eval_series_on(iv, series, 1.5)?;
let area = definite_integral(iv, series)?;
println!("terms = {len}, p(1.5) = {y:.6}, area = {area:.6}");
""")
ex("quick_error", """
use ricemath_cheb::{Interval, from_fn_adaptive};
// A tolerance of 2.0 is not between 0 and 1, so the call fails.
let iv = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0_f64; 33];
let mut work = [0.0_f64; 33];
match from_fn_adaptive(|t| t * t, iv, 2.0, &mut coeffs, &mut work) {
    Ok(len) => println!("terms = {len}"),
    Err(error) => println!("error: {error:?}"),
}
""")
ex("chebyshev_points_first", """
use ricemath_cheb::chebyshev_points_first;
let mut x = [0.0_f64; 4];
chebyshev_points_first(&mut x)?;
println!("{x:.6?}");
""")
ex("chebyshev_points_second", """
use ricemath_cheb::chebyshev_points_second;
let mut x = [0.0_f64; 5];
chebyshev_points_second(&mut x)?;
println!("{x:.6?}");
""")
ex("values_to_coeffs", """
use ricemath_cheb::{chebyshev_points_second, values_to_coeffs};
// Read f(x) = x^2 at 5 second-kind points, then find its series.
let mut x = [0.0_f64; 5];
chebyshev_points_second(&mut x)?;
let values = x.map(|v| v * v);
let mut coeffs = [0.0_f64; 5];
values_to_coeffs(&values, &mut coeffs)?;
println!("{coeffs:.6?}");
""")
ex("coeffs_to_values", """
use ricemath_cheb::coeffs_to_values;
// The series 0.5 T_0 + 0.5 T_2 is x^2. Read it at 3 second-kind points.
let coeffs = [0.5_f32, 0.0, 0.5];
let mut values = [0.0_f32; 3];
coeffs_to_values(&coeffs, &mut values)?;
println!("{values:.6?}");
""")
ex("values_first_to_coeffs", """
use ricemath_cheb::{chebyshev_points_first, values_first_to_coeffs};
// Read f(x) = x^2 at 4 first-kind points, then find its series.
let mut x = [0.0_f64; 4];
chebyshev_points_first(&mut x)?;
let values = x.map(|v| v * v);
let mut coeffs = [0.0_f64; 4];
values_first_to_coeffs(&values, &mut coeffs)?;
println!("{coeffs:.6?}");
""")
ex("coeffs_to_values_first", """
use ricemath_cheb::coeffs_to_values_first;
// The series 0.5 T_0 + 0.5 T_2 is x^2. Read it at 3 first-kind points.
let coeffs = [0.5_f64, 0.0, 0.5];
let mut values = [0.0_f64; 3];
coeffs_to_values_first(&coeffs, &mut values)?;
println!("{values:.6?}");
""")
ex("eval_series", """
use ricemath_cheb::eval_series;
// p(x) = 1 + 2 T_1(x) + 3 T_2(x)
let coeffs = [1.0_f64, 2.0, 3.0];
let y = eval_series(&coeffs, 0.5)?;
println!("p(0.5) = {y}");
""")
ex("eval_series_on", """
use ricemath_cheb::{Interval, eval_series_on};
// The same series on [0, 4]. The point t = 3 maps to x = 0.5.
let interval = Interval::new(0.0_f64, 4.0)?;
let coeffs = [1.0_f64, 2.0, 3.0];
let y = eval_series_on(interval, &coeffs, 3.0)?;
println!("p(3) = {y}");
""")
ex("barycentric_weights_second", """
use ricemath_cheb::barycentric_weights_second;
let mut w = [0.0_f64; 5];
barycentric_weights_second(&mut w)?;
println!("{w:?}");
""")
ex("barycentric_weights_first", """
use ricemath_cheb::barycentric_weights_first;
let mut w = [0.0_f64; 4];
barycentric_weights_first(&mut w)?;
println!("{w:.6?}");
""")
ex("barycentric_eval", """
use ricemath_cheb::{barycentric_eval, chebyshev_points_second};
// Read f(x) = x^3 at 5 second-kind points, then read it at x = 0.3.
let mut x = [0.0_f64; 5];
chebyshev_points_second(&mut x)?;
let values = x.map(|v| v * v * v);
let y = barycentric_eval(&values, 0.3)?;
println!("f(0.3) = {y:.6}");
""")
ex("barycentric_eval_first", """
use ricemath_cheb::{barycentric_eval_first, chebyshev_points_first};
// Read f(x) = x^3 at 5 first-kind points, then read it at x = 0.3.
let mut x = [0.0_f64; 5];
chebyshev_points_first(&mut x)?;
let values = x.map(|v| v * v * v);
let y = barycentric_eval_first(&values, 0.3)?;
println!("f(0.3) = {y:.6}");
""")
ex("from_fn", """
use ricemath_cheb::{Interval, from_fn};
// Build a series with 5 terms for f(t) = t^2 on [0, 2].
let interval = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0_f64; 5];
let mut work = [0.0_f64; 5];
from_fn(|t| t * t, interval, &mut coeffs, &mut work)?;
println!("{coeffs:.6?}");
""")
ex("from_fn_adaptive", """
use ricemath_cheb::{Interval, from_fn_adaptive};
// Fit f(t) = sin(3 t) on [0, 1] to a tolerance of 1e-10.
let interval = Interval::new(0.0_f64, 1.0)?;
let mut coeffs = [0.0_f64; 65];
let mut work = [0.0_f64; 65];
let len = from_fn_adaptive(|t| (3.0 * t).sin(), interval, 1e-10, &mut coeffs, &mut work)?;
println!("terms = {len}");
""")
ex("derivative", """
use ricemath_cheb::{Interval, derivative};
let interval = Interval::new(0.0_f64, 2.0)?;
let coeffs = [1.0_f64, 2.0, 3.0];
let mut slope = [0.0_f64; 3];
derivative(interval, &coeffs, &mut slope)?;
println!("{slope:.6?}");
""")
ex("integral", """
use ricemath_cheb::{Interval, integral};
let interval = Interval::new(0.0_f64, 2.0)?;
let coeffs = [1.0_f64, 2.0, 3.0];
let mut area = [0.0_f64; 4];
integral(interval, &coeffs, &mut area)?;
println!("{area:.6?}");
""")
ex("definite_integral", """
use ricemath_cheb::{Interval, definite_integral};
let interval = Interval::new(0.0_f64, 2.0)?;
let coeffs = [1.0_f64, 2.0, 3.0];
let area = definite_integral(interval, &coeffs)?;
println!("area = {area:.6}");
""")
ex("series_add", """
use ricemath_cheb::series_add;
let a = [1.0_f64, 2.0, 3.0];
let b = [4.0_f64, 5.0];
let mut sum = [0.0_f64; 3];
series_add(&a, &b, &mut sum)?;
println!("{sum:?}");
""")
ex("series_multiply", """
use ricemath_cheb::series_multiply;
// (1 + T_1) times (1 + T_1)
let a = [1.0_f64, 1.0];
let b = [1.0_f64, 1.0];
let mut product = [0.0_f64; 3];
series_multiply(&a, &b, &mut product)?;
println!("{product:?}");
""")
ex("hessenberg_eigenvalues", """
use ricemath_cheb::hessenberg_eigenvalues;
// A 3 by 3 table, row by row. It has zeros below the first lower diagonal.
let mut h = [2.0_f64, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 4.0];
let mut re = [0.0_f64; 3];
let mut im = [0.0_f64; 3];
hessenberg_eigenvalues(&mut h, 3, &mut re, &mut im)?;
println!("re = {re:.6?}, im = {im:.6?}");
""")
ex("roots", """
use ricemath_cheb::{Interval, from_fn, roots};
// Find where f(t) = t^2 - 2 is zero on [0, 2].
let interval = Interval::new(0.0_f64, 2.0)?;
let mut coeffs = [0.0_f64; 3];
let mut work = [0.0_f64; 3];
from_fn(|t| t * t - 2.0, interval, &mut coeffs, &mut work)?;
let mut found = [0.0_f64; 2];
let mut work = [0.0_f64; 8];
let count = roots(interval, &coeffs, &mut found, &mut work)?;
println!("{count} root: {:.6?}", &found[..count]);
""")
NAMES = list(EX)
