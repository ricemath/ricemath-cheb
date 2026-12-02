//go:build cgo

package chebcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_cheb_capi.a -ldl -lpthread -lm
#include "ricemath_cheb.h"
extern double chebCallback(double, void *);
extern float chebCallbackF32(float, void *);
*/
import "C"

import (
	"fmt"
	"runtime/cgo"
	"unsafe"

	cheb "github.com/ricemath/ricemath-cheb-rust/go"
)

// C owns no Go storage; all pointers are used only until the C call returns.
func read64(v []float64) C.rm_cheb_slice {
	return C.rm_cheb_slice{ptr: (*C.double)(unsafe.Pointer(unsafe.SliceData(v))), len: C.size_t(len(v))}
}

func write64(v []float64) C.rm_cheb_slice_mut {
	return C.rm_cheb_slice_mut{ptr: (*C.double)(unsafe.Pointer(unsafe.SliceData(v))), len: C.size_t(len(v))}
}

func read32(v []float32) C.rm_cheb_slice_f32 {
	return C.rm_cheb_slice_f32{ptr: (*C.float)(unsafe.Pointer(unsafe.SliceData(v))), len: C.size_t(len(v))}
}

func write32(v []float32) C.rm_cheb_slice_mut_f32 {
	return C.rm_cheb_slice_mut_f32{ptr: (*C.float)(unsafe.Pointer(unsafe.SliceData(v))), len: C.size_t(len(v))}
}

func interval64(v cheb.Interval[float64]) C.rm_cheb_interval {
	return C.rm_cheb_interval{a: C.double(v.A()), b: C.double(v.B())}
}

func interval32(v cheb.Interval[float32]) C.rm_cheb_interval_f32 {
	return C.rm_cheb_interval_f32{a: C.float(v.A()), b: C.float(v.B())}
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

func status(f func(*C.rm_cheb_error_detail) C.int32_t) error {
	var d C.rm_cheb_error_detail
	return finish(f(&d), &d)
}

func result[T cheb.Float | ~int, U cheb.Float | ~uint32 | ~uint64](f func(*U, *C.rm_cheb_error_detail) C.int32_t) (T, error) {
	var out U
	var d C.rm_cheb_error_detail
	code := f(&out, &d)
	return T(out), finish(code, &d)
}

// ChebyshevPointsFirst calls the Rust chebyshev_points_first routine; see cheb for its inputs and errors.
func ChebyshevPointsFirst(out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t { return C.rm_cheb_chebyshev_points_first(write64(out), d) })
}

// ChebyshevPointsSecond calls the Rust chebyshev_points_second routine; see cheb for its inputs and errors.
func ChebyshevPointsSecond(out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t { return C.rm_cheb_chebyshev_points_second(write64(out), d) })
}

// EvalSeries calls the Rust eval_series routine; see cheb for its inputs and errors.
func EvalSeries(coeffs []float64, x float64) (float64, error) {
	return result[float64](func(out *C.double, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_eval_series(read64(coeffs), C.double(x), out, d)
	})
}

// EvalSeriesOn calls the Rust eval_series_on routine; see cheb for its inputs and errors.
func EvalSeriesOn(interval cheb.Interval[float64], coeffs []float64, x float64) (float64, error) {
	return result[float64](func(out *C.double, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_eval_series_on(interval64(interval), read64(coeffs), C.double(x), out, d)
	})
}

// ValuesToCoeffs calls the Rust values_to_coeffs routine; see cheb for its inputs and errors.
func ValuesToCoeffs(input, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_values_to_coeffs(read64(input), write64(out), d)
	})
}

// CoeffsToValues calls the Rust coeffs_to_values routine; see cheb for its inputs and errors.
func CoeffsToValues(input, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_coeffs_to_values(read64(input), write64(out), d)
	})
}

