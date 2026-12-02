//go:build cgo

package chebcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cheb_capi.a -ldl -lpthread -lm
#include "ricemath_cheb.h"
extern double chebCallback(double, void *);
extern float chebCallbackF32(float, void *);
// The switch groups the C signatures. It does not compute numeric results.
static int32_t call64(int op, rm_cheb_interval iv, double x, size_t n, rm_cheb_slice a, rm_cheb_slice b, rm_cheb_slice_mut out, rm_cheb_slice_mut work, void *ctx, double *value, size_t *count, rm_cheb_error_detail *d) {
 switch(op) {
 case 0: return rm_cheb_chebyshev_points_first(out, d);
 case 1: return rm_cheb_chebyshev_points_second(out, d);
 case 2: return rm_cheb_eval_series(a, x, value, d);
 case 3: return rm_cheb_eval_series_on(iv, a, x, value, d);
 case 4: return rm_cheb_values_to_coeffs(a, out, d);
 case 5: return rm_cheb_coeffs_to_values(a, out, d);
 case 6: return rm_cheb_values_first_to_coeffs(a, out, d);
 case 7: return rm_cheb_coeffs_to_values_first(a, out, d);
 case 8: return rm_cheb_barycentric_weights_first(out, d);
 case 9: return rm_cheb_barycentric_weights_second(out, d);
 case 10: return rm_cheb_barycentric_eval(a, x, value, d);
 case 11: return rm_cheb_barycentric_eval_first(a, x, value, d);
 case 12: return rm_cheb_derivative(iv, a, out, d);
 case 13: return rm_cheb_integral(iv, a, out, d);
 case 14: return rm_cheb_definite_integral(iv, a, value, d);
 case 15: return rm_cheb_series_add(a, b, out, d);
 case 16: return rm_cheb_series_multiply(a, b, out, d);
 case 17: return rm_cheb_hessenberg_eigenvalues((rm_cheb_slice_mut){(double *)a.ptr, a.len}, n, out, work, d);
 case 18: return rm_cheb_roots(iv, a, out, work, count, d);
 case 19: return rm_cheb_from_fn(chebCallback, ctx, iv, out, work, d);
 case 20: return rm_cheb_from_fn_adaptive(chebCallback, ctx, iv, x, out, work, count, d);
 default: return RM_CHEB_UNKNOWN_ERROR;
 }
}
static int32_t call32(int op, rm_cheb_interval_f32 iv, float x, size_t n, rm_cheb_slice_f32 a, rm_cheb_slice_f32 b, rm_cheb_slice_mut_f32 out, rm_cheb_slice_mut_f32 work, void *ctx, float *value, size_t *count, rm_cheb_error_detail *d) {
 switch(op) {
 case 0: return rm_cheb_chebyshev_points_first_f32(out, d);
 case 1: return rm_cheb_chebyshev_points_second_f32(out, d);
 case 2: return rm_cheb_eval_series_f32(a, x, value, d);
 case 3: return rm_cheb_eval_series_on_f32(iv, a, x, value, d);
 case 4: return rm_cheb_values_to_coeffs_f32(a, out, d);
 case 5: return rm_cheb_coeffs_to_values_f32(a, out, d);
 case 6: return rm_cheb_values_first_to_coeffs_f32(a, out, d);
 case 7: return rm_cheb_coeffs_to_values_first_f32(a, out, d);
 case 8: return rm_cheb_barycentric_weights_first_f32(out, d);
 case 9: return rm_cheb_barycentric_weights_second_f32(out, d);
 case 10: return rm_cheb_barycentric_eval_f32(a, x, value, d);
 case 11: return rm_cheb_barycentric_eval_first_f32(a, x, value, d);
 case 12: return rm_cheb_derivative_f32(iv, a, out, d);
 case 13: return rm_cheb_integral_f32(iv, a, out, d);
 case 14: return rm_cheb_definite_integral_f32(iv, a, value, d);
 case 15: return rm_cheb_series_add_f32(a, b, out, d);
 case 16: return rm_cheb_series_multiply_f32(a, b, out, d);
 case 17: return rm_cheb_hessenberg_eigenvalues_f32((rm_cheb_slice_mut_f32){(float *)a.ptr, a.len}, n, out, work, d);
 case 18: return rm_cheb_roots_f32(iv, a, out, work, count, d);
 case 19: return rm_cheb_from_fn_f32(chebCallbackF32, ctx, iv, out, work, d);
 case 20: return rm_cheb_from_fn_adaptive_f32(chebCallbackF32, ctx, iv, x, out, work, count, d);
 default: return RM_CHEB_UNKNOWN_ERROR;
 }
}
*/
import "C"

