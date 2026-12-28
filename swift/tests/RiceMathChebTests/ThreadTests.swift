import Foundation
import XCTest

@testable import RiceMathCheb

final class ThreadTests: XCTestCase {
    func testFourThreads() async throws {
        let coeffs: [Double] = [1, 0.5, 0.25, 0.125]
        let want = try Cheb.evalSeries(coeffs, 0.3)
        let results = try await withThrowingTaskGroup(of: Double.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var last = 0.0
                    for _ in 0..<2000 { last = try Cheb.evalSeries(coeffs, 0.3) }
                    return last
                }
            }
            var all: [Double] = []
            for try await value in group { all.append(value) }
            return all
        }
        XCTAssertEqual(results.count, 4)
        for value in results { XCTAssertEqual(value, want) }
    }
}