// ValuesFirstToCoeffs calls the Rust values_first_to_coeffs routine; see cheb for its inputs and errors.
func ValuesFirstToCoeffs(input, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_values_first_to_coeffs(read64(input), write64(out), d)
	})
}

// CoeffsToValuesFirst calls the Rust coeffs_to_values_first routine; see cheb for its inputs and errors.
func CoeffsToValuesFirst(input, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_coeffs_to_values_first(read64(input), write64(out), d)
	})
}

// BarycentricWeightsFirst calls the Rust barycentric_weights_first routine; see cheb for its inputs and errors.
func BarycentricWeightsFirst(out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t { return C.rm_cheb_barycentric_weights_first(write64(out), d) })
}

// BarycentricWeightsSecond calls the Rust barycentric_weights_second routine; see cheb for its inputs and errors.
func BarycentricWeightsSecond(out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_weights_second(write64(out), d)
	})
}

// BarycentricEval calls the Rust barycentric_eval routine; see cheb for its inputs and errors.
func BarycentricEval(values []float64, x float64) (float64, error) {
	return result[float64](func(out *C.double, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_eval(read64(values), C.double(x), out, d)
	})
}

// BarycentricEvalFirst calls the Rust barycentric_eval_first routine; see cheb for its inputs and errors.
func BarycentricEvalFirst(values []float64, x float64) (float64, error) {
	return result[float64](func(out *C.double, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_eval_first(read64(values), C.double(x), out, d)
	})
}

// Derivative calls the Rust derivative routine; see cheb for its inputs and errors.
func Derivative(interval cheb.Interval[float64], coeffs, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_derivative(interval64(interval), read64(coeffs), write64(out), d)
	})
}

// Integral calls the Rust integral routine; see cheb for its inputs and errors.
func Integral(interval cheb.Interval[float64], coeffs, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_integral(interval64(interval), read64(coeffs), write64(out), d)
	})
}

// DefiniteIntegral calls the Rust definite_integral routine; see cheb for its inputs and errors.
func DefiniteIntegral(interval cheb.Interval[float64], coeffs []float64) (float64, error) {
	return result[float64](func(out *C.double, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_definite_integral(interval64(interval), read64(coeffs), out, d)
	})
}

// SeriesAdd calls the Rust series_add routine; see cheb for its inputs and errors.
func SeriesAdd(a, b, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_series_add(read64(a), read64(b), write64(out), d)
	})
}

// SeriesMultiply calls the Rust series_multiply routine; see cheb for its inputs and errors.
func SeriesMultiply(a, b, out []float64) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_series_multiply(read64(a), read64(b), write64(out), d)
	})
}

// HessenbergEigenvalues calls the Rust hessenberg_eigenvalues routine; see cheb for its inputs and errors.
func HessenbergEigenvalues(h []float64, n int, re, im []float64) error {
	if n < 0 {
		return &cheb.InvalidInputError{Name: "n", Reason: "must be nonnegative"}
	}
	var d C.rm_cheb_error_detail
	code := C.rm_cheb_hessenberg_eigenvalues(write64(h), C.size_t(n), write64(re), write64(im), &d)
	return finish(code, &d)
}

// Roots calls the Rust roots routine; see cheb for its inputs and errors.
func Roots(interval cheb.Interval[float64], coeffs, out, work []float64) (int, error) {
	return result[int](func(out *C.size_t, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_roots(interval64(interval), read64(coeffs), write64(out), write64(work), out, d)
	})
}

// FromFn calls the Rust from_fn routine; see cheb for its inputs and errors.
func FromFn(f func(float64) float64, interval cheb.Interval[float64], coeffs, work []float64) error {
	state := &callbackState[float64]{f: f}
	h := cgo.NewHandle(state)
	defer h.Delete()
	var d C.rm_cheb_error_detail
	ctx := unsafe.Pointer(&h)
	callback := C.rm_cheb_fn(C.chebCallback)
	code := C.rm_cheb_from_fn(callback, ctx, interval64(interval), write64(coeffs), write64(work), &d)
	state.repanic()
	return finish(code, &d)
}

