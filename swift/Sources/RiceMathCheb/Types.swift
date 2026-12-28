/// The namespace of all functions of the package.
public enum Cheb {}

/// A closed interval `[a, b]` of `Double` numbers. It needs `a < b`.
public struct Interval: Sendable, Equatable {
    public var a: Double
    public var b: Double

    public init(_ a: Double, _ b: Double) {
        self.a = a
        self.b = b
    }

    /// The interval from -1 to 1.
    public static let unit = Interval(-1, 1)
}

/// A closed interval `[a, b]` of `Float` numbers. It needs `a < b`.
public struct IntervalF32: Sendable, Equatable {
    public var a: Float
    public var b: Float

    public init(_ a: Float, _ b: Float) {
        self.a = a
        self.b = b
    }

    /// The interval from -1 to 1.
    public static let unit = IntervalF32(-1, 1)
}

/// A value and its standard deviation.
public struct UncertainValue: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
}

/// A value and its standard deviation, in `Float`.
public struct UncertainValueF32: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
}

/// The result of a minimax fit. `status` 0 means converged, 1 means the rounding limit.
public struct MinimaxResult: Sendable, Equatable {
    public let levelledError: Double
    public let maxError: Double
    public let iterations: Int
    public let status: Int32
}

/// The result of a minimax fit, in `Float`.
public struct MinimaxResultF32: Sendable, Equatable {
    public let levelledError: Float
    public let maxError: Float
    public let iterations: Int
    public let status: Int32
}
