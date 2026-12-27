import CRiceMathCheb

/// The kind of an error of the C library.
public enum ChebErrorKind: Int32, Sendable, CaseIterable {
    case invalidInput = 1
    case tooLarge = 2
    case lengthMismatch = 3
    case sliceTooShort = 4
    case emptySlice = 5
    case noConvergence = 6
    case nullPointer = 7
    case panic = 8
    case unknownError = 9

    /// The name that the C library gives to the kind of a status code.
    public static func name(ofCode code: Int32) -> String {
        String(cString: rm_cheb_error_kind_name(code))
    }
}

/// The error that a function throws when the C library refuses the input.
public struct ChebError: Error, Sendable, CustomStringConvertible {
    public let kind: ChebErrorKind
    /// The name of the kind, as the C library writes it.
    public let kindName: String
    /// The zero-based position of the argument at fault, when one applies.
    public let argumentPosition: Int?
    public let field: String
    public let reason: String
    public let expected: UInt64?
    public let found: UInt64?
    public let index: UInt64?
    public let expectedValue: Double?
    public let foundValue: Double?

    public var description: String {
        var text = kindName
        if !field.isEmpty { text += " at \(field)" }
        if let position = argumentPosition { text += " (argument \(position))" }
        return text
    }
}

private func text<T>(_ field: inout T, count: Int) -> String {
    withUnsafePointer(to: &field) {
        $0.withMemoryRebound(to: CChar.self, capacity: count) { String(cString: $0) }
    }
}

/// Throw a `ChebError` for a status code that is not 0.
func chebCheck(_ code: Int32, _ detail: rm_cheb_error_detail) throws {
    if code == 0 { return }
    var d = detail
    let raw = rm_cheb_error_kind(code)
    let kind = ChebErrorKind(rawValue: raw) ?? .unknownError
    let position = Int(code >> 8) - 1
    throw ChebError(
        kind: kind,
        kindName: String(cString: rm_cheb_error_kind_name(code)),
        argumentPosition: position >= 0 ? position : nil,
        field: text(&d.field, count: 32),
        reason: text(&d.reason, count: 128),
        expected: d.set & UInt32(RM_CHEB_DETAIL_EXPECTED) != 0 ? d.expected : nil,
        found: d.set & UInt32(RM_CHEB_DETAIL_FOUND) != 0 ? d.found : nil,
        index: d.set & UInt32(RM_CHEB_DETAIL_INDEX) != 0 ? d.index : nil,
        expectedValue: d.set & UInt32(RM_CHEB_DETAIL_EXPECTED_VALUE) != 0 ? d.expected_value : nil,
        foundValue: d.set & UInt32(RM_CHEB_DETAIL_FOUND_VALUE) != 0 ? d.found_value : nil
    )
}

extension Cheb {
    /// The version of the C library.
    public static func version() -> String {
        String(cString: rm_cheb_version())
    }

    /// The name of a status number of a minimax result.
    public static func statusName(_ status: Int32) -> String {
        String(cString: rm_cheb_status_name(status))
    }
}