// FromFnAdaptive calls the Rust from_fn_adaptive routine; see cheb for its inputs and errors.
func FromFnAdaptive(f func(float64) float64, interval cheb.Interval[float64], tol float64, coeffs, work []float64) (int, error) {
	state := &callbackState[float64]{f: f}
	h := cgo.NewHandle(state)
	defer h.Delete()
	var count C.size_t
	var d C.rm_cheb_error_detail
	ctx := unsafe.Pointer(&h)
	callback := C.rm_cheb_fn(C.chebCallback)
	code := C.rm_cheb_from_fn_adaptive(callback, ctx, interval64(interval), C.double(tol), write64(coeffs), write64(work), &count, &d)
	state.repanic()
	return int(count), finish(code, &d)
}

// ChebyshevPointsFirstF32 calls the Rust chebyshev_points_first routine; see cheb for its inputs and errors.
func ChebyshevPointsFirstF32(out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_chebyshev_points_first_f32(write32(out), d)
	})
}

// ChebyshevPointsSecondF32 calls the Rust chebyshev_points_second routine; see cheb for its inputs and errors.
func ChebyshevPointsSecondF32(out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_chebyshev_points_second_f32(write32(out), d)
	})
}

// EvalSeriesF32 calls the Rust eval_series routine; see cheb for its inputs and errors.
func EvalSeriesF32(coeffs []float32, x float32) (float32, error) {
	return result[float32](func(out *C.float, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_eval_series_f32(read32(coeffs), C.float(x), out, d)
	})
}

// EvalSeriesOnF32 calls the Rust eval_series_on routine; see cheb for its inputs and errors.
func EvalSeriesOnF32(interval cheb.Interval[float32], coeffs []float32, x float32) (float32, error) {
	return result[float32](func(out *C.float, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_eval_series_on_f32(interval32(interval), read32(coeffs), C.float(x), out, d)
	})
}

// ValuesToCoeffsF32 calls the Rust values_to_coeffs routine; see cheb for its inputs and errors.
func ValuesToCoeffsF32(input, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_values_to_coeffs_f32(read32(input), write32(out), d)
	})
}

// CoeffsToValuesF32 calls the Rust coeffs_to_values routine; see cheb for its inputs and errors.
func CoeffsToValuesF32(input, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_coeffs_to_values_f32(read32(input), write32(out), d)
	})
}

// ValuesFirstToCoeffsF32 calls the Rust values_first_to_coeffs routine; see cheb for its inputs and errors.
func ValuesFirstToCoeffsF32(input, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_values_first_to_coeffs_f32(read32(input), write32(out), d)
	})
}

// CoeffsToValuesFirstF32 calls the Rust coeffs_to_values_first routine; see cheb for its inputs and errors.
func CoeffsToValuesFirstF32(input, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_coeffs_to_values_first_f32(read32(input), write32(out), d)
	})
}

// BarycentricWeightsFirstF32 calls the Rust barycentric_weights_first routine; see cheb for its inputs and errors.
func BarycentricWeightsFirstF32(out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_weights_first_f32(write32(out), d)
	})
}

// BarycentricWeightsSecondF32 calls the Rust barycentric_weights_second routine; see cheb for its inputs and errors.
func BarycentricWeightsSecondF32(out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_weights_second_f32(write32(out), d)
	})
}

// BarycentricEvalF32 calls the Rust barycentric_eval routine; see cheb for its inputs and errors.
func BarycentricEvalF32(values []float32, x float32) (float32, error) {
	return result[float32](func(out *C.float, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_eval_f32(read32(values), C.float(x), out, d)
	})
}