import (
	"fmt"
	"runtime/cgo"
	"unsafe"

	cheb "github.com/ricemath/ricemath-cheb-rust/go"
)

// Each call owns its detail, scalar results, and optional callback handle.
type arguments[T cheb.Float] struct {
	iv              cheb.Interval[T]
	a, b, out, work []T
	x               T
	n               int
	f               func(T) T
}

func buffer[T cheb.Float](v []T) unsafe.Pointer { return unsafe.Pointer(unsafe.SliceData(v)) }
func run[T cheb.Float](op int, a arguments[T]) (T, int, error) {
	var d C.rm_cheb_error_detail
	var count C.size_t
	var ctx unsafe.Pointer
	state := &callbackState[T]{f: a.f}
	if op == fromFn || op == fromFnAdaptive {
		h := cgo.NewHandle(state)
		defer h.Delete()
		ctx = unsafe.Pointer(&h)
	}
	var code C.int32_t
	var value T
	if T(1)+T(0x1p-24) == T(1) {
		var v C.float
		code = C.call32(C.int(op), C.rm_cheb_interval_f32{a: C.float(a.iv.A()), b: C.float(a.iv.B())}, C.float(a.x), C.size_t(a.n), C.rm_cheb_slice_f32{ptr: (*C.float)(buffer(a.a)), len: C.size_t(len(a.a))}, C.rm_cheb_slice_f32{ptr: (*C.float)(buffer(a.b)), len: C.size_t(len(a.b))}, C.rm_cheb_slice_mut_f32{ptr: (*C.float)(buffer(a.out)), len: C.size_t(len(a.out))}, C.rm_cheb_slice_mut_f32{ptr: (*C.float)(buffer(a.work)), len: C.size_t(len(a.work))}, ctx, &v, &count, &d)
		value = T(v)
	} else {
		var v C.double
		code = C.call64(C.int(op), C.rm_cheb_interval{a: C.double(a.iv.A()), b: C.double(a.iv.B())}, C.double(a.x), C.size_t(a.n), C.rm_cheb_slice{ptr: (*C.double)(buffer(a.a)), len: C.size_t(len(a.a))}, C.rm_cheb_slice{ptr: (*C.double)(buffer(a.b)), len: C.size_t(len(a.b))}, C.rm_cheb_slice_mut{ptr: (*C.double)(buffer(a.out)), len: C.size_t(len(a.out))}, C.rm_cheb_slice_mut{ptr: (*C.double)(buffer(a.work)), len: C.size_t(len(a.work))}, ctx, &v, &count, &d)
		value = T(v)
	}
	state.repanic()
	return value, int(count), finish(code, &d)
}

func output[T cheb.Float](op int, a arguments[T]) error {
	_, _, err := run(op, a)
	return err
}

func scalar[T cheb.Float](op int, a arguments[T]) (T, error) {
	v, _, err := run(op, a)
	return v, err
}

func counted[T cheb.Float](op int, a arguments[T]) (int, error) {
	_, n, err := run(op, a)
	return n, err
}

func finish(code C.int32_t, d *C.rm_cheb_error_detail) error {
	if code == 0 {
		return nil
	}
	// field keeps the Rust input name, including a or b for an interval error.
	name, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	switch code & 255 {
	case C.RM_CHEB_INVALID_INPUT:
		return &cheb.InvalidInputError{Name: name, Reason: reason}
	case C.RM_CHEB_TOO_LARGE:
		return &cheb.TooLargeError{Name: name, Value: int(d.found), Max: int(d.expected)}
	case C.RM_CHEB_LENGTH_MISMATCH:
		return &cheb.LengthMismatchError{Name: name, Expected: int(d.expected), Found: int(d.found)}
	case C.RM_CHEB_SLICE_TOO_SHORT:
		return &cheb.SliceTooShortError{Name: name, Needed: int(d.expected), Found: int(d.found)}
	case C.RM_CHEB_EMPTY_SLICE:
		return &cheb.EmptySliceError{Name: name}
	case C.RM_CHEB_NO_CONVERGENCE:
		return &cheb.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("chebcgo: %s (code %d)", C.GoString(C.rm_cheb_error_kind_name(code)), int32(code))
	}
}

