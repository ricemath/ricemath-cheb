//! Emit native result bits for the Node fixture replay.
use ricemath_cheb::{Float, Interval};
use ricemath_cheb_capi::{error_record, error_status};
use ricemath_cheb_wasm::{
    FUNCTION_NAMES, Fault, TEST_FUNCTION_NAMES, call, set_host_stand_in, test_function,
};

fn hex(values: &[f64]) -> String {
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}
fn replay<T: Float>(suffix: &str, tables: &[(&str, &str)], failed: &mut bool) -> usize {
    let mut count = 0;
    let kind = if suffix.is_empty() { "f64" } else { "f32" };
    for &(base, text) in tables {
        // Reader and input columns follow capi/tests/replay.rs and callbacks.rs.
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().1.split('\t').collect();
        let mut point_sets = std::collections::BTreeSet::new();
        for (line, row) in lines {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let get = |name| fields[columns.iter().position(|&c| c == name).unwrap()];
            let raw = |name| get(name).parse::<f64>().unwrap();
            let number = |name| T::from_f64(raw(name)).to_f64();
            let list = |name| -> Vec<f64> {
                if get(name) == "-" {
                    Vec::new()
                } else {
                    get(name)
                        .split(',')
                        .map(|v| T::from_f64(v.parse().unwrap()).to_f64())
                        .collect()
                }
            };
            if base == "points" && !point_sets.insert((get("kind"), get("n"))) {
                continue;
            }
            let first = columns.contains(&"kind") && get("kind") == "first";
            let test = if columns.contains(&"function") {
                get("function")
            } else {
                "-"
            };
            let mut calls = Vec::new();
            let mut add = |id, head: Vec<f64>, tail: Vec<f64>| {
                calls.push((id, [head, tail].concat()));
            };
            match base {
                "points" => {
                    add(if first { 0 } else { 1 }, vec![raw("n")], vec![]);
                    add(if first { 8 } else { 9 }, vec![raw("n")], vec![]);
                }
                "coeffs" => {
                    add(if first { 6 } else { 4 }, vec![], list("values"));
                    add(if first { 7 } else { 5 }, vec![], list("coeffs"));
                    if !first {
                        add(19, vec![number("a"), number("b"), raw("n")], vec![]);
                    }
                }
                "eval" => {
                    let iv = Interval::new(T::from_f64(raw("a")), T::from_f64(raw("b"))).unwrap();
                    add(
                        2,
                        vec![iv.to_unit(T::from_f64(raw("t"))).to_f64()],
                        list("coeffs"),
                    );
                    add(
                        3,
                        vec![number("a"), number("b"), number("t")],
                        list("coeffs"),
                    );
                }
                "interp" => add(
                    if first { 11 } else { 10 },
                    vec![number("x")],
                    list("values"),
                ),
                "calculus" | "roots" => {
                    let id = if base == "roots" {
                        18
                    } else {
                        match get("op") {
                            "derivative" => 12,
                            "integral" => 13,
                            _ => 14,
                        }
                    };
                    add(id, vec![number("a"), number("b")], list("coeffs"));
                }
                "algebra" => {
                    let a = list("a");
                    let mut head = vec![a.len() as f64];
                    if get("op") != "add" {
                        head.insert(0, raw("out_len"));
                    }
                    add(
                        if get("op") == "add" { 15 } else { 16 },
                        head,
                        [a, list("b")].concat(),
                    );
                }
                "eigen" => add(17, vec![raw("n")], list("h")),
                "adaptive" => {
                    let cap = get("cap");
                    let (c, w) = cap.split_once('/').unwrap_or((cap, cap));
                    add(
                        20,
                        vec![
                            number("a"),
                            number("b"),
                            number("tol"),
                            c.parse().unwrap(),
                            w.parse().unwrap(),
                        ],
                        vec![],
                    );
                }
                _ => unreachable!(),
            }
            // Empty and NaN left inputs make argument-order faults observable.
            if base == "algebra" && get("op") == "add" {
                add(15, vec![0.0], list("b"));
                add(15, vec![1.0, f64::NAN], list("b"));
            }
            for (id, args) in calls {
                let at = format!("{base}{suffix}.tsv:{}", line + 1);
                let mut input = args.clone();
                if id >= 19 {
                    input.insert(
                        0,
                        TEST_FUNCTION_NAMES.iter().position(|&n| n == test).unwrap() as f64,
                    );
                }
                let mut out = Vec::new();
                let (status, name) = match call::<T>(id, &input, &mut out) {
                    Ok(()) => (0, String::from("-")),
                    Err(Fault::Core(e)) => {
                        let record = error_record(&e);
                        let name: String = record
                            .name
                            .iter()
                            .take_while(|&&c| c != 0)
                            .map(|&c| c as u8 as char)
                            .collect();
                        (
                            error_status(&e),
                            if name.is_empty() {
                                String::from("-")
                            } else {
                                name
                            },
                        )
                    }
                    Err(Fault::BadCall(e)) => {
                        eprintln!("{kind} {at}: BadCall {e}");
                        *failed = true;
                        (100, String::from("-"))
                    }
                };
                if id == 19 && status == 0 {
                    let expected: Vec<f64> = get("coeffs")
                        .split(',')
                        .map(|v| v.parse().unwrap())
                        .collect();
                    let eps = if suffix.is_empty() {
                        f64::EPSILON
                    } else {
                        f64::from(f32::EPSILON)
                    };
                    let bound =
                        raw("k_f") * eps * (raw("vscale") + raw("dscale")) * raw("n").sqrt();
                    assert_eq!(out.len(), expected.len());
                    for (i, (&y, &c)) in out.iter().zip(&expected).enumerate() {
                        if !y.is_finite() || (y - c).abs() > bound {
                            eprintln!(
                                "{kind} {at} from_fn coefficient {i}: {y} vs {c}, bound {bound}"
                            );
                            *failed = true;
                        }
                    }
                }
                let routine = FUNCTION_NAMES[id as usize].to_str().unwrap();
                let results = if status == 0 {
                    hex(&out)
                } else {
                    String::from("-")
                };
                println!(
                    "R\t{kind}\t{routine}\t{at}\t{test}\t{}\t{status}\t{results}\t{name}",
                    hex(&args)
                );
                count += 1;
            }
        }
    }
    count
}
fn main() {
    macro_rules! tables {
        ($suffix:literal) => {
            &[
                (
                    "points",
                    include_str!(concat!("../../tests/fixtures/points", $suffix, ".tsv")),
                ),
                (
                    "coeffs",
                    include_str!(concat!("../../tests/fixtures/coeffs", $suffix, ".tsv")),
                ),
                (
                    "eval",
                    include_str!(concat!("../../tests/fixtures/eval", $suffix, ".tsv")),
                ),
                (
                    "interp",
                    include_str!(concat!("../../tests/fixtures/interp", $suffix, ".tsv")),
                ),
                (
                    "calculus",
                    include_str!(concat!("../../tests/fixtures/calculus", $suffix, ".tsv")),
                ),
                (
                    "algebra",
                    include_str!(concat!("../../tests/fixtures/algebra", $suffix, ".tsv")),
                ),
                (
                    "eigen",
                    include_str!(concat!("../../tests/fixtures/eigen", $suffix, ".tsv")),
                ),
                (
                    "roots",
                    include_str!(concat!("../../tests/fixtures/roots", $suffix, ".tsv")),
                ),
                (
                    "adaptive",
                    include_str!(concat!("../../tests/fixtures/adaptive", $suffix, ".tsv")),
                ),
            ]
        };
    }
    let mut failed = false;
    set_host_stand_in(Some(test_function::<f64>));
    let a = replay::<f64>("", tables!(""), &mut failed);
    set_host_stand_in(Some(|h, t| f64::from(test_function::<f32>(h, t as f32))));
    let b = replay::<f32>("_f32", tables!("_f32"), &mut failed);
    println!("END {}", a + b);
    if failed {
        std::process::exit(1);
    }
}
