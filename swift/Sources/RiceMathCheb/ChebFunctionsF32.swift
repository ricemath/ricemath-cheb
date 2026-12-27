// DO NOT EDIT. Written by tools/gen_swift.py from capi/include/ricemath_cheb.h.
// Run: python3 tools/gen_swift.py

import CRiceMathCheb

extension Cheb {
    /// Calls `rm_cheb_chebyshev_points_first_f32` and throws `ChebError` when the library refuses the input.
    public static func chebyshevPointsFirst(_ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_chebyshev_points_first_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_chebyshev_points_second_f32` and throws `ChebError` when the library refuses the input.
    public static func chebyshevPointsSecond(_ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_chebyshev_points_second_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_eval_series_f32` and throws `ChebError` when the library refuses the input.
    public static func evalSeries(_ coeffs: [Float], _ x: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_eval_series_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_eval_series_on_f32` and throws `ChebError` when the library refuses the input.
    public static func evalSeriesOn(_ interval: IntervalF32, _ coeffs: [Float], _ t: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_eval_series_on_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), t, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_values_to_coeffs_f32` and throws `ChebError` when the library refuses the input.
    public static func valuesToCoeffs(_ values: [Float], _ coeffs: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_values_to_coeffs_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_f32` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValues(_ coeffs: [Float], _ values: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_coeffs_to_values_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_first_to_coeffs_f32` and throws `ChebError` when the library refuses the input.
    public static func valuesFirstToCoeffs(_ values: [Float], _ coeffs: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_values_first_to_coeffs_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_first_f32` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesFirst(_ coeffs: [Float], _ values: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_coeffs_to_values_first_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_barycentric_weights_first_f32` and throws `ChebError` when the library refuses the input.
    public static func barycentricWeightsFirst(_ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_barycentric_weights_first_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_barycentric_weights_second_f32` and throws `ChebError` when the library refuses the input.
    public static func barycentricWeightsSecond(_ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_barycentric_weights_second_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_barycentric_eval_f32` and throws `ChebError` when the library refuses the input.
    public static func barycentricEval(_ values: [Float], _ x: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_eval_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_barycentric_eval_first_f32` and throws `ChebError` when the library refuses the input.
    public static func barycentricEvalFirst(_ values: [Float], _ x: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_eval_first_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_derivative_f32` and throws `ChebError` when the library refuses the input.
    public static func derivative(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_derivative_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_integral_f32` and throws `ChebError` when the library refuses the input.
    public static func integral(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_integral_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_definite_integral_f32` and throws `ChebError` when the library refuses the input.
    public static func definiteIntegral(_ interval: IntervalF32, _ coeffs: [Float]) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_definite_integral_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_series_add_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesAdd(_ a: [Float], _ b: [Float], _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            b.withUnsafeBufferPointer { p1 in
                out.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_add_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_multiply_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesMultiply(_ a: [Float], _ b: [Float], _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            b.withUnsafeBufferPointer { p1 in
                out.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_multiply_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_hessenberg_eigenvalues_f32` and throws `ChebError` when the library refuses the input.
    public static func hessenbergEigenvalues(_ h: inout [Float], _ n: Int, _ re: inout [Float], _ im: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = h.withUnsafeMutableBufferPointer { p0 in
            re.withUnsafeMutableBufferPointer { p1 in
                im.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_hessenberg_eigenvalues_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), n, rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_to_coeffs_fast_f32` and throws `ChebError` when the library refuses the input.
    public static func valuesToCoeffsFast(_ values: [Float], _ coeffs: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_values_to_coeffs_fast_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_first_to_coeffs_fast_f32` and throws `ChebError` when the library refuses the input.
    public static func valuesFirstToCoeffsFast(_ values: [Float], _ coeffs: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            coeffs.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_values_first_to_coeffs_fast_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_fast_f32` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesFast(_ coeffs: [Float], _ values: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_coeffs_to_values_fast_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_first_fast_f32` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesFirstFast(_ coeffs: [Float], _ values: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            values.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_coeffs_to_values_first_fast_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_values_to_coeffs_u_f32` and throws `ChebError` when the library refuses the input.
    public static func valuesToCoeffsU(_ values: [Float], _ stdDev: [Float], _ coeffs: inout [Float], _ coeffsStd: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            stdDev.withUnsafeBufferPointer { p1 in
                coeffs.withUnsafeMutableBufferPointer { p2 in
                    coeffsStd.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_values_to_coeffs_u_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut_f32(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_coeffs_to_values_u_f32` and throws `ChebError` when the library refuses the input.
    public static func coeffsToValuesU(_ coeffs: [Float], _ stdDev: [Float], _ values: inout [Float], _ valuesStd: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            stdDev.withUnsafeBufferPointer { p1 in
                values.withUnsafeMutableBufferPointer { p2 in
                    valuesStd.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_coeffs_to_values_u_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut_f32(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_eval_series_u_f32` and throws `ChebError` when the library refuses the input.
    public static func evalSeriesU(_ coeffs: [Float], _ stdDev: [Float], _ x: Float) throws -> UncertainValueF32 {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        var o_outStd: Float = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            stdDev.withUnsafeBufferPointer { p1 in
                rm_cheb_eval_series_u_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), x, &o_out, &o_outStd, &detail)
            }
        }
        try chebCheck(code, detail)
        return UncertainValueF32(value: o_out, stdDev: o_outStd)
    }

    /// Calls `rm_cheb_amplitude_phase_f32` and throws `ChebError` when the library refuses the input.
    public static func amplitudePhase(_ re: Float, _ reStd: Float, _ im: Float, _ imStd: Float, _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_amplitude_phase_f32(re, reStd, im, imStd, rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_fast_work_len_f32` and throws `ChebError` when the library refuses the input.
    public static func fastWorkLenF32(_ n: Int) throws -> Int {
        var detail = rm_cheb_error_detail()
        var o_out: Int = 0
        let code: Int32 = rm_cheb_fast_work_len_f32(n, &o_out, &detail)
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_roots_f32` and throws `ChebError` when the library refuses the input.
    public static func roots(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float], _ work: inout [Float]) throws -> Int {
        var detail = rm_cheb_error_detail()
        var o_count: Int = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_roots_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &o_count, &detail)
                }
            }
        }
        try chebCheck(code, detail)
        return o_count
    }

    /// Calls `rm_cheb_barycentric_derivative_f32` and throws `ChebError` when the library refuses the input.
    public static func barycentricDerivative(_ values: [Float], _ x: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_derivative_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_barycentric_derivative_first_f32` and throws `ChebError` when the library refuses the input.
    public static func barycentricDerivativeFirst(_ values: [Float], _ x: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = values.withUnsafeBufferPointer { p0 in
            rm_cheb_barycentric_derivative_first_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), x, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_series_extrema_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesExtrema(_ interval: IntervalF32, _ coeffs: [Float], _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_extrema_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_quotient_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesQuotient(_ a: [Float], _ b: [Float], _ coeffs: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            b.withUnsafeBufferPointer { p1 in
                coeffs.withUnsafeMutableBufferPointer { p2 in
                    work.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_series_quotient_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut_f32(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_compose_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesCompose(_ f: [Float], _ g: [Float], _ coeffs: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = f.withUnsafeBufferPointer { p0 in
            g.withUnsafeBufferPointer { p1 in
                coeffs.withUnsafeMutableBufferPointer { p2 in
                    work.withUnsafeMutableBufferPointer { p3 in
                        rm_cheb_series_compose_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), rm_cheb_slice_mut_f32(ptr: p3.baseAddress, len: p3.count), &detail)
                    }
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_multiply_x_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesMultiplyX(_ coeffs: [Float], _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_series_multiply_x_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_from_monomial_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesFromMonomial(_ a: [Float], _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = a.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_series_from_monomial_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_series_to_monomial_f32` and throws `ChebError` when the library refuses the input.
    public static func seriesToMonomial(_ coeffs: [Float], _ out: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                work.withUnsafeMutableBufferPointer { p2 in
                    rm_cheb_series_to_monomial_f32(rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), rm_cheb_slice_mut_f32(ptr: p2.baseAddress, len: p2.count), &detail)
                }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_derivative_at_f32` and throws `ChebError` when the library refuses the input.
    public static func derivativeAt(_ interval: IntervalF32, _ coeffs: [Float], _ t: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_derivative_at_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), t, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_derivative_n_f32` and throws `ChebError` when the library refuses the input.
    public static func derivativeN(_ interval: IntervalF32, _ coeffs: [Float], _ m: Int, _ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            out.withUnsafeMutableBufferPointer { p1 in
                rm_cheb_derivative_n_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), m, rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail)
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_integral_between_f32` and throws `ChebError` when the library refuses the input.
    public static func integralBetween(_ interval: IntervalF32, _ coeffs: [Float], _ u: Float, _ v: Float) throws -> Float {
        var detail = rm_cheb_error_detail()
        var o_out: Float = 0
        let code: Int32 = coeffs.withUnsafeBufferPointer { p0 in
            rm_cheb_integral_between_f32(rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_f32(ptr: p0.baseAddress, len: p0.count), u, v, &o_out, &detail)
        }
        try chebCheck(code, detail)
        return o_out
    }

    /// Calls `rm_cheb_clenshaw_curtis_weights_f32` and throws `ChebError` when the library refuses the input.
    public static func clenshawCurtisWeights(_ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_clenshaw_curtis_weights_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_fejer_weights_f32` and throws `ChebError` when the library refuses the input.
    public static func fejerWeights(_ out: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let code: Int32 = out.withUnsafeMutableBufferPointer { p0 in
            rm_cheb_fejer_weights_f32(rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), &detail)
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_from_fn_f32` and throws `ChebError` when the library refuses the input.
    public static func fromFn(_ f: @escaping (Float) -> Float, _ interval: IntervalF32, _ coeffs: inout [Float], _ work: inout [Float]) throws {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallbackF32(f)
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f)) { rm_cheb_from_fn_f32(chebTrampolineF32, Unmanaged.passUnretained(box_f).toOpaque(), rm_cheb_interval_f32(a: interval.a, b: interval.b), rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &detail) }
            }
        }
        try chebCheck(code, detail)
    }

    /// Calls `rm_cheb_from_fn_adaptive_f32` and throws `ChebError` when the library refuses the input.
    public static func fromFnAdaptive(_ f: @escaping (Float) -> Float, _ interval: IntervalF32, _ tol: Float, _ coeffs: inout [Float], _ work: inout [Float]) throws -> Int {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallbackF32(f)
        var o_len: Int = 0
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f)) { rm_cheb_from_fn_adaptive_f32(chebTrampolineF32, Unmanaged.passUnretained(box_f).toOpaque(), rm_cheb_interval_f32(a: interval.a, b: interval.b), tol, rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &o_len, &detail) }
            }
        }
        try chebCheck(code, detail)
        return o_len
    }

    /// Calls `rm_cheb_minimax_f32` and throws `ChebError` when the library refuses the input.
    public static func minimax(_ f: @escaping (Float) -> Float, _ interval: IntervalF32, _ tol: Float, _ maxIter: Int, _ coeffs: inout [Float], _ work: inout [Float]) throws -> MinimaxResultF32 {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallbackF32(f)
        var o_result = rm_cheb_minimax_result_f32()
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f)) { rm_cheb_minimax_f32(chebTrampolineF32, Unmanaged.passUnretained(box_f).toOpaque(), rm_cheb_interval_f32(a: interval.a, b: interval.b), tol, maxIter, rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &o_result, &detail) }
            }
        }
        try chebCheck(code, detail)
        return MinimaxResultF32(levelledError: o_result.levelled_error, maxError: o_result.max_error, iterations: o_result.iterations, status: o_result.status)
    }

    /// Calls `rm_cheb_minimax_weighted_f32` and throws `ChebError` when the library refuses the input.
    public static func minimaxWeighted(_ f: @escaping (Float) -> Float, _ w: @escaping (Float) -> Float, _ interval: IntervalF32, _ tol: Float, _ maxIter: Int, _ coeffs: inout [Float], _ work: inout [Float]) throws -> MinimaxResultF32 {
        var detail = rm_cheb_error_detail()
        let box_f = ChebCallbackF32(f)
        let box_w = ChebCallbackF32(w)
        var o_result = rm_cheb_minimax_result_f32()
        let code: Int32 = coeffs.withUnsafeMutableBufferPointer { p0 in
            work.withUnsafeMutableBufferPointer { p1 in
                withExtendedLifetime((box_f, box_w)) { rm_cheb_minimax_weighted_f32(chebTrampolineF32, Unmanaged.passUnretained(box_f).toOpaque(), chebTrampolineF32, Unmanaged.passUnretained(box_w).toOpaque(), rm_cheb_interval_f32(a: interval.a, b: interval.b), tol, maxIter, rm_cheb_slice_mut_f32(ptr: p0.baseAddress, len: p0.count), rm_cheb_slice_mut_f32(ptr: p1.baseAddress, len: p1.count), &o_result, &detail) }
            }
        }
        try chebCheck(code, detail)
        return MinimaxResultF32(levelledError: o_result.levelled_error, maxError: o_result.max_error, iterations: o_result.iterations, status: o_result.status)
    }
}