const (
	chebyshevPointsFirst = iota
	chebyshevPointsSecond
	evalSeries
	evalSeriesOn
	valuesToCoeffs
	coeffsToValues
	valuesFirstToCoeffs
	coeffsToValuesFirst
	barycentricWeightsFirst
	barycentricWeightsSecond
	barycentricEval
	barycentricEvalFirst
	derivative
	integral
	definiteIntegral
	seriesAdd
	seriesMultiply
	hessenbergEigenvalues
	roots
	fromFn
	fromFnAdaptive
)

// ChebyshevPointsFirst calls Rust chebyshev_points_first; see cheb for the input rules and errors.
func ChebyshevPointsFirst(out []float64) error {
	return output(chebyshevPointsFirst, arguments[float64]{out: out})
}

// ChebyshevPointsSecond calls Rust chebyshev_points_second; see cheb for the input rules and errors.
func ChebyshevPointsSecond(out []float64) error {
	return output(chebyshevPointsSecond, arguments[float64]{out: out})
}

// EvalSeries calls Rust eval_series; see cheb for the input rules and errors.
func EvalSeries(coeffs []float64, x float64) (float64, error) {
	return scalar(evalSeries, arguments[float64]{a: coeffs, x: x})
}

// EvalSeriesOn calls Rust eval_series_on; see cheb for the input rules and errors.
func EvalSeriesOn(interval cheb.Interval[float64], coeffs []float64, x float64) (float64, error) {
	return scalar(evalSeriesOn, arguments[float64]{iv: interval, a: coeffs, x: x})
}

// ValuesToCoeffs calls Rust values_to_coeffs; see cheb for the input rules and errors.
func ValuesToCoeffs(input, out []float64) error {
	return output(valuesToCoeffs, arguments[float64]{a: input, out: out})
}

// CoeffsToValues calls Rust coeffs_to_values; see cheb for the input rules and errors.
func CoeffsToValues(input, out []float64) error {
	return output(coeffsToValues, arguments[float64]{a: input, out: out})
}

// ValuesFirstToCoeffs calls Rust values_first_to_coeffs; see cheb for the input rules and errors.
func ValuesFirstToCoeffs(input, out []float64) error {
	return output(valuesFirstToCoeffs, arguments[float64]{a: input, out: out})
}

// CoeffsToValuesFirst calls Rust coeffs_to_values_first; see cheb for the input rules and errors.
func CoeffsToValuesFirst(input, out []float64) error {
	return output(coeffsToValuesFirst, arguments[float64]{a: input, out: out})
}

// BarycentricWeightsFirst calls Rust barycentric_weights_first; see cheb for the input rules and errors.
func BarycentricWeightsFirst(out []float64) error {
	return output(barycentricWeightsFirst, arguments[float64]{out: out})
}

// BarycentricWeightsSecond calls Rust barycentric_weights_second; see cheb for the input rules and errors.
func BarycentricWeightsSecond(out []float64) error {
	return output(barycentricWeightsSecond, arguments[float64]{out: out})
}

// BarycentricEval calls Rust barycentric_eval; see cheb for the input rules and errors.
func BarycentricEval(values []float64, x float64) (float64, error) {
	return scalar(barycentricEval, arguments[float64]{a: values, x: x})
}

// BarycentricEvalFirst calls Rust barycentric_eval_first; see cheb for the input rules and errors.
func BarycentricEvalFirst(values []float64, x float64) (float64, error) {
	return scalar(barycentricEvalFirst, arguments[float64]{a: values, x: x})
}

