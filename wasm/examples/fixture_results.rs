//! Emit native result bits for the Node fixture replay.
use core::error::Error;
use ricemath_cheb::{Float, Interval};
use ricemath_cheb_capi::error_status;
use ricemath_cheb_wasm::{
    FUNCTION_NAMES, Fault, TEST_FUNCTION_NAMES, call, error_record, set_host_stand_in,
    test_function,
};
use std::io::Write;
use std::process::ExitCode;

type Outcome<T> = Result<T, Box<dyn Error>>;
/// A function number and its argument list.
type Call = (u32, Vec<f64>);

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn as_number(len: usize) -> Outcome<f64> {
    Ok(f64::from(u32::try_from(len)?))
}

/// One fixture row. Reader and input columns follow capi/tests/replay.rs and callbacks.rs.
struct Row<'a> {
    columns: &'a [&'a str],
    fields: Vec<&'a str>,
}

impl<'a> Row<'a> {
    fn get(&self, name: &str) -> Outcome<&'a str> {
        self.columns
            .iter()
            .position(|&c| c == name)
            .and_then(|i| self.fields.get(i).copied())
            .ok_or_else(|| format!("no column {name}").into())
    }

    fn raw(&self, name: &str) -> Outcome<f64> {
        Ok(self.get(name)?.parse()?)
    }

    /// The value after rounding to the precision under test.
    fn number<T: Float>(&self, name: &str) -> Outcome<f64> {
        Ok(T::from_f64(self.raw(name)?).to_f64())
    }

    fn list<T: Float>(&self, name: &str) -> Outcome<Vec<f64>> {
        let text = self.get(name)?;
        if text == "-" {
            return Ok(Vec::new());
        }
        text.split(',')
            .map(|v| Ok(T::from_f64(v.parse()?).to_f64()))
            .collect()
    }

    fn is_first(&self) -> bool {
        self.get("kind").is_ok_and(|kind| kind == "first")
    }
}

fn eval_calls<T: Float>(row: &Row<'_>) -> Outcome<Vec<Call>> {
    let iv = Interval::new(T::from_f64(row.raw("a")?), T::from_f64(row.raw("b")?))
        .map_err(|e| format!("bad interval: {e:?}"))?;
    let unit = iv.to_unit(T::from_f64(row.raw("t")?)).to_f64();
    let coeffs = row.list::<T>("coeffs")?;
    let mut full = vec![
        row.number::<T>("a")?,
        row.number::<T>("b")?,
        row.number::<T>("t")?,
    ];
    full.extend_from_slice(&coeffs);
    Ok(vec![(2, [vec![unit], coeffs].concat()), (3, full)])
}

fn coeffs_calls<T: Float>(row: &Row<'_>) -> Outcome<Vec<Call>> {
    let first = row.is_first();
    let mut calls = vec![
        (if first { 6 } else { 4 }, row.list::<T>("values")?),
        (if first { 7 } else { 5 }, row.list::<T>("coeffs")?),
    ];
    if !first {
        let args = vec![row.number::<T>("a")?, row.number::<T>("b")?, row.raw("n")?];
        calls.push((19, args));
    }
    calls.extend(new_calls(
        first,
        &row.list::<T>("values")?,
        &row.list::<T>("coeffs")?,
    )?);
    Ok(calls)
}

/// Calls of the fast transforms and the `_u` functions (ids 34 to 42), on the inputs of a
/// stored row. The uncertainty of each sample is derived from the sample: |x| * 2^-10.
fn new_calls(first: bool, values: &[f64], coeffs: &[f64]) -> Outcome<Vec<Call>> {
    let sd = |x: &[f64]| {
        x.iter()
            .map(|v| v.abs() * 2f64.powi(-10))
            .collect::<Vec<_>>()
    };
    let mut calls = vec![
        (if first { 35 } else { 34 }, values.to_vec()),
        (if first { 37 } else { 36 }, coeffs.to_vec()),
        (42, vec![as_number(values.len())?]),
    ];
    if !first {
        let n = as_number(values.len())?;
        calls.push((38, [vec![n], values.to_vec(), sd(values)].concat()));
        calls.push((39, [vec![n], coeffs.to_vec(), sd(coeffs)].concat()));
        calls.push((
            40,
            [
                vec![0.25, as_number(coeffs.len())?],
                coeffs.to_vec(),
                sd(coeffs),
            ]
            .concat(),
        ));
        if let [re, im, ..] = *values {
            calls.push((
                41,
                vec![re, im, re.abs() * 2f64.powi(-10), im.abs() * 2f64.powi(-10)],
            ));
        }
    }
    Ok(calls)
}

