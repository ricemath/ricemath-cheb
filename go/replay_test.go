package cheb

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

func num(field string) float64 {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", field, err))
	}
	return v
}

func listT[T Float](field string) []T {
	values, err := fixture.Floats(field, ",")
	if err != nil {
		panic(err)
	}
	out := make([]T, len(values))
	for i, v := range values {
		out[i] = T(v)
	}
	return out
}

func errorName(err error) string {
	var invalid *InvalidInputError
	var large *TooLargeError
	var length *LengthMismatchError
	var short *SliceTooShortError
	var empty *EmptySliceError
	switch {
	case errors.As(err, &invalid):
		return invalid.Name
	case errors.As(err, &large):
		return large.Name
	case errors.As(err, &length):
		return length.Name
	case errors.As(err, &short):
		return short.Name
	case errors.As(err, &empty):
		return empty.Name
	default:
		return ""
	}
}

type replayReport struct {
	Rows, ErrorRows int
	WorstError      float64
	Failures        []string
}

func (r *replayReport) expectError(at string, err error, name string) {
	r.ErrorRows++
	if err == nil || errorName(err) != name {
		r.Failures = append(r.Failures, fmt.Sprintf("%s: expected error naming %s, got %v", at, name, err))
	}
}

func (r *replayReport) compare(at string, value, oracle, bound float64) {
	delta := math.Abs(value - oracle)
	r.WorstError = math.Max(r.WorstError, delta)
	if !(delta <= bound) {
		r.Failures = append(r.Failures, fmt.Sprintf("%s: %g vs %g (error %g, bound %g)", at, value, oracle, delta, bound))
	}
}

func (r replayReport) message() string { return "failed rows: " + strings.Join(r.Failures, "\n") }

func (r *replayReport) requireRows(op string) {
	if r.Rows == 0 {
		r.Failures = append(r.Failures, op+": no fixture rows")
	}
}

func replayPath[T Float](base string) string {
	if is32[T]() {
		base += "_f32"
	}
	return "../tests/" + base + ".tsv"
}

// replayAlgebra uses |y_i-o_i| <= k*unit and the Rust replay error probes.
func replayAlgebra[T Float](t *testing.T, op string, f func([]T, []T, []T) error) replayReport {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/algebra"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("op") != op {
			continue
		}
		report.Rows++
		a, b := listT[T](field("a")), listT[T](field("b"))
		out := make([]T, int(num(field("out_len"))))
		at := fmt.Sprintf("algebra %s %s out_len=%d", op, field("set"), len(out))
		if err := f(a, b, out); err != nil {
			report.Failures = append(report.Failures, fmt.Sprintf("%s: %v", at, err))
			continue
		}
		for i, oracle := range listT[float64](field("o")) {
			report.compare(fmt.Sprintf("%s [%d]", at, i), float64(out[i]), oracle, num(field("k"))*num(field("unit")))
		}
	}
	one, zero := []T{1}, make([]T, 1)
	report.expectError(op, f(nil, one, zero), "a")
	report.expectError(op, f(one, nil, zero), "b")
	report.expectError(op, f([]T{T(math.NaN())}, one, zero), "a")
	report.expectError(op, f(one, []T{1, T(math.NaN())}, make([]T, 2)), "b")
	if op == "add" {
		report.expectError(op, f([]T{1, 1}, one, zero), "out")
	}
	if op == "multiply" {
		report.expectError(op, f(one, one, nil), "out")
		report.expectError(op, f(one, one, make([]T, 4098)), "out")
	}
	report.requireRows(op)
	return report
}

