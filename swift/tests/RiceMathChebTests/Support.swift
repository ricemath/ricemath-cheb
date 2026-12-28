import Foundation
import XCTest

@testable import RiceMathCheb

let eps64 = Double.ulpOfOne
let eps32 = Double(Float.ulpOfOne)

/// The root of the repository: the variable CHEB_REPO, or four folders above this file.
func repoRoot() -> URL {
    if let env = ProcessInfo.processInfo.environment["CHEB_REPO"], !env.isEmpty {
        return URL(fileURLWithPath: env)
    }
    return URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent()
}

/// Read a tab separated file of tests/fixtures. A missing file is a failure.
func readTable(_ name: String) throws -> [[String: String]] {
    let url = repoRoot().appendingPathComponent("tests/fixtures/\(name).tsv")
    let text = try String(contentsOf: url, encoding: .utf8)
    var head: [String]?
    var rows: [[String: String]] = []
    for line in text.split(separator: "\n", omittingEmptySubsequences: false) {
        if line.hasPrefix("#") || line.allSatisfy({ $0 == " " || $0 == "\t" }) { continue }
        let cells = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
        guard let h = head else {
            head = cells
            continue
        }
        var row: [String: String] = [:]
        for (i, key) in h.enumerated() where i < cells.count { row[key] = cells[i] }
        rows.append(row)
    }
    return rows
}

func list64(_ s: String) -> [Double] {
    s.split(separator: ",").map { Double($0)! }
}

func list32(_ s: String) -> [Float] {
    list64(s).map { Float($0) }
}

func num(_ r: [String: String], _ k: String) -> Double {
    Double(r[k]!)!
}

func near(_ got: Double, _ want: Double, _ tol: Double, _ what: String) {
    XCTAssertLessThanOrEqual(abs(got - want), tol, "\(what): got \(got), want \(want), tolerance \(tol)")
}

/// The names of the functions in the C header, without the prefix.
func headerFunctions() throws -> [String] {
    let url = repoRoot().appendingPathComponent("capi/include/ricemath_cheb.h")
    let text = try String(contentsOf: url, encoding: .utf8)
    var names: [String] = []
    for line in text.split(separator: "\n") {
        guard let r = line.range(of: "rm_cheb_") else { continue }
        let isDecl = line.hasPrefix("int32_t ") || line.hasPrefix("const char *")
        guard isDecl, let paren = line.range(of: "(", range: r.lowerBound..<line.endIndex) else { continue }
        names.append(String(line[r.lowerBound..<paren.lowerBound]))
    }
    return names
}
