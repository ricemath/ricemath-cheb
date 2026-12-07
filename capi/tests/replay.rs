//! Compare the C value routines with the core on every fixture input.
use ricemath_cheb::Float;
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
    } else if args.starts_with(&["f", "g"]) {
        match name {
            "a" => "f",
            "b" => "g",
            _ => name,
        }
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
fn check_detail(detail: RmChebErrorDetail, expected: &Result<usize, Error>, routine: &str) {
    let wanted = expected.as_ref().err().map_or_else(
        || filled_detail(0),
        |e| fault_of(e, arguments(routine)).detail(),
    );
    assert_eq!(detail, wanted, "{routine}");
    assert_eq!(
        detail.expected_value.to_bits(),
        wanted.expected_value.to_bits()
    );
    assert_eq!(detail.found_value.to_bits(), wanted.found_value.to_bits());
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
fn result_matches<T: Bits>(
    expected: &Result<usize, Error>,
    actual: (i32, usize),
    roots: bool,
    routine: &str,
    pairs: [(&[T], &[T]); 4],
) -> bool {
    match expected {
        Ok(n) => actual.0 == 0 && same_all(pairs) && (!roots || actual.1 == *n),
        Err(e) => actual.0 == expected_code(e, arguments(routine)),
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
/// Route O for the C output of one successful fixture call: the stored O column with the
/// stored bound of the fixture header. A missing or unreadable fixture field gives a NaN
/// bound, so the check fails instead of passing.
struct RouteO<'a> {
    base: &'a str,
    routine: &'a str,
    rows: &'a [(usize, &'a str)],
    columns: &'a [&'a str],
    fields: &'a [&'a str],
    y: &'a [f64],
    z: &'a [f64],
    count: usize,
    eps: f64,
}
impl RouteO<'_> {
    fn get(&self, c: &str) -> &str {
        self.columns
            .iter()
            .position(|&h| h == c)
            .and_then(|p| self.fields.get(p).copied())
            .unwrap_or("")
    }
    fn num(&self, c: &str) -> f64 {
        self.get(c).parse().unwrap_or(f64::NAN)
    }
    fn list(&self, c: &str, bad: &mut Vec<String>) -> Vec<f64> {
        parse_list(self.get(c)).unwrap_or_else(|_| {
            bad.push(format!("{} O: unreadable fixture column {c}", self.routine));
            Vec::new()
        })
    }
    fn near(
        &self,
        bad: &mut Vec<String>,
        at: (&str, usize),
        got: Option<f64>,
        want: f64,
        bound: f64,
    ) {
        let (routine, (what, i)) = (self.routine, at);
        let Some(got) = got else {
            bad.push(format!("{routine} O {what}[{i}]: no output value"));
            return;
        };
        let pass = matches!(
            (got - want).abs().partial_cmp(&bound),
            Some(core::cmp::Ordering::Less | core::cmp::Ordering::Equal)
        );
        if !pass {
            bad.push(format!(
                "{routine} O {what}[{i}]: {got:e} vs {want:e}, bound {bound:e}"
            ));
        }
    }
    fn all_near(&self, bad: &mut Vec<String>, want: &[f64], bound: &dyn Fn(usize) -> f64) {
        for (j, w) in want.iter().enumerate() {
            self.near(bad, ("y", j), self.y.get(j).copied(), *w, bound(j));
        }
    }
    /// The `(x, w, k)` rows of the point set of this row: same kind and same n.
    fn point_set(&self) -> Vec<[f64; 3]> {
        let (kind, n) = (self.get("kind"), self.get("n"));
        let num = |f: &[&str], i: usize| f.get(i).and_then(|v| v.parse().ok()).unwrap_or(f64::NAN);
        self.rows
            .iter()
            .map(|(_, r)| r.split('\t').collect::<Vec<_>>())
            .filter(|f| f.first() == Some(&kind) && f.get(1) == Some(&n))
            .map(|f| [num(&f, 3), num(&f, 4), num(&f, 5)])
            .collect()
    }
    fn eigen(&self, bad: &mut Vec<String>) {
        let (re, im, units) = (
            self.list("re", bad),
            self.list("im", bad),
            self.list("units", bad),
        );
        let mut used = vec![false; re.len()];
        for (i, (&yr, &zi)) in self.y.iter().zip(self.z).enumerate() {
            let d = |m: usize| Some((yr - *re.get(m)?).hypot(zi - *im.get(m)?));
            let best = used
                .iter()
                .enumerate()
                .filter(|&(_, &u)| !u)
                .filter_map(|(m, _)| Some((m, d(m)?)))
                .min_by(|p, q| p.1.total_cmp(&q.1));
            let Some((m, dist)) = best else {
                bad.push(format!(
                    "{} O lambda[{i}]: no fixture eigenvalue left",
                    self.routine
                ));
                continue;
            };
            if let Some(u) = used.get_mut(m) {
                *u = true;
            }
            let unit = units.get(m).copied().unwrap_or(f64::NAN);
            self.near(bad, ("lambda", i), Some(dist), 0.0, self.num("k") * unit);
        }
    }
    fn roots(&self, bad: &mut Vec<String>) {
        let (want, units) = (self.list("roots", bad), self.list("units", bad));
        let count = self.count;
        if self.get("count").parse::<usize>().ok() != Some(count) || count != want.len() {
            bad.push(format!(
                "{} O count {count}, fixture {}",
                self.routine,
                self.get("count")
            ));
            return;
        }
        let k = self.num("k");
        self.all_near(bad, &want, &|i| {
            k * units.get(i).copied().unwrap_or(f64::NAN)
        });
    }
    fn points(&self, bad: &mut Vec<String>, short: &str) {
        let set = self.point_set();
        let col = usize::from(short.starts_with("barycentric"));
        assert_eq!(self.y.len(), set.len(), "{}", self.routine);
        let pick = |j: usize, c: usize| {
            set.get(j)
                .and_then(|row| row.get(c))
                .copied()
                .unwrap_or(f64::NAN)
        };
        let want: Vec<f64> = (0..set.len()).map(|j| pick(j, col)).collect();
        self.all_near(bad, &want, &|j| pick(j, 2) * self.eps);
    }
    /// Returns the failed checks; an empty list is a pass.
    fn check(&self) -> Vec<String> {
        let mut bad = Vec::new();
        let (eps, routine) = (self.eps, self.routine);
        let short = routine.rsplit(':').next().unwrap_or(routine).trim();
        match (self.base, short) {
            ("points", r) => self.points(&mut bad, r),
            ("coeffs", r) => {
                let s = self.num("n").sqrt();
                let (want, bound) = if r.starts_with("values") {
                    (
                        self.list("coeffs", &mut bad),
                        self.num("k_vc") * eps * self.num("vscale") * s,
                    )
                } else {
                    (
                        self.list("values", &mut bad),
                        self.num("k_cv") * eps * self.num("csum") * s,
                    )
                };
                assert_eq!(self.y.len(), want.len(), "{routine}");
                self.all_near(&mut bad, &want, &|_| bound);
            }
            ("eval", _) => {
                let bound = self.num("k") * eps * (self.num("csum") + self.num("dterm"));
                self.all_near(&mut bad, &[self.num("o")], &|_| bound);
            }
            ("interp", _) => {
                let bound = self.num("k") * eps * self.num("lam");
                self.all_near(&mut bad, &[self.num("o")], &|_| bound);
            }
            ("calculus" | "algebra", _) => {
                let want = self.list("o", &mut bad);
                assert_eq!(self.y.len().max(1), want.len(), "{routine}");
                let bound = self.num("k") * self.num("unit");
                self.all_near(&mut bad, &want, &|_| bound);
            }
            ("eigen", _) => self.eigen(&mut bad),
            ("roots", _) => self.roots(&mut bad),
            (base, _) => bad.push(format!("{routine} O: no route O check for {base}")),
        }
        bad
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
            let mut oracle: BTreeMap<&str, i32> = BTreeMap::new();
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
                    let x = match base { "eval" => number("t"), "interp" => number("x"), _ => 0.0 }; let unit_x = iv.to_unit(x);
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
                                check_detail(detail, &expected, routine);
                                if expected.is_err() {
                                    // Reset h as well as outputs: the eigenvalue call changes h.
                                    (u, y, z, w) = initial;
                                    // SAFETY: reset vectors and scalar storage are live and disjoint.
                                    let without_detail = unsafe { foreign!($d ret, $choose!($d c64, $d c32), y, count, core::ptr::null_mut(), $d(arg!(c $d k $d a)),*) };
                                    assert_eq!(without_detail, status);
                                }
                                let at = format!("{file} {routine} row {} probe {probe}", line + 1);
                                if probe > 0 && !(base == "points" && probe == 2) && expected.is_ok() { failures.push(format!("{at}: probe did not give a core error")); }
                                if expected.is_err() { if probe == 0 { errors += 1; } else { probe_errors += 1; } }
                                let pairs = [(&y[..], &wanted.1[..]), (&z[..], &wanted.2[..]), (&w[..], &wanted.3[..]), (&u[..], &wanted.0[..])];
                                if !result_matches(&expected, (status, count), stringify!($d ret) == "roots", routine, pairs) { failures.push(format!("{at}: status {status}, count {count}, expected {expected:?}; value bits checked")); }
                                // Route O: the C output against the stored O column and bound.
                                if probe == 0 && status == 0 && expected.is_ok() { let (yo, zo): (Vec<f64>, Vec<f64>) = (y.iter().map(|v| v.to_f64()).collect(), z.iter().map(|v| v.to_f64()).collect()); let got = if stringify!($d ret) == "roots" { yo.get(..count.min(yo.len())).unwrap_or(&[]) } else { &yo[..] }; failures.extend(RouteO { base, routine, rows: &rows, columns: &columns, fields: &fields, y: got, z: &zo, count, eps: f64::from(<$t>::EPSILON) }.check().into_iter().map(|m| format!("{file} row {}: {m}", line + 1))); *oracle.entry(routine).or_insert(0) += 1; }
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
            // Every one of the 19 routines has at least one direct route O check.
            assert_eq!(oracle.len(), 19, "route O coverage: {oracle:?}");
            finish(started, &failures, &coverage, probes.len());
        }
    };
}
replay!(replay_f64, f64, choose64, "", $);
replay!(replay_f32, f32, choose32, "_f32", $);

