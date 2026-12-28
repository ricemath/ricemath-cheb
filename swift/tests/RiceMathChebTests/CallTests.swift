import Foundation
import XCTest

@testable import RiceMathCheb

final class CallTests: XCTestCase {
    func testFromFnAndIntegral() throws {
        var coeffs = [Double](repeating: 0, count: 9)
        var work = [Double](repeating: 0, count: 64)
        try Cheb.fromFn({ exp($0) }, Interval.unit, &coeffs, &work)
        near(try Cheb.evalSeries(coeffs, 0.5), exp(0.5), 1e-6, "exp(0.5)")
        near(try Cheb.definiteIntegral(Interval.unit, coeffs), exp(1.0) - exp(-1.0), 1e-6, "area")
    }

    func testFloatFromFn() throws {
        var coeffs = [Float](repeating: 0, count: 9)
        var work = [Float](repeating: 0, count: 64)
        try Cheb.fromFn({ Float(exp(Double($0))) }, IntervalF32.unit, &coeffs, &work)
        near(Double(try Cheb.evalSeries(coeffs, 0.5)), exp(0.5), 1e-4, "exp(0.5)")
    }

    func testAdaptiveAndRoots() throws {
        var coeffs = [Double](repeating: 0, count: 65)
        var work = [Double](repeating: 0, count: 65)
        let len = try Cheb.fromFnAdaptive({ $0 * $0 - 0.25 }, Interval.unit, 1e-12, &coeffs, &work)
        XCTAssertGreaterThan(len, 0)
        var roots = [Double](repeating: 0, count: len)
        var rwork = [Double](repeating: 0, count: len * len + 2 * len + 8)
        let count = try Cheb.roots(Interval.unit, Array(coeffs[0..<len]), &roots, &rwork)
        XCTAssertEqual(count, 2)
        let found = roots[0..<count].sorted()
        near(found[0], -0.5, 1e-9, "root")
        near(found[1], 0.5, 1e-9, "root")
    }

    func testMinimax() throws {
        let need = try Cheb.minimaxWorkLen(3)
        var coeffs = [Double](repeating: 0, count: 4)
        var work = [Double](repeating: 0, count: need)
        let r = try Cheb.minimax({ exp($0) }, Interval.unit, 1e-10, 50, &coeffs, &work)
        XCTAssertGreaterThan(r.iterations, 0)
        XCTAssertFalse(Cheb.statusName(r.status).isEmpty)
    }

    func testSeriesAdd() throws {
        var out = [Double](repeating: 0, count: 3)
        try Cheb.seriesAdd([1, 2], [3, 0, 4], &out)
        XCTAssertEqual(out, [4, 2, 4])
    }

    func testFastWorkLenBothForms() throws {
        XCTAssertEqual(try Cheb.fastWorkLen(16), try Cheb.fastWorkLenF32(16))
    }
}