// BarycentricEvalFirstF32 calls the Rust barycentric_eval_first routine; see cheb for its inputs and errors.
func BarycentricEvalFirstF32(values []float32, x float32) (float32, error) {
	return result[float32](func(out *C.float, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_barycentric_eval_first_f32(read32(values), C.float(x), out, d)
	})
}

// DerivativeF32 calls the Rust derivative routine; see cheb for its inputs and errors.
func DerivativeF32(interval cheb.Interval[float32], coeffs, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_derivative_f32(interval32(interval), read32(coeffs), write32(out), d)
	})
}

// IntegralF32 calls the Rust integral routine; see cheb for its inputs and errors.
func IntegralF32(interval cheb.Interval[float32], coeffs, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_integral_f32(interval32(interval), read32(coeffs), write32(out), d)
	})
}

// DefiniteIntegralF32 calls the Rust definite_integral routine; see cheb for its inputs and errors.
func DefiniteIntegralF32(interval cheb.Interval[float32], coeffs []float32) (float32, error) {
	return result[float32](func(out *C.float, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_definite_integral_f32(interval32(interval), read32(coeffs), out, d)
	})
}

// SeriesAddF32 calls the Rust series_add routine; see cheb for its inputs and errors.
func SeriesAddF32(a, b, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_series_add_f32(read32(a), read32(b), write32(out), d)
	})
}

// SeriesMultiplyF32 calls the Rust series_multiply routine; see cheb for its inputs and errors.
func SeriesMultiplyF32(a, b, out []float32) error {
	return status(func(d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_series_multiply_f32(read32(a), read32(b), write32(out), d)
	})
}

// HessenbergEigenvaluesF32 calls the Rust hessenberg_eigenvalues routine; see cheb for its inputs and errors.
func HessenbergEigenvaluesF32(h []float32, n int, re, im []float32) error {
	if n < 0 {
		return &cheb.InvalidInputError{Name: "n", Reason: "must be nonnegative"}
	}
	var d C.rm_cheb_error_detail
	code := C.rm_cheb_hessenberg_eigenvalues_f32(write32(h), C.size_t(n), write32(re), write32(im), &d)
	return finish(code, &d)
}

// RootsF32 calls the Rust roots routine; see cheb for its inputs and errors.
func RootsF32(interval cheb.Interval[float32], coeffs, out, work []float32) (int, error) {
	return result[int](func(out *C.size_t, d *C.rm_cheb_error_detail) C.int32_t {
		return C.rm_cheb_roots_f32(interval32(interval), read32(coeffs), write32(out), write32(work), out, d)
	})
}

// FromFnF32 calls the Rust from_fn routine; see cheb for its inputs and errors.
func FromFnF32(f func(float32) float32, interval cheb.Interval[float32], coeffs, work []float32) error {
	state := &callbackState[float32]{f: f}
	h := cgo.NewHandle(state)
	defer h.Delete()
	var d C.rm_cheb_error_detail
	ctx := unsafe.Pointer(&h)
	callback := C.rm_cheb_fn_f32(C.chebCallbackF32)
	code := C.rm_cheb_from_fn_f32(callback, ctx, interval32(interval), write32(coeffs), write32(work), &d)
	state.repanic()
	return finish(code, &d)
}

// FromFnAdaptiveF32 calls the Rust from_fn_adaptive routine; see cheb for its inputs and errors.
func FromFnAdaptiveF32(f func(float32) float32, interval cheb.Interval[float32], tol float32, coeffs, work []float32) (int, error) {
	state := &callbackState[float32]{f: f}
	h := cgo.NewHandle(state)
	defer h.Delete()
	var count C.size_t
	var d C.rm_cheb_error_detail
	ctx := unsafe.Pointer(&h)
	callback := C.rm_cheb_fn_f32(C.chebCallbackF32)
	code := C.rm_cheb_from_fn_adaptive_f32(callback, ctx, interval32(interval), C.float(tol), write32(coeffs), write32(work), &count, &d)
	state.repanic()
	return int(count), finish(code, &d)
}
