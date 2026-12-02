package cheb_test

import (
	"errors"
	"fmt"

	cheb "github.com/ricemath/ricemath-cheb-rust/go"
)

func ExampleSeriesAdd() {
	// docs:start
	// Add two constant series. The caller supplies the output slice.
	a, b := []float64{-0.5}, []float64{1}
	out := make([]float64, 1)
	if err := cheb.SeriesAdd(a, b, out); err != nil {
		panic(err)
	}
	fmt.Printf("sum: %.10g\n", out[0])
	// docs:end

	// Output:
	// sum: 0.5
}

func ExampleDerivative() {
	// The derivative of a constant on [-1, 1] is zero.
	out := make([]float64, 1)
	if err := cheb.Derivative(cheb.IntervalUnit[float64](), []float64{-0.5}, out); err != nil {
		panic(err)
	}
	fmt.Printf("derivative: %.10g\n", out[0])
	// Output:
	// derivative: 0
}

func ExampleHessenbergEigenvalues() {
	// The first eigen fixture is a one-by-one matrix. h is overwritten.
	h := []float64{2.5}
	re, im := make([]float64, 1), make([]float64, 1)
	if err := cheb.HessenbergEigenvalues(h, 1, re, im); err != nil {
		panic(err)
	}
	fmt.Printf("eigenvalue: %.10g %+.10gi\n", re[0], im[0])
	// Output:
	// eigenvalue: 2.5 +0i
}

func ExampleChebyshevPointsFirst() {
	out := make([]float32, 1)
	if err := cheb.ChebyshevPointsFirst(out); err != nil {
		panic(err)
	}
	fmt.Printf("point: %.10g\n", out[0])
	// Output:
	// point: 0
}

func Example_errors() {
	// docs:start
	// An empty coefficient slice is also invalid in Rust.
	_, err := cheb.EvalSeries([]float64{}, 0)
	fmt.Printf("empty slice: %t\n", errors.Is(err, cheb.ErrEmptySlice))
	var detail *cheb.EmptySliceError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s\nerror: %s\n", detail.Name, detail)
	}
	// docs:end

	// Output:
	// empty slice: true
	// field: coeffs
	// error: slice coeffs is empty
}