// Derivative calls Rust derivative; see cheb for the input rules and errors.
func Derivative(interval cheb.Interval[float64], coeffs, out []float64) error {
	return output(derivative, arguments[float64]{iv: interval, a: coeffs, out: out})
}

// Integral calls Rust integral; see cheb for the input rules and errors.
func Integral(interval cheb.Interval[float64], coeffs, out []float64) error {
	return output(integral, arguments[float64]{iv: interval, a: coeffs, out: out})
}

// DefiniteIntegral calls Rust definite_integral; see cheb for the input rules and errors.
func DefiniteIntegral(interval cheb.Interval[float64], coeffs []float64) (float64, error) {
	return scalar(definiteIntegral, arguments[float64]{iv: interval, a: coeffs})
}

// SeriesAdd calls Rust series_add; see cheb for the input rules and errors.
func SeriesAdd(a, b, out []float64) error {
	return output(seriesAdd, arguments[float64]{a: a, b: b, out: out})
}

// SeriesMultiply calls Rust series_multiply; see cheb for the input rules and errors.
func SeriesMultiply(a, b, out []float64) error {
	return output(seriesMultiply, arguments[float64]{a: a, b: b, out: out})
}

// HessenbergEigenvalues calls Rust hessenberg_eigenvalues; see cheb for the input rules and errors.
func HessenbergEigenvalues(h []float64, n int, re, im []float64) error {
	if n < 0 {
		return &cheb.InvalidInputError{Name: "n", Reason: "must be nonnegative"}
	}
	return output(hessenbergEigenvalues, arguments[float64]{a: h, n: n, out: re, work: im})
}

// Roots calls Rust roots; see cheb for the input rules and errors.
func Roots(interval cheb.Interval[float64], coeffs, out, work []float64) (int, error) {
	return counted(roots, arguments[float64]{iv: interval, a: coeffs, out: out, work: work})
}

// FromFn calls Rust from_fn; see cheb for the input rules and errors.
func FromFn(f func(float64) float64, interval cheb.Interval[float64], coeffs, work []float64) error {
	return output(fromFn, arguments[float64]{f: f, iv: interval, out: coeffs, work: work})
}

// FromFnAdaptive calls Rust from_fn_adaptive; see cheb for the input rules and errors.
func FromFnAdaptive(f func(float64) float64, interval cheb.Interval[float64], tol float64, coeffs, work []float64) (int, error) {
	return counted(fromFnAdaptive, arguments[float64]{f: f, iv: interval, out: coeffs, work: work, x: tol})
}

// ChebyshevPointsFirstF32 calls Rust chebyshev_points_first; see cheb for the input rules and errors.
func ChebyshevPointsFirstF32(out []float32) error {
	return output(chebyshevPointsFirst, arguments[float32]{out: out})
}

// ChebyshevPointsSecondF32 calls Rust chebyshev_points_second; see cheb for the input rules and errors.
func ChebyshevPointsSecondF32(out []float32) error {
	return output(chebyshevPointsSecond, arguments[float32]{out: out})
}

// EvalSeriesF32 calls Rust eval_series; see cheb for the input rules and errors.
func EvalSeriesF32(coeffs []float32, x float32) (float32, error) {
	return scalar(evalSeries, arguments[float32]{a: coeffs, x: x})
}

// EvalSeriesOnF32 calls Rust eval_series_on; see cheb for the input rules and errors.
func EvalSeriesOnF32(interval cheb.Interval[float32], coeffs []float32, x float32) (float32, error) {
	return scalar(evalSeriesOn, arguments[float32]{iv: interval, a: coeffs, x: x})
}

// ValuesToCoeffsF32 calls Rust values_to_coeffs; see cheb for the input rules and errors.
func ValuesToCoeffsF32(input, out []float32) error {
	return output(valuesToCoeffs, arguments[float32]{a: input, out: out})
}

// CoeffsToValuesF32 calls Rust coeffs_to_values; see cheb for the input rules and errors.
func CoeffsToValuesF32(input, out []float32) error {
	return output(coeffsToValues, arguments[float32]{a: input, out: out})
}