// Replay the generated extension tables as core/C bit comparisons.
macro_rules! extension_replay {
    ($(($test:ident, $t:ty, $suffix:literal, $bd:ident, $bf:ident, $ext:ident, $quot:ident, $comp:ident)),+ $(,)?) => {$(
        mod $test {
            use super::*;
            #[test]
            fn derivatives() {
                let started = std::time::Instant::now();
                let mut coverage = [0; 5];
                let mut detail = filled_detail(0xA5);
                for line in include_str!(concat!("../../tests/data/bary_derivative", $suffix, ".tsv")) .lines() .filter(|l| !l.starts_with('#')) { let fields: Vec<_> = line.split('\t').collect();
                    if fields.first() == Some(&"error") { continue;
                    }
                    for (kind, pair) in fields .iter() .skip(2) .copied() .collect::<Vec<_>>() .chunks_exact(2) .enumerate() { let [samples, queries] = pair else { continue };
                        let values = parse_list::<$t>(samples).unwrap();
                        let mut nodes = vec![0.0; values.len()];
                        let (core, foreign): ( fn(&[$t], $t) -> Result<$t, Error>, unsafe extern "C" fn( RmChebSlice<$t>, $t, *mut $t, *mut RmChebErrorDetail, ) -> i32, ) = if kind == 0 { ricemath_cheb::chebyshev_points_second(&mut nodes).unwrap();
                            (ricemath_cheb::barycentric::barycentric_derivative, $bd) } else { ricemath_cheb::chebyshev_points_first(&mut nodes).unwrap();
                            ( ricemath_cheb::barycentric::barycentric_derivative_first, $bf, ) };
                        for query in queries.split(';') { let token = query.split(',').next().unwrap();
                            let x = token.strip_prefix('n').map_or_else( || token.parse::<$t>().unwrap(), |n| *nodes.get(n.parse::<usize>().unwrap()).unwrap(), );
                            let expected = core(&values, x).unwrap();
                            let mut out: $t = 99.0;
                            assert_eq!(
                            // SAFETY: all input and output storage is live, aligned, and disjoint.
                            unsafe { foreign(input(&values), x, &raw mut out, &raw mut detail) }, 0 );
                            assert_eq!(out.to_bits(), expected.to_bits());
                            let q: Vec<_> = query.split(',').collect();
                            let oracle: f64 = q[1].parse().unwrap();
                            let bound = q[2].parse::<f64>().unwrap() * q[3].parse::<f64>().unwrap();
                            assert!((out.to_f64() - oracle).abs() <= bound, "{query}");
                            assert_eq!(detail, filled_detail(0));
                            *coverage.get_mut(kind).unwrap() += 1;
                        } }
                }
                assert!(coverage.iter().take(2).all(|n| *n > 0));
                assert!(started.elapsed().as_secs() < 60);
            }
            #[test]
            fn constructs() {
                let started = std::time::Instant::now();
                let mut coverage = [0; 5];
                let mut detail = filled_detail(0xA5);
                for line in include_str!(concat!( "../../tests/data/quotient_compose", $suffix, ".tsv" )) .lines() .filter(|l| !l.starts_with('#')) { let fields: [&str; 8] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
                    let [op, a, b, n, result, _, _, work_len] = fields;
                    let (a, b) = (parse_list::<$t>(a).unwrap(), parse_list::<$t>(b).unwrap());
                    let n = n.parse::<usize>().unwrap();
                    let mut expected = vec![99.0; n];
                    let mut out = expected.clone();
                    let mut work = vec![ 0.0;
                    if result == "error" { work_len.parse().unwrap() } else { 2 * n }
                    ];
                    let (core, foreign, names, slot): ( ConstructCore<$t>, ConstructC<$t>, &[&str], usize, ) = if op == "series_quotient" { ( ricemath_cheb::construct::series_quotient, $quot, &["a", "b", "coeffs", "work"], 3, ) } else { ( ricemath_cheb::construct::series_compose, $comp, &["f", "g", "coeffs", "work"], 4, ) };
                    let result = core(&a, &b, &mut expected, &mut work);
                    let status =
                    // SAFETY: all input and output storage is live, aligned, and disjoint.
                    unsafe { foreign( input(&a), input(&b), output(&mut out), output(&mut work), &raw mut detail, ) };
                    assert_eq!( status, result.as_ref().err().map_or(0, |e| expected_code(e, names)) );
                    assert_eq!( detail, result .as_ref() .err() .map_or_else(|| filled_detail(0), |e| fault_of(e, names).detail()) );
                    assert!( out.iter() .map(|v| v.to_bits()) .eq(expected.iter().map(|v| v.to_bits())) );
                    if status == 0 {
                        let oracle = parse_list::<f64>(fields[4]).unwrap();
                        let bound = fields[6].parse::<f64>().unwrap() * fields[7].parse::<f64>().unwrap();
                        assert_eq!(out.len(), oracle.len());
                        for (v, o) in out.iter().zip(oracle) { assert!((v.to_f64() - o).abs() <= bound); }
                    }
                    *coverage.get_mut(slot).unwrap() += 1;
                }
                assert!(coverage.iter().skip(3).all(|n| *n > 0));
                assert!(started.elapsed().as_secs() < 60);
            }
            #[test]
            fn extrema() {
                let started = std::time::Instant::now();
                let mut coverage = [0; 5];
                let mut detail = filled_detail(0xA5);
                for line in include_str!(concat!("../../tests/data/extrema", $suffix, ".tsv")) .lines() .filter(|l| !l.starts_with('#')) { let fields: [&str; 10] = line.split('\t').collect::<Vec<_>>().try_into().unwrap();
                    let [_, a, b, coeffs, len, _, _, _, _, _] = fields;
                    let iv = Interval::new(a.parse::<$t>().unwrap(), b.parse::<$t>().unwrap()).unwrap();
                    let coeffs = if coeffs.is_empty() { Vec::new() } else { parse_list::<$t>(coeffs).unwrap() };
                    let mut work = vec![0.0; len.parse().unwrap()];
                    let result = ricemath_cheb::roots::series_extrema(iv, &coeffs, &mut work);
                    let mut out: [$t; 4] = [99.0; 4];
                    let status =
                    // SAFETY: all input and output storage is live, aligned, and disjoint.
                    unsafe { $ext( RmChebInterval { a: iv.a(), b: iv.b(), }, input(&coeffs), output(&mut out), output(&mut work), &raw mut detail, ) };
                    let names = &["interval", "coeffs", "out", "work"];
                    assert_eq!( status, result.as_ref().err().map_or(0, |e| expected_code(e, names)) );
                    assert_eq!( detail, result .as_ref() .err() .map_or_else(|| filled_detail(0), |e| fault_of(e, names).detail()) );
                    assert_eq!( out.map(<$t>::to_bits), result.unwrap_or([99.0; 4]).map(<$t>::to_bits) );
                    if status == 0 {
                        let oracle = parse_list::<f64>(fields[5]).unwrap();
                        assert_eq!(oracle.len(), 4);
                        for j in [1, 3] { assert!((out[j].to_f64() - oracle[j]).abs() <= fields[7].parse::<f64>().unwrap()); }
                        if fields[9] == "True" { for j in [0, 2] { assert!((out[j].to_f64() - oracle[j]).abs() <= fields[8].parse::<f64>().unwrap()); } }
                    }
                    *coverage.get_mut(2).unwrap() += 1;
                }
                assert!(coverage.get(2).is_some_and(|n| *n > 0));
                assert!(started.elapsed().as_secs() < 60);
            }
        }
    )+};
}
type ConstructCore<T> = fn(&[T], &[T], &mut [T], &mut [T]) -> Result<(), Error>;
type ConstructC<T> = unsafe extern "C" fn(
    RmChebSlice<T>,
    RmChebSlice<T>,
    RmChebSliceMut<T>,
    RmChebSliceMut<T>,
    *mut RmChebErrorDetail,
) -> i32;
extension_replay!(
    (
        extensions_f64,
        f64,
        "",
        rm_cheb_barycentric_derivative,
        rm_cheb_barycentric_derivative_first,
        rm_cheb_series_extrema,
        rm_cheb_series_quotient,
        rm_cheb_series_compose
    ),
    (
        extensions_f32,
        f32,
        "_f32",
        rm_cheb_barycentric_derivative_f32,
        rm_cheb_barycentric_derivative_first_f32,
        rm_cheb_series_extrema_f32,
        rm_cheb_series_quotient_f32,
        rm_cheb_series_compose_f32
    ),
);

