import Foundation
import RiceMathCheb

var coeffs = [Double](repeating: 0, count: 9)
var work = [Double](repeating: 0, count: 64)
do {
    try Cheb.fromFn({ exp($0) }, Interval.unit, &coeffs, &work)
    let value = try Cheb.evalSeries(coeffs, 0.5)
    let area = try Cheb.definiteIntegral(Interval.unit, coeffs)
    print(String(format: "exp(0.5) = %.12f", value))
    print(String(format: "area under exp from -1 to 1 = %.12f", area))
    var points = [Double]()
    try Cheb.chebyshevPointsFirst(&points)
} catch let error as ChebError {
    print("kind: \(error.kindName)")
    print("field: \(error.field)")
    print("message: \(error)")
}
