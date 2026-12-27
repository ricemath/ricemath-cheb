// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_cheb.h.
// Run: python3 tools/gen_swift.py

import CRiceMathCheb

extension Cheb {
    /// Calls `rm_cheb_chebyshev_points_first` and throws `ChebError` when the library refuses the input.
    public static func chebyshevPointsFirst(_ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_chebyshev_points_first(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_chebyshev_points_second` and throws `ChebError` when the library refuses the input.
    public static func chebyshevPointsSecond(_ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_chebyshev_points_second(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_eval_series` and throws `ChebError` when the library refuses the input.
    public static func evalSeries(_ coeffs: [Double], _ x: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_eval_series(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_eval_series_on` and throws `ChebError` when the library refuses the input.
    public static func evalSeriesOn(_ interval: Interval, _ coeffs: [Double], _ t: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_eval_series_on(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), t, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_values_to_coeffs` and throws `ChebError` when the library refuses the input.
    public static func valuesToCoeffs(_ values: [Double], _ coeffs: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_values_to_coeffs(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValues(_ coeffs: [Double], _ values: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_coeffs_to_values(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_first_to_coeffs` and throws `ChebError` when the library refuses the input.
    public static func valuesFirstToCoeffs(_ values: [Double], _ coeffs: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_values_first_to_coeffs(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_first` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesFirst(_ coeffs: [Double], _ values: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_coeffs_to_values_first(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_barycentric_weights_first` and throws `ChebError` when the library refuses the input.
    public static func barycentricWeightsFirst(_ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_barycentric_weights_first(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_barycentric_weights_second` and throws `ChebError` when the library refuses the input.
    public static func barycentricWeightsSecond(_ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_barycentric_weights_second(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_barycentric_eval` and throws `ChebError` when the library refuses the input.
    public static func barycentricEval(_ values: [Double], _ x: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_eval(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_barycentric_eval_first` and throws `ChebError` when the library refuses the input.
    public static func barycentricEvalFirst(_ values: [Double], _ x: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_eval_first(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_derivative` and throws `ChebError` when the library refuses the input.
    public static func derivative(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_derivative(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_integral` and throws `ChebError` when the library refuses the input.
    public static func integral(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_integral(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_definite_integral` and throws `ChebError` when the library refuses the input.
    public static func definiteIntegral(_ interval: Interval, _ coeffs: [Double]) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_definite_integral(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_series_add` and throws `ChebError` when the library refuses the input.
    public static func seriesAdd(_ a: [Double], _ b: [Double], _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            b.withUnsafeBufferPointer { p1 in
                out.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_add(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_multiply` and throws `ChebError` when the library refuses the input.
    public static func seriesMultiply(_ a: [Double], _ b: [Double], _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            b.withUnsafeBufferPointer { p1 in
                out.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_multiply(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_hessenberg_eigenvalues` and throws `ChebError` when the library refuses the input.
    public static func hessenbergEigenvalues(_ h: inout [Double], _ n: Int, _ re: inout [Double], _ im: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = h.withUnsafeMutableBufferPointer { p0 in
            re.withUnsafeMutableBufferPointer { p1 in
                im.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_hessenberg_eigenvalues(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), n, rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_to_coeffs_fast` and throws `ChebError` when the library refuses the input.
    public static func valuesToCoeffsFast(_ values: [Double], _ coeffs: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_values_to_coeffs_fast(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_first_to_coeffs_fast` and throws `ChebError` when the library refuses the input.
    public static func valuesFirstToCoeffsFast(_ values: [Double], _ coeffs: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_values_first_to_coeffs_fast(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_fast` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesFast(_ coeffs: [Double], _ values: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_coeffs_to_values_fast(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_first_fast` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesFirstFast(_ coeffs: [Double], _ values: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_coeffs_to_values_first_fast(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_to_coeffs_u` and throws `ChebError` when the library refuses the input.
    public static func valuesToCoeffsU(_ values: [Double], _ stdDev: [Double], _ coeffs: inout [Double], _ coeffsStd: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            stdDev.withUnsafeBufferPointer { p1 in
                coeffs.withUnsafeMutableBufferPointer { p2 in
                    coeffsStd.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_values_to_coeffs_u(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_u` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesU(_ coeffs: [Double], _ stdDev: [Double], _ values: inout [Double], _ valuesStd: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            stdDev.withUnsafeBufferPointer { p1 in
                values.withUnsafeMutableBufferPointer { p2 in
                    valuesStd.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_coeffs_to_values_u(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_eval_series_u` and throws `ChebError` when the library refuses the input.
    public static func evalSeriesU(_ coeffs: [Double], _ stdDev: [Double], _ x: Double) throws -> UncertainValue {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        var o_outStd: Double = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            stdDev.withUnsafeBufferPointer { p1 in
                rm_cheb_eval_series_u(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), x, &o_out, &o_outStd, &detail)
            }
        }
        try chebCheck(code, detail)
        return UncertainValue(value: o_out, stdDev: o_outStd)
    }

    /// Calls `rm_cheb_amplitude_phase` and throws `ChebError` when the library refuses the input.
    public static func amplitudePhase(_ re: Double, _ reStd: Double, _ im: Double, _ imStd: Double, _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_amplitude_phase(re, reStd, im, imStd, rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_fast_work_len` and throws `ChebError` when the library refuses the input.
    public static func fastWorkLen(_ n: Int) throws -> Int {
        var detail = rm_cheb_error_detail()
        var o_out: Int = 0
        let code: Int32 = rm_cheb_fast_work_len(n, &o_out, &detail)
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_roots` and throws `ChebError` when the library refuses the input.
    public static func roots(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double], _ work: inout [Double]) throws -> Int {
        var detail = rm_cheb_error_detail()
        var o_count: Int = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_roots(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &o_count, &detail)
                }
            }
        }
        try chebCheck(code, detail)
        return o_count
    }

    /// Calls `rm_cheb_barycentric_derivative` and throws `ChebError` when the library refuses the input.
    public static func barycentricDerivative(_ values: [Double], _ x: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_derivative(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_barycentric_derivative_first` and throws `ChebError` when the library refuses the input.
    public static func barycentricDerivativeFirst(_ values: [Double], _ x: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_derivative_first(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_series_extrema` and throws `ChebError` when the library refuses the input.
    public static func seriesExtrema(_ interval: Interval, _ coeffs: [Double], _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_extrema(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_quotient` and throws `ChebError` when the library refuses the input.
    public static func seriesQuotient(_ a: [Double], _ b: [Double], _ coeffs: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            b.withUnsafeBufferPointer { p1 in
                coeffs.withUnsafeMutableBufferPointer { p2 in
                    work.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_series_quotient(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_compose` and throws `ChebError` when the library refuses the input.
    public static func seriesCompose(_ f: [Double], _ g: [Double], _ coeffs: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = f.withUnsafeBufferPointer { p0 in
            g.withUnsafeBufferPointer { p1 in
                coeffs.withUnsafeMutableBufferPointer { p2 in
                    work.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_series_compose(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_multiply_x` and throws `ChebError` when the library refuses the input.
    public static func seriesMultiplyX(_ coeffs: [Double], _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_series_multiply_x(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_from_monomial` and throws `ChebError` when the library refuses the input.
    public static func seriesFromMonomial(_ a: [Double], _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_series_from_monomial(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_to_monomial` and throws `ChebError` when the library refuses the input.
    public static func seriesToMonomial(_ coeffs: [Double], _ out: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_to_monomial(rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_derivative_at` and throws `ChebError` when the library refuses the input.
    public static func derivativeAt(_ interval: Interval, _ coeffs: [Double], _ t: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_derivative_at(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), t, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_derivative_n` and throws `ChebError` when the library refuses the input.
    public static func derivativeN(_ interval: Interval, _ coeffs: [Double], _ m: Int, _ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_derivative_n(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), m, rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_integral_between` and throws `ChebError` when the library refuses the input.
    public static func integralBetween(_ interval: Interval, _ coeffs: [Double], _ u: Double, _ v: Double) throws -> Double {
        var detail = rm_cheb_error_detail()
        var o_out: Double = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_integral_between(rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice(ptr: p0.baseAddress, len: p0.count), u, v, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_clenshaw_curtis_weights` and throws `ChebError` when the library refuses the input.
    public static func clenshawCurtisWeights(_ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_clenshaw_curtis_weights(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_fejer_weights` and throws `ChebError` when the library refuses the input.
    public static func fejerWeights(_ out: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_fejer_weights(rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_from_fn` and throws `ChebError` when the library refuses the input.
    public static func fromFn(_ f: @escaping (Double) -> Double, _ interval: Interval, _ coeffs: inout [Double], _ work: inout [Double]) throws {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallback(f)
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f)) { rm_cheb_from_fn(chebTrampoline, Unmanaged.passUnretained(box_f).toOpaque(), rm_cheb_interval(a: interval.a, b: interval.b), rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &detail) }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_from_fn_adaptive` and throws `ChebError` when the library refuses the input.
    public static func fromFnAdaptive(_ f: @escaping (Double) -> Double, _ interval: Interval, _ tol: Double, _ coeffs: inout [Double], _ work: inout [Double]) throws -> Int {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallback(f)
        var o_len: Int = 0
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f)) { rm_cheb_from_fn_adaptive(chebTrampoline, Unmanaged.passUnretained(box_f).toOpaque(), rm_cheb_interval(a: interval.a, b: interval.b), tol, rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &o_len, &detail) }
            }
        }
        try chebCheck(code, detail)
        return o_len
    }

    /// Calls `rm_cheb_minimax_work_len` and throws `ChebError` when the library refuses the input.
    public static func minimaxWorkLen(_ degree: Int) throws -> Int {
        var detail = rm_cheb_error_detail()
        var o_len: Int = 0
        let code: Int32 = rm_cheb_minimax_work_len(degree, &o_len, &detail)
        try chebCheck(code, detail)
        return o_len
    }

    /// Calls `rm_cheb_minimax` and throws `ChebError` when the library refuses the input.
    public static func minimax(_ f: @escaping (Double) -> Double, _ interval: Interval, _ tol: Double, _ maxIter: Int, _ coeffs: inout [Double], _ work: inout [Double]) throws -> MinimaxResult {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallback(f)
        var o_result = rm_cheb_minimax_result()
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f)) { rm_cheb_minimax(chebTrampoline, Unmanaged.passUnretained(box_f).toOpaque(), rm_cheb_interval(a: interval.a, b: interval.b), tol, maxIter, rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &o_result, &detail) }
            }
        }
        try chebCheck(code, detail)
        return MinimaxResult(levelledError: o_result.levelled_error, maxError: o_result.max_error, iterations: o_result.iterations, status: o_result.status)
    }

    /// Calls `rm_cheb_minimax_weighted` and throws `ChebError` when the library refuses the input.
    public static func minimaxWeighted(_ f: @escaping (Double) -> Double, _ w: @escaping (Double) -> Double, _ interval: Interval, _ tol: Double, _ maxIter: Int, _ coeffs: inout [Double], _ work: inout [Double]) throws -> MinimaxResult {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallback(f)
        let box_w = ChebCallback(w)
        var o_result = rm_cheb_minimax_result()
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f, box_w)) { rm_cheb_minimax_weighted(chebTrampoline, Unmanaged.passUnretained(box_f).toOpaque(), chebTrampoline, Unmanaged.passUnretained(box_w).toOpaque(), rm_cheb_interval(a: interval.a, b: interval.b), tol, maxIter, rm_cheb_slice_mut(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut(ptr: p1.baseAddress, len: p1.count), &o_result, &detail) }
            }
        }
        try chebCheck(code, detail)
        return MinimaxResult(levelledError: o_result.levelled_error, maxError: o_result.max_error, iterations: o_result.iterations, status: o_result.status)
    }
}