// Given the same rounded stream, each C twin must meet the independent O bound.
macro_rules! fresh_binding {
    ($test:ident, $t:ty, $eval:ident, $int:ident, $p1:ident, $p2:ident, $mul:ident) => {
        #[test]
        fn $test() {
            let mut calls = 0;
            for line in include_str!("../../tests/sverif/generated/fresh_points.tsv")
                .lines()
                .filter(|l| !l.starts_with('#') && !l.starts_with("fn\t"))
            {
                let r: Vec<_> = line.split('\t').collect();
                if r[1] != stringify!($t) {
                    continue;
                }
                let n = r[2].parse::<usize>().unwrap();
                let number = |j: usize| r[j].parse::<$t>().unwrap();
                let list = |s: &str| {
                    if s.is_empty() {
                        Vec::new()
                    } else {
                        parse_list::<$t>(s).unwrap()
                    }
                };
                let (c, c2) = (list(r[6]), list(r[7]));
                let mut out = vec![0.0; n];
                let mut scalar = 0.0;
                let mut detail = filled_detail(0xA5);
                let iv = RmChebInterval {
                    a: number(3),
                    b: number(4),
                };
                // SAFETY: vectors and scalar storage are live, aligned and disjoint.
                let status = unsafe {
                    match r[0] {
                        "eval_series_on" => {
                            $eval(iv, input(&c), number(5), &mut scalar, &mut detail)
                        }
                        "definite_integral" => $int(iv, input(&c), &mut scalar, &mut detail),
                        "chebyshev_points_first" => $p1(output(&mut out), &mut detail),
                        "chebyshev_points_second" => $p2(output(&mut out), &mut detail),
                        "series_multiply" => {
                            $mul(input(&c), input(&c2), output(&mut out), &mut detail)
                        }
                        other => panic!("unknown fresh routine {other}"),
                    }
                };
                assert_eq!(status, 0, "{line}");
                assert_eq!(detail, filled_detail(0));
                let points = r[0].starts_with("chebyshev_points");
                let actual = if points || r[0] == "series_multiply" {
                    out[r[5].trim_end_matches(".0").parse::<usize>().unwrap()]
                } else {
                    scalar
                };
                let eps = <$t>::EPSILON.to_f64();
                let bound = if points {
                    4.0 * eps
                } else {
                    16.0 * eps * r[9].parse::<f64>().unwrap()
                };
                assert!(
                    (actual.to_f64() - r[8].parse::<f64>().unwrap()).abs() <= bound,
                    "{line}"
                );
                calls += 1;
            }
            assert_eq!(calls, 143);
        }
    };
}
fresh_binding!(
    fresh_c_f64,
    f64,
    rm_cheb_eval_series_on,
    rm_cheb_definite_integral,
    rm_cheb_chebyshev_points_first,
    rm_cheb_chebyshev_points_second,
    rm_cheb_series_multiply
);
fresh_binding!(
    fresh_c_f32,
    f32,
    rm_cheb_eval_series_on_f32,
    rm_cheb_definite_integral_f32,
    rm_cheb_chebyshev_points_first_f32,
    rm_cheb_chebyshev_points_second_f32,
    rm_cheb_series_multiply_f32
);

#[test]
fn version_matches_package() {
    // SAFETY: the API returns a pointer to a static NUL-terminated string.
    let version = unsafe { std::ffi::CStr::from_ptr(rm_cheb_version()) };
    assert_eq!(version.to_str().unwrap(), env!("CARGO_PKG_VERSION"));
}
