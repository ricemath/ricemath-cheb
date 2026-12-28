import Foundation
import XCTest

@testable import RiceMathCheb

final class ErrorTests: XCTestCase {
    func testEmptySlice() {
        var out = [Double]()
        XCTAssertThrowsError(try Cheb.chebyshevPointsFirst(&out)) { error in
            guard let e = error as? ChebError else { return XCTFail("wrong type \(error)") }
            XCTAssertEqual(e.kind, .emptySlice)
            XCTAssertEqual(e.field, "out")
            XCTAssertEqual(e.argumentPosition, 0)
            XCTAssertEqual(e.kindName, "empty_slice")
            XCTAssertEqual(e.description, "empty_slice at out (argument 0)")
        }
    }

    func testLengthMismatch() {
        var coeffs = [Double](repeating: 0, count: 3)
        XCTAssertThrowsError(try Cheb.valuesToCoeffs([1, 2, 3, 4], &coeffs)) { error in
            XCTAssertEqual((error as? ChebError)?.kind, .lengthMismatch)
        }
    }

    func testTooLarge() {
        var out = [Double](repeating: 0, count: 5000)
        XCTAssertThrowsError(try Cheb.chebyshevPointsSecond(&out)) { error in
            XCTAssertEqual((error as? ChebError)?.kind, .tooLarge)
        }
    }

    func testInvalidInput() {
        XCTAssertThrowsError(try Cheb.evalSeries([1, 2, 3], Double.nan)) { error in
            XCTAssertEqual((error as? ChebError)?.kind, .invalidInput)
        }
        XCTAssertThrowsError(try Cheb.definiteIntegral(Interval(1, -1), [1, 2])) { error in
            XCTAssertEqual((error as? ChebError)?.kind, .invalidInput)
        }
    }

    func testFloatFormThrows() {
        var out = [Float]()
        XCTAssertThrowsError(try Cheb.chebyshevPointsFirst(&out)) { error in
            XCTAssertEqual((error as? ChebError)?.kind, .emptySlice)
        }
    }

    func testVersion() {
        XCTAssertFalse(Cheb.version().isEmpty)
    }
}