fn algebra_calls<T: Float>(row: &Row<'_>) -> Outcome<Vec<Call>> {
    let a = row.list::<T>("a")?;
    let adding = row.get("op")? == "add";
    let mut args = vec![as_number(a.len())?];
    if !adding {
        args.insert(0, row.raw("out_len")?);
    }
    args.extend(a);
    args.extend(row.list::<T>("b")?);
    let mut calls = vec![(if adding { 15 } else { 16 }, args)];
    calls.push((21, row.list::<T>("a")?));
    calls.push((22, row.list::<T>("a")?));
    // Empty and NaN left inputs make argument-order faults observable.
    if adding {
        let b = row.list::<T>("b")?;
        calls.push((15, [vec![0.0], b.clone()].concat()));
        calls.push((15, [vec![1.0, f64::NAN], b].concat()));
    }
    Ok(calls)
}

fn series_calls<T: Float>(base: &str, row: &Row<'_>) -> Outcome<Vec<Call>> {
    let id = if base == "roots" {
        18
    } else {
        match row.get("op")? {
            "derivative" => 12,
            "integral" => 13,
            _ => 14,
        }
    };
    let mut args = vec![row.number::<T>("a")?, row.number::<T>("b")?];
    args.extend(row.list::<T>("coeffs")?);
    Ok(vec![(id, args)])
}

fn adaptive_calls<T: Float>(row: &Row<'_>) -> Outcome<Vec<Call>> {
    let cap = row.get("cap")?;
    let (c, w) = cap.split_once('/').unwrap_or((cap, cap));
    let args = vec![
        row.number::<T>("a")?,
        row.number::<T>("b")?,
        row.number::<T>("tol")?,
        c.parse()?,
        w.parse()?,
    ];
    Ok(vec![(20, args)])
}

fn calls_for<T: Float>(base: &str, row: &Row<'_>) -> Outcome<Vec<Call>> {
    Ok(match base {
        "points" => {
            let first = row.is_first();
            let n = row.raw("n")?;
            vec![
                (u32::from(!first), vec![n]),
                (if first { 8 } else { 9 }, vec![n]),
            ]
        }
        "coeffs" => coeffs_calls::<T>(row)?,
        "eval" => eval_calls::<T>(row)?,
        "interp" => {
            let mut args = vec![row.number::<T>("x")?];
            args.extend(row.list::<T>("values")?);
            vec![(if row.is_first() { 11 } else { 10 }, args)]
        }
        "calculus" | "roots" => series_calls::<T>(base, row)?,
        "algebra" => algebra_calls::<T>(row)?,
        "eigen" => {
            let mut args = vec![row.raw("n")?];
            args.extend(row.list::<T>("h")?);
            vec![(17, args)]
        }
        "adaptive" => adaptive_calls::<T>(row)?,
        _ => return Err(format!("unknown table {base}").into()),
    })
}

/// The status code and error name of a core error.
fn core_status(e: &ricemath_cheb::Error) -> (i32, String) {
    let record = error_record(e);
    let name: String = record
        .name
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(u8::from_ne_bytes(c.to_ne_bytes())))
        .collect();
    let name = if name.is_empty() {
        String::from("-")
    } else {
        name
    };
    (error_status(e), name)
}