// replayMonomial matches tests/monomial.rs: O uses k*unit; X adds
// 1e-8*(1+abs(numpy)). Work beyond 2*n must keep its original value.
func replayMonomial[T Float](t *testing.T, op string, f func([]T, []T, []T) error) replayReport {
	t.Helper()
	text, err := os.ReadFile(replayPath[T]("data/monomial"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for index, line := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		row := strings.Split(line, "\t")
		if row[0] != op {
			continue
		}
		at := fmt.Sprintf("monomial %s row=%d", op, index)
		if row[1] == "error" {
			monomialError(&report, at, row, f)
			continue
		}
		report.Rows++
		a, oracle, units, coarse := listT[T](row[1]), listT[float64](row[2]), listT[float64](row[3]), listT[float64](row[5])
		out, work := make([]T, len(oracle)), make([]T, 2*len(a)+1)
		for i := range out {
			out[i] = T(math.NaN())
		}
		for i := range work {
			work[i] = 1
		}
		if err := f(a, out, work); err != nil {
			report.Failures = append(report.Failures, fmt.Sprintf("%s: %v", at, err))
			continue
		}
		report.compare(at+" extra work", float64(work[len(work)-1]), 1, 0)
		for i, v := range out {
			bound := num(row[4]) * units[i]
			report.compare(at, float64(v), oracle[i], bound)
			report.compare(at+" numpy", float64(v), coarse[i], bound+1e-8*(1+math.Abs(coarse[i])))
		}
	}
	report.requireRows(op)
	return report
}

func monomialError[T Float](r *replayReport, at string, row []string, f func([]T, []T, []T) error) {
	var a []T
	if row[2] != "empty" {
		a = []T{T(math.NaN())}
	}
	out, work := []T{1, 1}, []T{1, 1}
	err := f(a, out, work)
	r.expectError(at, err, row[4])
	expected := map[string]error{"EmptySlice": ErrEmptySlice, "InvalidInput": ErrInvalidInput}[row[3]]
	if !errors.Is(err, expected) {
		r.Failures = append(r.Failures, fmt.Sprintf("%s: expected %s, got %v", at, row[3], err))
	}
	for _, v := range append(out, work...) {
		r.compare(at+" error buffer", float64(v), 1, 0)
	}
}

// Given the rounded fresh stream, both precisions meet O with the Rust route bounds.
func sharedFresh[T Float](t *testing.T, eval func(Interval[T], []T, T) (T, error), integral func(Interval[T], []T) (T, error), first, second func([]T) error, multiply func([]T, []T, []T) error) {
	t.Helper()
	count := 0
	kind, eps := "f64", 0x1p-52
	if T(1)+T(0x1p-24) == T(1) {
		kind, eps = "f32", 0x1p-23
	}
	for _, r := range freshRows(t, kind) {
		line := strings.Join(r, "\t")
		n, x := int(num(r[2])), T(num(r[5]))
		left, right := r[6], r[7]
		if left == "" {
			left = "-"
		}
		if right == "" {
			right = "-"
		}
		c, c2 := listT[T](left), listT[T](right)
		out := make([]T, n)
		var got T
		var callErr error
		points := strings.HasPrefix(r[0], "chebyshev_points")
		switch r[0] {
		case "chebyshev_points_first":
			callErr = first(out)
			got = out[int(x)]
		case "chebyshev_points_second":
			callErr = second(out)
			got = out[int(x)]
		case "series_multiply":
			callErr = multiply(c, c2, out)
			got = out[int(x)]
		case "eval_series_on", "definite_integral":
			iv, e := NewInterval(T(num(r[3])), T(num(r[4])))
			if e != nil {
				t.Fatal(e)
			}
			if r[0] == "eval_series_on" {
				got, callErr = eval(iv, c, x)
			} else {
				got, callErr = integral(iv, c)
			}
		default:
			t.Fatalf("unknown fresh routine %s", r[0])
		}
		bound := 16 * eps * num(r[9])
		if points {
			bound = 4 * eps
		}
		if callErr != nil || !(math.Abs(float64(got)-num(r[8])) <= bound) {
			t.Fatalf("%s: %g, %v", line, got, callErr)
		}
		count++
	}
	if count != 152 {
		t.Fatalf("fresh count %d", count)
	}
}

func TestSharedFreshStream(t *testing.T) {
	sharedFresh(t, EvalSeriesOn[float64], DefiniteIntegral[float64], ChebyshevPointsFirst[float64], ChebyshevPointsSecond[float64], SeriesMultiply[float64])
	sharedFresh(t, EvalSeriesOn[float32], DefiniteIntegral[float32], ChebyshevPointsFirst[float32], ChebyshevPointsSecond[float32], SeriesMultiply[float32])
}

func freshRows(t *testing.T, kind string) [][]string {
	t.Helper()
	data, err := os.ReadFile("../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "fn\t") {
			continue
		}
		r := strings.Split(line, "\t")
		if len(r) != 11 {
			t.Fatal("fresh column count")
		}
		if r[1] == kind {
			rows = append(rows, r)
		}
	}
	return rows
}
