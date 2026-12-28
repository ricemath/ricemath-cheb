import Foundation
import XCTest

@testable import RiceMathCheb

final class CoverageTests: XCTestCase {
    /// Name each function with no call in the wrapper files and no line in the table of reasons.
    static func missing(names: [String], sources: String, reasons: Set<String>) -> [String] {
        names.filter { !sources.contains($0 + "(") && !reasons.contains($0) }
    }

    func wrapperSources() throws -> String {
        let dir = repoRoot().appendingPathComponent("swift/Sources/RiceMathCheb")
        let files = try FileManager.default.contentsOfDirectory(atPath: dir.path).filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "no wrapper file")
        return try files.map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }.joined(separator: "\n")
    }

    func reasons() throws -> [String: String] {
        let url = repoRoot().appendingPathComponent("swift/not-in-this-package.tsv")
        let text = try String(contentsOf: url, encoding: .utf8)
        var out: [String: String] = [:]
        for line in text.split(separator: "\n") where !line.hasPrefix("#") && !line.isEmpty {
            let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(cells.count, 2, "a line of not-in-this-package.tsv needs a function, a tab and a reason: \(line)")
            if cells.count == 2 { out[cells[0]] = cells[1] }
        }
        return out
    }

    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "the header gave no function name")
        let gone = Self.missing(names: names, sources: try wrapperSources(), reasons: Set(try reasons().keys))
        XCTAssertTrue(gone.isEmpty, "no Swift call and no reason for: \(gone.joined(separator: ", "))")
        print("coverage: \(names.count) header functions read, \(try reasons().count) with a reason")
    }

    func testAMissingFunctionIsNamed() throws {
        let gone = Self.missing(names: ["rm_cheb_eval_series", "rm_cheb_no_such_function"], sources: try wrapperSources(), reasons: [])
        XCTAssertEqual(gone, ["rm_cheb_no_such_function"])
        let ok = Self.missing(names: ["rm_cheb_no_such_function"], sources: "", reasons: ["rm_cheb_no_such_function"])
        XCTAssertTrue(ok.isEmpty)
    }

    func testEveryFunctionIsOnThePage() throws {
        let page = try String(contentsOf: repoRoot().appendingPathComponent("swift/README.md"), encoding: .utf8)
        let known = try reasons().keys
        var absent: [String] = []
        for name in try headerFunctions() where !known.contains(name) {
            var stem = String(name.dropFirst("rm_cheb_".count))
            if stem.hasSuffix("_f32") { stem = String(stem.dropLast(4)) }
            if ["error_kind", "error_kind_name", "status_name", "version"].contains(stem) { continue }
            let parts = stem.split(separator: "_").map(String.init)
            let camel = parts[0] + parts.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
            if !page.contains("`\(camel)`") && !page.contains("`\(camel)F32`") { absent.append(camel) }
        }
        XCTAssertTrue(absent.isEmpty, "not in the function table of the page: \(absent.joined(separator: ", "))")
    }
}
