import CRiceMathCheb

final class ChebCallback {
    let body: (Double) -> Double
    init(_ body: @escaping (Double) -> Double) { self.body = body }
}

final class ChebCallbackF32 {
    let body: (Float) -> Float
    init(_ body: @escaping (Float) -> Float) { self.body = body }
}

func chebTrampoline(_ t: Double, _ ctx: UnsafeMutableRawPointer?) -> Double {
    guard let ctx else { return .nan }
    return Unmanaged<ChebCallback>.fromOpaque(ctx).takeUnretainedValue().body(t)
}

func chebTrampolineF32(_ t: Float, _ ctx: UnsafeMutableRawPointer?) -> Float {
    guard let ctx else { return .nan }
    return Unmanaged<ChebCallbackF32>.fromOpaque(ctx).takeUnretainedValue().body(t)
}
