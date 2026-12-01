//! Compare serial C results with calls from four threads.
use ricemath_cheb::{Error, Float};
use ricemath_cheb_capi::*;
use std::ffi::c_void;

// These formulas and their operation order come from tests/common/mod.rs::func.
fn named<T: Float>(name: &str) -> fn(T) -> T {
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
        _ => panic!("unknown function {name}"),
    }
}
struct Probe<T> {
    f: fn(T) -> T,
    calls: usize,
}
fn output<T>(s: &mut [T]) -> RmChebSliceMut<T> {
    RmChebSliceMut {
        ptr: if s.is_empty() {
            std::ptr::null_mut()
        } else {
            s.as_mut_ptr()
        },
        len: s.len(),
    }
}
fn record() -> RmChebError {
    let mut e = error_record(&Error::EmptySlice { name: "sentinel" });
    // SAFETY: e is live, aligned, and writable.
    assert_eq!(unsafe { rm_cheb_last_error(&mut e) }, 0);
    e
}
unsafe extern "C" fn trampoline(t: f64, ctx: *mut c_void) -> f64 {
    // SAFETY: each caller passes its exclusive live Probe<f64>.
    let probe = unsafe { &mut *ctx.cast::<Probe<f64>>() };
    probe.calls += 1;
    (probe.f)(t)
}
struct Case {
    routine: &'static str,
    row: usize,
    iv: RmChebInterval<f64>,
    c: Vec<f64>,
    x: f64,
    degree: usize,
    f: fn(f64) -> f64,
}
type Answer = (i32, Vec<u64>, RmChebError);
fn run(case: &Case) -> Answer {
    let mut probe = Probe {
        f: case.f,
        calls: 0,
    };
    let mut count = usize::MAX;
    let mut out = vec![
        0.0;
        match case.routine {
            "eval" => 1,
            "roots" => case.degree.max(1),
            _ => case.c.len(),
        }
    ];
    let mut work = vec![
        0.0;
        if case.routine == "roots" {
            (case.degree * case.degree + 2 * case.degree).max(1)
        } else {
            case.c.len()
        }
    ];
    let input = RmChebSlice {
        ptr: if case.c.is_empty() {
            std::ptr::null()
        } else {
            case.c.as_ptr()
        },
        len: case.c.len(),
    };
    // SAFETY: all vectors are live and disjoint; scalars and the probe are exclusive.
    let status = unsafe {
        match case.routine {
            "eval" => rm_cheb_eval_series_on(case.iv, input, case.x, &mut out[0]),
            "roots" => rm_cheb_roots(
                case.iv,
                input,
                output(&mut out),
                output(&mut work),
                &mut count,
            ),
            _ => rm_cheb_from_fn(
                Some(trampoline),
                (&mut probe as *mut Probe<f64>).cast(),
                case.iv,
                output(&mut out),
                output(&mut work),
            ),
        }
    };
    let error = record();
    let mut bits: Vec<_> = out.iter().map(|v| v.to_bits()).collect();
    bits.push(count as u64);
    bits.push(probe.calls as u64);
    (status, bits, record())
}
#[test]
fn threads_match_serial() {
    let started = std::time::Instant::now();
    let mut cases = Vec::new();
    let mut counts = Vec::new();
    for (routine, text) in [
        ("eval", include_str!("../../tests/fixtures/eval.tsv")),
        ("roots", include_str!("../../tests/fixtures/roots.tsv")),
        ("coeffs", include_str!("../../tests/fixtures/coeffs.tsv")),
    ] {
        // Reader and decimal input rule from capi/tests/replay.rs.
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.starts_with('#'));
        let columns: Vec<_> = lines.next().unwrap().1.split('\t').collect();
        let start = cases.len();
        for (line, row) in lines {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), columns.len());
            let r: std::collections::BTreeMap<_, _> = columns.iter().copied().zip(fields).collect();
            let number = |name| r[name].parse::<f64>().unwrap();
            if routine == "coeffs" && r["kind"] != "second" {
                continue;
            }
            let c = if routine == "coeffs" {
                vec![0.0; r["n"].parse().unwrap()]
            } else if r["coeffs"] == "-" {
                Vec::new()
            } else {
                r["coeffs"].split(',').map(|v| v.parse().unwrap()).collect()
            };
            cases.push(Case {
                routine,
                row: line + 1,
                iv: RmChebInterval {
                    a: number("a"),
                    b: number("b"),
                },
                c,
                x: if routine == "eval" { number("t") } else { 0.0 },
                degree: if routine == "roots" {
                    r["deg"].parse().unwrap()
                } else {
                    0
                },
                f: named(if routine == "coeffs" {
                    r["function"]
                } else {
                    "const3"
                }),
            });
        }
        let count = cases.len() - start;
        assert!(count > 0);
        counts.push((routine, count));
        for invalid_interval in [false, true] {
            cases.push(Case {
                routine,
                row: 0,
                iv: if invalid_interval {
                    RmChebInterval { a: 2.0, b: 1.0 }
                } else {
                    RmChebInterval { a: -1.0, b: 1.0 }
                },
                c: if invalid_interval {
                    vec![1.0, 1.0]
                } else {
                    Vec::new()
                },
                x: 0.0,
                degree: 1,
                f: named("line"),
            });
        }
    }
    // Build the reference in one thread, with its own error record.
    let expected = std::thread::scope(|s| {
        s.spawn(|| cases.iter().map(|c| run(c)).collect::<Vec<_>>())
            .join()
            .unwrap()
    });
    for (case, answer) in cases.iter().zip(&expected) {
        if case.row == 0 {
            assert_ne!(answer.0, 0, "{} error probe", case.routine);
        }
    }
    std::thread::scope(|s| {
        for offset in 0..4 {
            let (cases, expected) = (&cases, &expected);
            s.spawn(move || {
                for repeat in 0..5 {
                    for step in 0..cases.len() {
                        let i = (step + offset) % cases.len();
                        let case = &cases[i];
                        assert_eq!(
                            run(case),
                            expected[i],
                            "{} row {} thread {offset} repeat {repeat}",
                            case.routine,
                            case.row
                        );
                    }
                }
            });
        }
    });
    println!(
        "thread rows {counts:?}; 4 threads x 5 repeats; {:.3} seconds",
        started.elapsed().as_secs_f64()
    );
}