/// Emit C detail from the core error and the argument order of the C header.
fn matlab_detail(id: u32, error: Option<&ricemath_cheb::Error>) -> Outcome<String> {
    let Some(error) = error else {
        return Ok(String::from("-"));
    };
    let routine = FUNCTION_NAMES
        .get(usize::try_from(id)?)
        .ok_or("unknown function")?
        .to_str()?;
    let prefix = format!("int32_t rm_cheb_{routine}(");
    let declaration = include_str!("../../capi/include/ricemath_cheb.h")
        .lines()
        .find_map(|line| line.strip_prefix(&prefix))
        .ok_or("missing C declaration")?;
    let inputs: Vec<_> = declaration
        .split(", ")
        .filter_map(|p| p.rsplit(' ').next())
        .map(|p| p.trim_start_matches('*'))
        .collect();
    let detail = ricemath_cheb_capi::fault_of(error, &inputs).detail();
    let reason: String = detail
        .reason
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(u8::from_ne_bytes(c.to_ne_bytes())))
        .collect();
    Ok(format!(
        "{}\t{}\t{}\t{}\t{reason}\t{error}",
        detail.code, detail.set, detail.expected, detail.found
    ))
}

struct Replay {
    suffix: &'static str,
    count: usize,
    failed: bool,
}

impl Replay {
    fn kind(&self) -> &'static str {
        if self.suffix.is_empty() { "f64" } else { "f32" }
    }

    fn report(&mut self, message: &str) -> Outcome<()> {
        writeln!(std::io::stderr(), "{} {message}", self.kind())?;
        self.failed = true;
        Ok(())
    }

    /// Compare the coefficients of `from_fn` with the fixture, within its bound.
    fn check_from_fn(&mut self, at: &str, row: &Row<'_>, out: &[f64]) -> Outcome<()> {
        let expected = row
            .get("coeffs")?
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<f64>, _>>()?;
        let eps = if self.suffix.is_empty() {
            f64::EPSILON
        } else {
            f64::from(f32::EPSILON)
        };
        let bound = row.raw("k_f")?
            * eps
            * (row.raw("vscale")? + row.raw("dscale")?)
            * row.raw("n")?.sqrt();
        assert_eq!(out.len(), expected.len());
        for (i, (&y, &c)) in out.iter().zip(&expected).enumerate() {
            if !y.is_finite() || (y - c).abs() > bound {
                self.report(&format!(
                    "{at} from_fn coefficient {i}: {y} vs {c}, bound {bound}"
                ))?;
            }
        }
        Ok(())
    }

    /// Run one call natively and write its result line.
    fn emit<T: Float>(
        &mut self,
        at: &str,
        row: &Row<'_>,
        (id, args): Call,
        sink: &mut impl Write,
    ) -> Outcome<()> {
        // Calls 34 to 42 (fast transforms, `_u` functions) are only in the second output,
        // selected by `--uncertainty-cases`; the default output keeps the older cases.
        let wanted = std::env::args().any(|a| a == "--uncertainty-cases");
        if (34..=42).contains(&id) != wanted {
            return Ok(());
        }
        let test = row.get("function").unwrap_or("-");
        let mut input = args.clone();
        if id == 19 || id == 20 {
            let index = TEST_FUNCTION_NAMES
                .iter()
                .position(|&n| n == test)
                .ok_or_else(|| format!("unknown test function {test}"))?;
            input.insert(0, as_number(index)?);
        }
        let mut out = Vec::new();
        let result = call::<T>(id, &input, &mut out);
        if std::env::args().any(|a| a == "--matlab-details") {
            let error = match &result {
                Err(Fault::Core(e)) => Some(e),
                Err(Fault::BadCall(e)) => return Err(format!("bad call: {e}").into()),
                Ok(()) => None,
            };
            writeln!(sink, "{}", matlab_detail(id, error)?)?;
            self.count += 1;
            return Ok(());
        }
        let (status, name) = match result {
            Ok(()) => (0, String::from("-")),
            Err(Fault::Core(e)) => core_status(&e),
            Err(Fault::BadCall(e)) => {
                self.report(&format!("{at}: BadCall {e}"))?;
                (100, String::from("-"))
            }
        };
        if id == 19 && status == 0 {
            self.check_from_fn(at, row, &out)?;
        }
        let routine = FUNCTION_NAMES
            .get(usize::try_from(id)?)
            .ok_or_else(|| format!("unknown function {id}"))?
            .to_str()?;
        let results = if status == 0 {
            hex(&out)
        } else {
            String::from("-")
        };
        writeln!(
            sink,
            "R\t{}\t{routine}\t{at}\t{test}\t{}\t{status}\t{results}\t{name}",
            self.kind(),
            hex(&args)
        )?;
        self.count += 1;
        Ok(())
    }

    fn table<T: Float>(&mut self, base: &str, text: &str, sink: &mut impl Write) -> Outcome<()> {
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let (_, header) = lines.next().ok_or("empty table")?;
        let columns: Vec<_> = header.split('\t').collect();
        let mut point_sets = std::collections::BTreeSet::new();
        for (line, text) in lines {
            let row = Row {
                columns: &columns,
                fields: text.split('\t').collect(),
            };
            assert_eq!(row.fields.len(), columns.len());
            if base == "points" && !point_sets.insert((row.get("kind")?, row.get("n")?)) {
                continue;
            }
            let at = format!("{base}{}.tsv:{}", self.suffix, line + 1);
            for request in calls_for::<T>(base, &row)? {
                self.emit::<T>(&at, &row, request, sink)?;
            }
        }
        Ok(())
    }
}