// ValuesFirstToCoeffsF32 calls Rust values_first_to_coeffs; see cheb for the input rules and errors.
func ValuesFirstToCoeffsF32(input, out []float32) error {
	return output(valuesFirstToCoeffs, arguments[float32]{a: input, out: out})
}

// CoeffsToValuesFirstF32 calls Rust coeffs_to_values_first; see cheb for the input rules and errors.
func CoeffsToValuesFirstF32(input, out []float32) error {
	return output(coeffsToValuesFirst, arguments[float32]{a: input, out: out})
}

// BarycentricWeightsFirstF32 calls Rust barycentric_weights_first; see cheb for the input rules and errors.
func BarycentricWeightsFirstF32(out []float32) error {
	return output(barycentricWeightsFirst, arguments[float32]{out: out})
}

// BarycentricWeightsSecondF32 calls Rust barycentric_weights_second; see cheb for the input rules and errors.
func BarycentricWeightsSecondF32(out []float32) error {
	return output(barycentricWeightsSecond, arguments[float32]{out: out})
}

// BarycentricEvalF32 calls Rust barycentric_eval; see cheb for the input rules and errors.
func BarycentricEvalF32(values []float32, x float32) (float32, error) {
	return scalar(barycentricEval, arguments[float32]{a: values, x: x})
}

// BarycentricEvalFirstF32 calls Rust barycentric_eval_first; see cheb for the input rules and errors.
func BarycentricEvalFirstF32(values []float32, x float32) (float32, error) {
	return scalar(barycentricEvalFirst, arguments[float32]{a: values, x: x})
}

// DerivativeF32 calls Rust derivative; see cheb for the input rules and errors.
func DerivativeF32(interval cheb.Interval[float32], coeffs, out []float32) error {
	return output(derivative, arguments[float32]{iv: interval, a: coeffs, out: out})
}

// IntegralF32 calls Rust integral; see cheb for the input rules and errors.
func IntegralF32(interval cheb.Interval[float32], coeffs, out []float32) error {
	return output(integral, arguments[float32]{iv: interval, a: coeffs, out: out})
}

// DefiniteIntegralF32 calls Rust definite_integral; see cheb for the input rules and errors.
func DefiniteIntegralF32(interval cheb.Interval[float32], coeffs []float32) (float32, error) {
	return scalar(definiteIntegral, arguments[float32]{iv: interval, a: coeffs})
}

// SeriesAddF32 calls Rust series_add; see cheb for the input rules and errors.
func SeriesAddF32(a, b, out []float32) error {
	return output(seriesAdd, arguments[float32]{a: a, b: b, out: out})
}

// SeriesMultiplyF32 calls Rust series_multiply; see cheb for the input rules and errors.
func SeriesMultiplyF32(a, b, out []float32) error {
	return output(seriesMultiply, arguments[float32]{a: a, b: b, out: out})
}

// HessenbergEigenvaluesF32 calls Rust hessenberg_eigenvalues; see cheb for the input rules and errors.
func HessenbergEigenvaluesF32(h []float32, n int, re, im []float32) error {
	if n < 0 {
		return &cheb.InvalidInputError{Name: "n", Reason: "must be nonnegative"}
	}
	return output(hessenbergEigenvalues, arguments[float32]{a: h, n: n, out: re, work: im})
}

// RootsF32 calls Rust roots; see cheb for the input rules and errors.
func RootsF32(interval cheb.Interval[float32], coeffs, out, work []float32) (int, error) {
	return counted(roots, arguments[float32]{iv: interval, a: coeffs, out: out, work: work})
}

// FromFnF32 calls Rust from_fn; see cheb for the input rules and errors.
func FromFnF32(f func(float32) float32, interval cheb.Interval[float32], coeffs, work []float32) error {
	return output(fromFn, arguments[float32]{f: f, iv: interval, out: coeffs, work: work})
}

// FromFnAdaptiveF32 calls Rust from_fn_adaptive; see cheb for the input rules and errors.
func FromFnAdaptiveF32(f func(float32) float32, interval cheb.Interval[float32], tol float32, coeffs, work []float32) (int, error) {
	return counted(fromFnAdaptive, arguments[float32]{f: f, iv: interval, out: coeffs, work: work, x: tol})
}
