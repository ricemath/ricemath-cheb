import Foundation
import XCTest

@testable import RiceMathCheb

/// Replay the files of tests/fixtures at the tolerance of each file, as the Java tests do.
final class ReplayTests: XCTestCase {
    static let replayed: Set<String> = [
        "chebyshev_points_first", "chebyshev_points_second", "barycentric_weights_first",
        "barycentric_weights_second", "eval_series_on", "barycentric_eval", "barycentric_eval_first",
        "values_to_coeffs", "values_first_to_coeffs", "definite_integral", "values_to_coeffs_u",
        "coeffs_to_values_u", "eval_series_u",
    ]

    func testReplay() throws {
        var rows = 0
        for f32 in [false, true] {
            let sfx = f32 ? "_f32" : ""
            let eps = f32 ? eps32 : eps64
            rows += try points(readTable("points" + sfx), f32, eps)
            rows += try eval(readTable("eval" + sfx), f32, eps)
            rows += try interp(readTable("interp" + sfx), f32, eps)
            rows += try coeffs(readTable("coeffs" + sfx), f32, eps)
            rows += try integrals(readTable("calculus" + sfx), f32)
            rows += try uncertain(readTable("coeffs" + sfx), f32, eps)
        }
        XCTAssertGreaterThan(rows, 1000, "replayed rows: \(rows)")
        print("replay: \(rows) rows")
    }

    func testFunctionsWithNoReplayData() throws {
        var none: [String] = []
        for name in try headerFunctions() {
            let stem = name.dropFirst("rm_cheb_".count).replacingOccurrences(of: "_f32", with: "")
            if !Self.replayed.contains(stem) && !none.contains(stem) { none.append(stem) }
        }
        for stem in none {
            print("no replay data: \(stem): the Java tests replay no file for it")
        }
    }

    func points(_ table: [[String: String]], _ f32: Bool, _ eps: Double) -> Int {
        for r in table {
            let n = Int(r["n"]!)!
            let j = Int(r["j"]!)!
            let first = r["kind"] == "first"
            let tol = num(r, "k") * eps
            var x = 0.0
            var w = 0.0
            do {
                if f32 {
                    var p = [Float](repeating: 0, count: n)
                    var q = [Float](repeating: 0, count: n)
                    if first {
                        try Cheb.chebyshevPointsFirst(&p)
                        try Cheb.barycentricWeightsFirst(&q)
                    } else {
                        try Cheb.chebyshevPointsSecond(&p)
                        try Cheb.barycentricWeightsSecond(&q)
                    }
                    x = Double(p[j])
                    w = Double(q[j])
                } else {
                    var p = [Double](repeating: 0, count: n)
                    var q = [Double](repeating: 0, count: n)
                    if first {
                        try Cheb.chebyshevPointsFirst(&p)
                        try Cheb.barycentricWeightsFirst(&q)
                    } else {
                        try Cheb.chebyshevPointsSecond(&p)
                        try Cheb.barycentricWeightsSecond(&q)
                    }
                    x = p[j]
                    w = q[j]
                }
            } catch { XCTFail("points n=\(n): \(error)") }
            near(x, num(r, "x"), tol, "points \(r["kind"]!) n=\(n) j=\(j)")
            near(w, num(r, "w"), tol, "weights \(r["kind"]!) n=\(n) j=\(j)")
        }
        return table.count
    }

    func eval(_ table: [[String: String]], _ f32: Bool, _ eps: Double) -> Int {
        for r in table {
            let tol = num(r, "k") * eps * (num(r, "csum") + num(r, "dterm"))
            var got = Double.nan
            do {
                if f32 {
                    got = Double(try Cheb.evalSeriesOn(IntervalF32(Float(num(r, "a")), Float(num(r, "b"))),
                        list32(r["coeffs"]!), Float(num(r, "t"))))
                } else {
                    got = try Cheb.evalSeriesOn(Interval(num(r, "a"), num(r, "b")), list64(r["coeffs"]!), num(r, "t"))
                }
            } catch { XCTFail("eval: \(error)") }
            near(got, num(r, "o"), tol, "eval \(r["set"]!) t=\(r["t"]!)")
        }
        return table.count
    }

    func interp(_ table: [[String: String]], _ f32: Bool, _ eps: Double) -> Int {
        for r in table {
            let tol = num(r, "k") * eps * num(r, "lam")
            let first = r["kind"] == "first"
            var got = Double.nan
            do {
                if f32 {
                    let v = list32(r["values"]!)
                    let x = Float(num(r, "x"))
                    got = Double(first ? try Cheb.barycentricEvalFirst(v, x) : try Cheb.barycentricEval(v, x))
                } else {
                    let v = list64(r["values"]!)
                    let x = num(r, "x")
                    got = first ? try Cheb.barycentricEvalFirst(v, x) : try Cheb.barycentricEval(v, x)
                }
            } catch { XCTFail("interp: \(error)") }
            near(got, num(r, "o"), tol, "interp \(r["kind"]!) \(r["function"]!) x=\(r["x"]!)")
        }
        return table.count
    }