fn data_list<T: Float>(s: &str) -> Outcome<Vec<f64>> {
    if s.is_empty() || s == "-" {
        return Ok(vec![]);
    }
    s.split(',')
        .map(|x| Ok(T::from_f64(x.parse()?).to_f64()))
        .collect()
}
fn data_number<T: Float>(s: &str) -> Outcome<f64> {
    Ok(T::from_f64(s.parse()?).to_f64())
}
fn bary_calls<T: Float>(f: &[&str]) -> Outcome<Vec<Call>> {
    let field = |n| f.get(n).copied().ok_or("missing field");
    let list = data_list::<T>;
    let number = data_number::<T>;
    let mut calls = Vec::new();
    for (first, id) in [(false, 29), (true, 30)] {
        if field(0)? == "error" {
            for case in f.get(1..).ok_or("missing cases")? {
                let y = match *case {
                    "empty" => vec![],
                    "large" => vec![0.0; 4098],
                    "values_nan" | "order" => vec![f64::NAN],
                    "values_inf" => vec![f64::INFINITY],
                    _ => vec![1.0],
                };
                let x = if *case == "x_inf" {
                    f64::INFINITY
                } else {
                    f64::NAN
                };
                calls.push((id, [vec![x], y].concat()));
            }
        } else {
            let offset = if first { 4 } else { 2 };
            let y = list(field(offset)?)?;
            let mut nodes = vec![T::ZERO; y.len()];
            if first {
                ricemath_cheb::chebyshev_points_first(&mut nodes)?;
            } else {
                ricemath_cheb::chebyshev_points_second(&mut nodes)?;
            }
            for q in field(offset + 1)?.split(';') {
                let x = q.split(',').next().ok_or("missing query")?;
                let x = if let Some(j) = x.strip_prefix('n') {
                    nodes
                        .get(j.parse::<usize>()?)
                        .ok_or("missing node")?
                        .to_f64()
                } else {
                    number(x)?
                };
                calls.push((id, [vec![x], y.clone()].concat()));
            }
        }
    }
    Ok(calls)
}
fn data_calls<T: Float>(base: &str, f: &[&str]) -> Outcome<Vec<Call>> {
    let field = |n| f.get(n).copied().ok_or("missing field");
    let list = data_list::<T>;
    let number = data_number::<T>;
    let call = match base {
        "monomial" => {
            let id = match field(0)? {
                "series_multiply_x" => 21,
                "series_from_monomial" => 22,
                _ => 23,
            };
            let a = if field(1)? == "error" {
                if field(2)? == "empty" {
                    vec![]
                } else {
                    vec![f64::NAN]
                }
            } else {
                list(field(1)?)?
            };
            (id, a)
        }
        "calculus2" => {
            let mut a = vec![number(field(1)?)?, number(field(2)?)?];
            let id = match field(0)? {
                "derivative_at" => {
                    a.push(number(field(4)?)?);
                    24
                }
                "derivative_n" => {
                    a.push(field(6)?.parse()?);
                    25
                }
                _ => {
                    a.extend([number(field(4)?)?, number(field(5)?)?]);
                    26
                }
            };
            a.extend(list(field(3)?)?);
            (id, a)
        }
        "quad_weights" => {
            return Ok(vec![
                (27, vec![field(1)?.parse()?]),
                (28, vec![field(1)?.parse()?]),
            ]);
        }
        "extrema" => (
            31,
            [
                vec![number(field(1)?)?, number(field(2)?)?],
                list(field(3)?)?,
            ]
            .concat(),
        ),
        "quotient_compose" => {
            let a = list(field(1)?)?;
            (
                if field(0)? == "series_quotient" {
                    32
                } else {
                    33
                },
                [
                    vec![field(3)?.parse()?, as_number(a.len())?],
                    a,
                    list(field(2)?)?,
                ]
                .concat(),
            )
        }
        _ => return bary_calls::<T>(f),
    };
    Ok(vec![call])
}
fn extra<T: Float>(state: &mut Replay, sink: &mut impl Write) -> Outcome<()> {
    for base in [
        "monomial",
        "calculus2",
        "quad_weights",
        "bary_derivative",
        "extrema",
        "quotient_compose",
    ] {
        let path = format!(
            "{}/../tests/data/{base}{}.tsv",
            env!("CARGO_MANIFEST_DIR"),
            state.suffix
        );
        let text = std::fs::read_to_string(path)?;
        for (line, text) in text
            .lines()
            .enumerate()
            .filter(|(_, s)| !s.starts_with('#'))
        {
            let fields: Vec<_> = text.split('\t').collect();
            let row = Row {
                columns: &[],
                fields: vec![],
            };
            for request in data_calls::<T>(base, &fields)? {
                state.emit::<T>(
                    &format!("{base}{}.tsv:{}", state.suffix, line + 1),
                    &row,
                    request,
                    sink,
                )?;
            }
        }
    }
    Ok(())
}

