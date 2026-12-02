//! Compare the C value routines with the core on every fixture input.
use ricemath_cheb::{Error, Interval};
use ricemath_cheb_capi::*;
use std::collections::{BTreeMap, BTreeSet};

fn filled_detail(byte: u8) -> RmChebErrorDetail {
    RmChebErrorDetail {
        code: i32::from_ne_bytes([byte; 4]),
        set: u32::from_ne_bytes([byte; 4]),
        expected: u64::from_ne_bytes([byte; 8]),
        found: u64::from_ne_bytes([byte; 8]),
        index: u64::from_ne_bytes([byte; 8]),
        expected_value: f64::from_ne_bytes([byte; 8]),
        found_value: f64::from_ne_bytes([byte; 8]),
        field: [core::ffi::c_char::from_ne_bytes([byte]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([byte]); 128],
    }
}
fn input<T>(s: &[T]) -> RmChebSlice<T> {
    RmChebSlice {
        ptr: if s.is_empty() {
            core::ptr::null()
        } else {
            s.as_ptr()
        },
        len: s.len(),
    }
}
fn output<T>(s: &mut [T]) -> RmChebSliceMut<T> {
    RmChebSliceMut {
        ptr: if s.is_empty() {
            core::ptr::null_mut()
        } else {
            s.as_mut_ptr()
        },
        len: s.len(),
    }
}
fn expected_code(e: &Error, args: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (1, *name),
        Error::TooLarge { name, .. } => (2, *name),
        Error::LengthMismatch { name, .. } => (3, *name),
        Error::SliceTooShort { name, .. } => (4, *name),
        Error::EmptySlice { name } => (5, *name),
        Error::NoConvergence { .. } => (6, ""),
        _ => (9, ""),
    };
    let name = if matches!(name, "a" | "b") && args.contains(&"interval") {
        "interval"
    } else {
        name
    };
    kind + 256
        * args
            .iter()
            .position(|&arg| arg == name)
            .and_then(|p| i32::try_from(p + 1).ok())
            .unwrap_or(0)
}
fn arguments(routine: &str) -> &'static [&'static str] {
    match routine.rsplit("::").next().unwrap_or("").trim() {
        "chebyshev_points_first"
        | "chebyshev_points_second"
        | "barycentric_weights_first"
        | "barycentric_weights_second" => &["out"],
        "eval_series" => &["coeffs", "x", "out"],
        "eval_series_on" => &["interval", "coeffs", "t", "out"],
        "values_to_coeffs" | "values_first_to_coeffs" => &["values", "coeffs"],
        "coeffs_to_values" | "coeffs_to_values_first" => &["coeffs", "values"],
        "barycentric_eval" | "barycentric_eval_first" => &["values", "x", "out"],
        "derivative" | "integral" | "definite_integral" => &["interval", "coeffs", "out"],
        "series_add" | "series_multiply" => &["a", "b", "out"],
        "hessenberg_eigenvalues" => &["h", "n", "re", "im"],
        "roots" => &["interval", "coeffs", "out", "work", "count"],
        _ => &[],
    }
}
fn parse_list<T: core::str::FromStr>(field: &str) -> Result<Vec<T>, T::Err> {
    if field == "-" {
        Ok(Vec::new())
    } else {
        field.split(',').map(str::parse).collect()
    }
}
type Table<'a> = (Vec<&'a str>, Vec<(usize, &'a str)>);
fn parse_table(text: &str) -> Option<Table<'_>> {
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.starts_with('#'));
    let columns = lines.next()?.1.split('\t').collect();
    Some((columns, lines.collect()))
}
trait Bits: Copy {
    type B: PartialEq;
    fn bits(self) -> Self::B;
}
impl Bits for f64 {
    type B = u64;
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Bits for f32 {
    type B = u32;
    fn bits(self) -> u32 {
        self.to_bits()
    }
}
fn same_all<T: Bits>(pairs: [(&[T], &[T]); 4]) -> bool {
    pairs
        .iter()
        .all(|(a, b)| a.iter().map(|&v| v.bits()).eq(b.iter().map(|&v| v.bits())))
}
type Bufs<'a, T> = (
    &'a mut Vec<T>,
    &'a mut Vec<T>,
    &'a mut Vec<T>,
    &'a mut Vec<T>,
);
fn buffers<T: Copy>(zero: T, len: usize, n: usize, deg: usize) -> [Vec<T>; 3] {
    [
        vec![zero; len],
        vec![zero; n],
        vec![zero; (deg * deg + 2 * deg).max(1)],
    ]
}
// Probe 1 empties the inputs; probe 2 poisons the first input value with NaN.
fn perturb<T: Copy>(probe: usize, base: &str, nan: T, n: &mut usize, bufs: Bufs<'_, T>) {
    let (u, v, y, z) = bufs;
    if probe == 1 {
        u.clear();
        if base == "coeffs" {
            v.clear();
        }
        if base == "points" || base == "eigen" {
            y.clear();
        }
        if base == "eigen" {
            *n = 0;
            z.clear();
        }
    } else if probe == 2 {
        let firsts = [
            u.first_mut(),
            if base == "coeffs" {
                v.first_mut()
            } else {
                None
            },
        ];
        for first in firsts.into_iter().flatten() {
            *first = nan;
        }
    }
}
fn finish(
    started: std::time::Instant,
    failures: &[String],
    coverage: &BTreeMap<&str, i32>,
    probes: usize,
) {
    assert_eq!(coverage.len(), 19, "routine coverage: {coverage:?}");
    assert!(coverage.values().all(|&n| n > 0));
    assert_eq!(probes, 38);
    assert!(
        started.elapsed().as_secs() < 60,
        "replay exceeded one minute"
    );
    assert!(
        failures.is_empty(),
        "{} differences:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
macro_rules! tables {
    ($suffix:literal: $($base:literal),*) => {
        [$(($base, include_str!(concat!("../../tests/fixtures/", $base, $suffix, ".tsv")))),*]
    };
}
macro_rules! choose64 {
    ($a:ident, $b:ident) => {
        $a
    };
}
macro_rules! choose32 {
    ($a:ident, $b:ident) => {
        $b
    };
}
macro_rules! arg {
    (core S $a:ident) => {
        &$a
    };
    (core M $a:ident) => {
        &mut $a
    };
    (core I $a:ident) => {
        $a
    };
    (core V $a:ident) => {
        $a
    };
    (core N $a:ident) => {
        $a
    };
    (c S $a:ident) => {
        input(&$a)
    };
    (c M $a:ident) => {
        output(&mut $a)
    };
    (c I $a:ident) => {
        RmChebInterval {
            a: $a.a(),
            b: $a.b(),
        }
    };
    (c V $a:ident) => {
        $a
    };
    (c N $a:ident) => {
        $a
    };
}
macro_rules! result {
    (unit, $r:expr, $y:ident) => {
        $r.map(|()| 0)
    };
    (roots, $r:expr, $y:ident) => {
        $r
    };
    (scalar, $r:expr, $y:ident) => {
        $r.map(|v| {
            $y[0] = v;
            0
        })
    };
}
macro_rules! foreign {
    (unit, $f:expr, $y:ident, $count:ident, $detail:expr, $($a:expr),*) => {{ let _ = &mut $count; ($f)($($a,)* $detail) }};
    (scalar, $f:expr, $y:ident, $count:ident, $detail:expr, $($a:expr),*) => {{ let _ = &mut $count; ($f)($($a,)* &mut $y[0], $detail) }};
    (roots, $f:expr, $y:ident, $count:ident, $detail:expr, $($a:expr),*) => { ($f)($($a,)* &mut $count, $detail) };
}
macro_rules! replay {
    ($test:ident, $t:ty, $choose:ident, $suffix:literal, $d:tt) => {
        #[test]
        fn $test() {
            let started = std::time::Instant::now();
            let mut failures = Vec::new();
            let mut coverage = BTreeMap::new();
            let mut probes = BTreeSet::new();
            for (base, text) in tables!($suffix: "points", "coeffs", "eval", "interp", "calculus", "algebra", "eigen", "roots") {
                let file = format!("{base}{}.tsv", $suffix);
                let (columns, rows) = parse_table(text).unwrap();
                let (mut calls, mut errors, mut probe_calls, mut probe_errors) = (0, 0, 0, 0);
                for probe in 0..3 {
                let mut point_sets = BTreeSet::new();
                for &(line, row) in &rows {
                    let fields: Vec<_> = row.split('\t').collect();
                    assert_eq!(fields.len(), columns.len(), "{file}: row {}", line + 1);
                    let get = |name| fields[columns.iter().position(|&c| c == name).unwrap()];
                    let number = |name| get(name).parse::<$t>().unwrap();
                    let list = |name| parse_list::<$t>(get(name)).unwrap();
                    let kind = if columns.contains(&"kind") { get("kind") } else { "" };
                    if base == "points" && !point_sets.insert((kind, get("n"))) { continue; }
                    // After replay, reuse the first input row for each routine for probes.
                    let mut u = match base { "coeffs" | "interp" => list("values"), "eval" | "calculus" | "roots" => list("coeffs"), "algebra" => list("a"), "eigen" => list("h"), _ => Vec::new() };
                    let mut v = match base { "algebra" => list("b"), "coeffs" => list("coeffs"), _ => Vec::new() };
                    let mut n: usize = if columns.contains(&"n") { get("n").parse().unwrap() } else { u.len() };
                    let deg: usize = if base == "roots" { get("deg").parse().unwrap() } else { 0 };
                    let iv = if matches!(base, "eval" | "calculus" | "roots") { Interval::new(number("a"), number("b")).unwrap() } else { Interval::unit() };
                    let x = match base { "eval" => number("t"), "interp" => number("x"), _ => 0.0 };
                    let unit_x = iv.to_unit(x);
                    let len = match base { "points" | "eigen" => n, "coeffs" => u.len(), "calculus" if get("op") == "integral" => u.len() + 1, "calculus" if get("op") == "derivative" => u.len(), "algebra" => get("out_len").parse().unwrap(), "roots" => deg.max(1), _ => 1 };
                    let [mut y, mut z, mut w] = buffers::<$t>(0.0, len, n, deg);
                    perturb(probe, base, <$t>::NAN, &mut n, (&mut u, &mut v, &mut y, &mut z));
                    macro_rules! call {
                        ($d core:path, $d c64:ident, $d c32:ident, $d ret:ident, $d($d a:ident:$d k:ident),*) => {{
                            let routine = stringify!($d core);
                            if probe == 0 || probes.insert((routine, probe)) {
                                // Each output-only call must overwrite its own NaN buffer.
                                if base == "points" && probe == 2 { y.fill(<$t>::NAN); }
                                let initial = (u.clone(), y.clone(), z.clone(), w.clone());
                                let expected = result!($d ret, $d core($d(arg!(core $d k $d a)),*), y);
                                let wanted = (u.clone(), y.clone(), z.clone(), w.clone());
                                (u, y, z, w) = initial.clone();
                                let mut detail = filled_detail(0xA5);
                                let mut count = usize::MAX;
                                // SAFETY: all slices refer to live disjoint vectors; empty slices use null.
                                // Scalar and count pointers refer to live, exclusive storage.
                                let status = unsafe { foreign!($d ret, $choose!($d c64, $d c32), y, count, &mut detail, $d(arg!(c $d k $d a)),*) };
                                let expected_detail = expected.as_ref().err().map_or_else(|| filled_detail(0), |e| fault_of(e, arguments(routine)).detail());
                                assert_eq!(detail, expected_detail);
                                assert_eq!(detail.expected_value.to_bits(), expected_detail.expected_value.to_bits());
                                assert_eq!(detail.found_value.to_bits(), expected_detail.found_value.to_bits());
                                if expected.is_err() {
                                    // Reset h as well as outputs: the eigenvalue call changes h.
                                    (u, y, z, w) = initial;
                                    // SAFETY: reset vectors and scalar storage are live and disjoint.
                                    let without_detail = unsafe { foreign!($d ret, $choose!($d c64, $d c32), y, count, core::ptr::null_mut(), $d(arg!(c $d k $d a)),*) };
                                    assert_eq!(without_detail, status);
                                }
                                let at = format!("{file} {routine} row {} probe {probe}", line + 1);
                                if probe > 0 && !(base == "points" && probe == 2) && expected.is_ok() { failures.push(format!("{at}: probe did not give a core error")); }
                                match expected {
                                    Ok(expected_count) => {
                                        let equal = same_all([(&y, &wanted.1), (&z, &wanted.2), (&w, &wanted.3), (&u, &wanted.0)]);
                                        let count_ok = stringify!($d ret) != "roots" || count == expected_count;
                                        if status != 0 || !equal || !count_ok { failures.push(format!("{at}: status {status}, bits {equal}, count {count_ok}")); }
                                    }
                                    Err(e) => {
                                        if probe == 0 { errors += 1; } else { probe_errors += 1; }
                                        if status != expected_code(&e, arguments(routine)) { failures.push(format!("{at}: status {status}, expected {e:?}")); }
                                    }
                                }
                                if probe == 0 { calls += 1; *coverage.entry(routine).or_insert(0) += 1; } else { probe_calls += 1; }
                            }
                        }};
                    }
                    match base {
                        "points" if kind == "first" => { call!(ricemath_cheb::points::chebyshev_points_first, rm_cheb_chebyshev_points_first, rm_cheb_chebyshev_points_first_f32, unit, y:M); call!(ricemath_cheb::barycentric::barycentric_weights_first, rm_cheb_barycentric_weights_first, rm_cheb_barycentric_weights_first_f32, unit, y:M); }
                        "points" => { call!(ricemath_cheb::points::chebyshev_points_second, rm_cheb_chebyshev_points_second, rm_cheb_chebyshev_points_second_f32, unit, y:M); call!(ricemath_cheb::barycentric::barycentric_weights_second, rm_cheb_barycentric_weights_second, rm_cheb_barycentric_weights_second_f32, unit, y:M); }
                        "coeffs" if kind == "first" => { call!(ricemath_cheb::transform::values_first_to_coeffs, rm_cheb_values_first_to_coeffs, rm_cheb_values_first_to_coeffs_f32, unit, u:S, y:M); call!(ricemath_cheb::transform::coeffs_to_values_first, rm_cheb_coeffs_to_values_first, rm_cheb_coeffs_to_values_first_f32, unit, v:S, y:M); }
                        "coeffs" => { call!(ricemath_cheb::transform::values_to_coeffs, rm_cheb_values_to_coeffs, rm_cheb_values_to_coeffs_f32, unit, u:S, y:M); call!(ricemath_cheb::transform::coeffs_to_values, rm_cheb_coeffs_to_values, rm_cheb_coeffs_to_values_f32, unit, v:S, y:M); }
                        "eval" => { call!(ricemath_cheb::clenshaw::eval_series_on, rm_cheb_eval_series_on, rm_cheb_eval_series_on_f32, scalar, iv:I, u:S, x:V); call!(ricemath_cheb::clenshaw::eval_series, rm_cheb_eval_series, rm_cheb_eval_series_f32, scalar, u:S, unit_x:V); }
                        "interp" if kind == "first" => { call!(ricemath_cheb::barycentric::barycentric_eval_first, rm_cheb_barycentric_eval_first, rm_cheb_barycentric_eval_first_f32, scalar, u:S, x:V); }
                        "interp" => { call!(ricemath_cheb::barycentric::barycentric_eval, rm_cheb_barycentric_eval, rm_cheb_barycentric_eval_f32, scalar, u:S, x:V); }
                        "calculus" if get("op") == "derivative" => { call!(ricemath_cheb::calculus::derivative, rm_cheb_derivative, rm_cheb_derivative_f32, unit, iv:I, u:S, y:M); }
                        "calculus" if get("op") == "integral" => { call!(ricemath_cheb::calculus::integral, rm_cheb_integral, rm_cheb_integral_f32, unit, iv:I, u:S, y:M); }
                        "calculus" => { call!(ricemath_cheb::calculus::definite_integral, rm_cheb_definite_integral, rm_cheb_definite_integral_f32, scalar, iv:I, u:S); }
                        "algebra" if get("op") == "add" => { call!(ricemath_cheb::algebra::series_add, rm_cheb_series_add, rm_cheb_series_add_f32, unit, u:S, v:S, y:M); }
                        "algebra" => { call!(ricemath_cheb::algebra::series_multiply, rm_cheb_series_multiply, rm_cheb_series_multiply_f32, unit, u:S, v:S, y:M); }
                        "eigen" => { call!(ricemath_cheb::eigen::hessenberg_eigenvalues, rm_cheb_hessenberg_eigenvalues, rm_cheb_hessenberg_eigenvalues_f32, unit, u:M, n:N, y:M, z:M); }
                        "roots" => { call!(ricemath_cheb::roots::roots, rm_cheb_roots, rm_cheb_roots_f32, roots, iv:I, u:S, y:M, w:M); }
                        _ => unreachable!(),
                    }
                }
                println!("{file}: {calls} replay calls, {errors} errors; {probe_calls} probe calls, {probe_errors} errors");
            }
            }
            println!("{}: {:.3} seconds", stringify!($test), started.elapsed().as_secs_f64());
            finish(started, &failures, &coverage, probes.len());
        }
    };
}
replay!(replay_f64, f64, choose64, "", $);
replay!(replay_f32, f32, choose32, "_f32", $);