    func coeffs(_ table: [[String: String]], _ f32: Bool, _ eps: Double) -> Int {
        for r in table {
            let first = r["kind"] == "first"
            let want = list64(r["coeffs"]!)
            let tol = num(r, "k_vc") * eps * num(r, "vscale")
            var got = [Double](repeating: 0, count: want.count)
            do {
                if f32 {
                    var g = [Float](repeating: 0, count: want.count)
                    let v = list32(r["values"]!)
                    if first { try Cheb.valuesFirstToCoeffs(v, &g) } else { try Cheb.valuesToCoeffs(v, &g) }
                    got = g.map { Double($0) }
                } else {
                    let v = list64(r["values"]!)
                    if first { try Cheb.valuesFirstToCoeffs(v, &got) } else { try Cheb.valuesToCoeffs(v, &got) }
                }
            } catch { XCTFail("coeffs: \(error)") }
            for i in 0..<got.count {
                near(got[i], want[i], tol, "coeffs \(r["function"]!) \(r["kind"]!) i=\(i)")
            }
        }
        return table.count
    }

    func integrals(_ table: [[String: String]], _ f32: Bool) -> Int {
        var count = 0
        for r in table where r["op"] == "definite_integral" {
            let tol = num(r, "k") * num(r, "unit")
            var got = Double.nan
            do {
                if f32 {
                    got = Double(try Cheb.definiteIntegral(IntervalF32(Float(num(r, "a")), Float(num(r, "b"))),
                        list32(r["coeffs"]!)))
                } else {
                    got = try Cheb.definiteIntegral(Interval(num(r, "a"), num(r, "b")), list64(r["coeffs"]!))
                }
            } catch { XCTFail("integral: \(error)") }
            near(got, num(r, "o"), tol, "definite_integral \(r["set"]!)")
            count += 1
        }
        return count
    }

    /// A standard deviation of zero must give the plain result and a zero deviation.
    func uncertain(_ table: [[String: String]], _ f32: Bool, _ eps: Double) -> Int {
        for r in table where r["kind"] == "second" {
            let want = list64(r["coeffs"]!)
            let n = want.count
            let tol = num(r, "k_vc") * eps * num(r, "vscale")
            let values = list64(r["values"]!)
            let vmax = values.map { abs($0) }.max() ?? 0
            var got = [Double](repeating: 0, count: n)
            var gotStd = [Double](repeating: 0, count: n)
            var back = [Double](repeating: 0, count: n)
            var backStd = [Double](repeating: 0, count: n)
            var plain = 0.0
            var u = (0.0, 0.0)
            do {
                if f32 {
                    var g = [Float](repeating: 0, count: n), gs = g, b = g, bs = g
                    try Cheb.valuesToCoeffsU(list32(r["values"]!), [Float](repeating: 0, count: n), &g, &gs)
                    try Cheb.coeffsToValuesU(list32(r["coeffs"]!), [Float](repeating: 0, count: n), &b, &bs)
                    got = g.map { Double($0) }
                    gotStd = gs.map { Double($0) }
                    back = b.map { Double($0) }
                    backStd = bs.map { Double($0) }
                    let c = list32(r["coeffs"]!)
                    let e = try Cheb.evalSeriesU(c, [Float](repeating: 0, count: n), 0.25)
                    plain = Double(try Cheb.evalSeries(c, 0.25))
                    u = (Double(e.value), Double(e.stdDev))
                } else {
                    let zero = [Double](repeating: 0, count: n)
                    try Cheb.valuesToCoeffsU(values, zero, &got, &gotStd)
                    try Cheb.coeffsToValuesU(want, zero, &back, &backStd)
                    let e = try Cheb.evalSeriesU(want, zero, 0.25)
                    plain = try Cheb.evalSeries(want, 0.25)
                    u = (e.value, e.stdDev)
                }
            } catch { XCTFail("uncertain: \(error)") }
            for i in 0..<n {
                near(got[i], want[i], tol, "values_to_coeffs_u \(r["function"]!) i=\(i)")
                near(gotStd[i], 0, 0, "values_to_coeffs_u std \(r["function"]!) i=\(i)")
                near(back[i], values[i], tol * Double(n) + eps * 8 * vmax, "coeffs_to_values_u \(r["function"]!) i=\(i)")
                near(backStd[i], 0, 0, "coeffs_to_values_u std \(r["function"]!) i=\(i)")
            }
            near(u.0, plain, 0, "eval_series_u \(r["function"]!)")
            near(u.1, 0, 0, "eval_series_u std \(r["function"]!)")
        }
        return 3
    }
}
