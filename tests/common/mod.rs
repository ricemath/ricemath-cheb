//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! - [`seed`]: points, transforms and Clenshaw sums (`points.tsv`, `coeffs.tsv`, `eval.tsv`).
//! - [`planned`]: the routines of the rows (`interp.tsv`, `points.tsv` column `w`,
//!   `coeffs.tsv` column `k_f`, `adaptive.tsv`, `calculus.tsv`, `algebra.tsv`, `eigen.tsv`,
//!   `roots.tsv`).
//!
//! Each fixture file has an `_f32` twin; a helper reads the file of the type `T`. The rules of
//! the routes O, X and P are written in the header of each fixture file and in the doc of each
//! helper. A helper collects every failed check and panics at the end with the text
//! `failed rows` and the list. `tests/replay_guard.rs` proves that the helpers accept correct
//! results and reject wrong results.
//!
//! Each test target runs the shared replay checks so all helpers are used.

pub(crate) mod planned;
pub(crate) mod seed;

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use ricemath_cheb::{Error, Float, Interval};

/// Aborts the fixture replay with `msg` (panics in tests, exits non-zero in examples).
#[cfg(test)]
pub(crate) fn fail(msg: &str) -> ! {
    panic!("{msg}");
}

/// Aborts the fixture replay with `msg` (panics in tests, exits non-zero in examples).
#[cfg(not(test))]
pub(crate) fn fail(msg: &str) -> ! {
    let _ = std::io::Write::write_all(&mut std::io::stderr(), format!("{msg}\n").as_bytes());
    std::process::exit(1);
}

/// Looks up a named column in a fixture row.
pub(crate) fn field<'a>(row: &'a [String], ix: &HashMap<String, usize>, name: &str) -> &'a str {
    ix.get(name)
        .and_then(|&i| row.get(i))
        .map(String::as_str)
        .unwrap_or_else(|| fail(&format!("missing column {name}")))
}

/// Parses an unsigned integer field of a fixture row.
pub(crate) fn parse_usize(text: &str) -> usize {
    text.parse()
        .unwrap_or_else(|e| fail(&format!("bad usize {text:?}: {e}")))
}

/// Builds an [`Interval`] from fixture endpoints.
pub(crate) fn interval<T: Float>(a: f64, b: f64) -> Interval<T> {
    Interval::new(T::from_f64(a), T::from_f64(b))
        .unwrap_or_else(|e| fail(&format!("bad interval [{a}, {b}]: {e:?}")))
}

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
pub(crate) struct Table {
    pub name: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/<base>.tsv` (f64) or `<base>_f32.tsv` (f32).
    pub(crate) fn read<T: Float>(base: &str) -> Self {
        let name = if T::MANTISSA_DIGITS == 53 {
            format!("{base}.tsv")
        } else {
            format!("{base}_f32.tsv")
        };
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", &name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| fail(&format!("{}: {e}", path.display())));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| fail(&format!("{name}: no column line")))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name,
            columns,
            rows,
        }
    }

    /// The index of a column.
    pub(crate) fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| fail(&format!("{}: no column {column}", self.name)))
    }

    /// A map from the column name to its index.
    pub(crate) fn index(&self) -> HashMap<String, usize> {
        self.columns
            .iter()
            .enumerate()
            .map(|(i, c)| (c.clone(), i))
            .collect()
    }
}

/// A number field (`inf`, `-inf`, `nan` and shortest round-trip decimal text).
pub(crate) fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| fail(&format!("bad number {field:?}: {e}")))
}

/// A list field: comma-separated numbers, `-` is the empty list.
pub(crate) fn list(field: &str) -> Vec<f64> {
    if field == "-" {
        Vec::new()
    } else {
        field.split(',').map(num).collect()
    }
}

/// A list field as values of `T` (each value rounded to `T`).
pub(crate) fn list_t<T: Float>(field: &str) -> Vec<T> {
    list(field).into_iter().map(T::from_f64).collect()
}

/// `err <= bound` (false for NaN): the form of every bound check of the helpers.
pub(crate) fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// The machine epsilon of `T` as `f64`.
pub(crate) fn eps<T: Float>() -> f64 {
    T::EPSILON.to_f64()
}

/// NaN of `T`.
pub(crate) fn nan<T: Float>() -> T {
    T::from_f64(f64::NAN)
}

/// The name in an error (every variant with a name).
pub(crate) fn error_name(e: &Error) -> Option<&'static str> {
    match e {
        Error::InvalidInput { name, .. }
        | Error::TooLarge { name, .. }
        | Error::LengthMismatch { name, .. }
        | Error::SliceTooShort { name, .. }
        | Error::EmptySlice { name } => Some(name),
        _ => None,
    }
}

/// Checks that `r` is an error that names `name`.
pub(crate) fn expect_error<V: core::fmt::Debug>(
    at: &str,
    r: Result<V, Error>,
    name: &str,
    failures: &mut Vec<String>,
) {
    match r {
        Err(e) if error_name(&e) == Some(name) => {}
        other => failures.push(format!(
            "{at}: expected an error that names {name}, got {other:?}"
        )),
    }
}

/// Panics with the list of failures, if there is one.
pub(crate) fn finish(file: &str, failures: &[String]) {
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The test functions of the fixtures (the same formulas as `tools/oracle/funcs.py`, in the
/// same order of operations). `"nan"` is a function that returns NaN (for the error checks).
pub(crate) fn func<T: Float>(name: &str) -> fn(T) -> T {
    match name {
        "const3" => |t: T| t * T::ZERO + T::from_f64(3.0),
        "line" => |t: T| T::TWO * t - T::ONE,
        "poly5" => |t: T| ((t * t - T::TWO) * t * t + T::HALF) * t,
        "exp" => |t: T| t.exp(),
        "runge" => |t: T| T::ONE / (T::ONE + T::from_f64(25.0) * t * t),
        "nearpole" => |t: T| T::ONE / (T::from_f64(1.0625) - t),
        "abs" => |t: T| t.abs(),
        "osc" => |t: T| (T::from_f64(6.0) * t).sin(),
        "nan" => |_: T| T::from_f64(f64::NAN),
        _ => fail(&format!("unknown function {name}")),
    }
}