fn replay<T: Float>(
    suffix: &'static str,
    tables: &[(&str, &str)],
    sink: &mut impl Write,
) -> Outcome<Replay> {
    let mut state = Replay {
        suffix,
        count: 0,
        failed: false,
    };
    for &(base, text) in tables {
        state.table::<T>(base, text, sink)?;
    }
    extra::<T>(&mut state, sink)?;
    Ok(state)
}

// Callback samples are reference data for bindings without the Rust math functions.
static SAMPLES: std::sync::Mutex<std::collections::BTreeMap<(bool, u32, u64), u64>> =
    std::sync::Mutex::new(std::collections::BTreeMap::new());

fn sample<T: Float>(index: u32, t: f64, single: bool) -> f64 {
    let y = test_function(index, T::from_f64(t)).to_f64();
    SAMPLES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert((single, index, t.to_bits()), y.to_bits());
    y
}

fn main() -> Outcome<ExitCode> {
    macro_rules! tables {
        ($suffix:literal, $($base:literal),*) => {
            &[$(($base, include_str!(concat!("../../tests/fixtures/", $base, $suffix, ".tsv")))),*]
        };
    }
    let samples_only = std::env::args().nth(1).as_deref() == Some("--matlab-samples");
    let mut records = Vec::new();
    let mut sink: Box<dyn Write> = if samples_only {
        Box::new(&mut records)
    } else {
        Box::new(std::io::stdout().lock())
    };
    set_host_stand_in(Some(|h, t| sample::<f64>(h, t, false)));
    let a = replay::<f64>(
        "",
        tables!(
            "", "points", "coeffs", "eval", "interp", "calculus", "algebra", "eigen", "roots",
            "adaptive"
        ),
        &mut sink,
    )?;
    set_host_stand_in(Some(|h, t| sample::<f32>(h, t, true)));
    let b = replay::<f32>(
        "_f32",
        tables!(
            "_f32", "points", "coeffs", "eval", "interp", "calculus", "algebra", "eigen", "roots",
            "adaptive"
        ),
        &mut sink,
    )?;
    if !std::env::args().any(|a| a == "--matlab-details") {
        writeln!(sink, "END {}", a.count + b.count)?;
    }
    if samples_only {
        let mut stdout = std::io::stdout().lock();
        for (&(single, index, t), &y) in SAMPLES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
        {
            writeln!(stdout, "{} {index} {t:016x} {y:016x}", u8::from(single))?;
        }
    }
    Ok(if a.failed || b.failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}
