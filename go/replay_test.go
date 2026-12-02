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

// Numeric fields accept infinities and NaN. A dash denotes an empty list.
func num(field string) float64 {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", field, err))
	}
	return v
}

func list(field string) []float64 { return listT[float64](field) }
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
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }
func nan[T Float]() T                { return T(math.NaN()) }

func errorName(err error) string {
	switch e := err.(type) {
	case *InvalidInputError:
		return e.Name
	case *TooLargeError:
		return e.Name
	case *LengthMismatchError:
		return e.Name
	case *SliceTooShortError:
		return e.Name
	case *EmptySliceError:
		return e.Name
	}
	return ""
}

// replayReport records all failures, numeric rows, error probes, and the largest
// absolute error. Every bound uses err <= bound, which rejects NaN.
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
	if !within(delta, bound) {
		r.Failures = append(r.Failures, fmt.Sprintf("%s: %g vs %g (error %g, bound %g)", at, value, oracle, delta, bound))
	}
}

func (r replayReport) message() string {
	return fmt.Sprintf("failed rows: %d\n%s", len(r.Failures), strings.Join(r.Failures, "\n"))
}

func (r replayReport) finish(t *testing.T) {
	t.Helper()
	if len(r.Failures) != 0 {
		t.Errorf("%s", r.message())
	}
}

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

// replayAlgebra uses |y_i-o_i| <= k*unit, with the input and output error
// probes of replay_alg, replay_add, and replay_multiply in tests/common/planned.rs.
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
		for i, oracle := range list(field("o")) {
			report.compare(fmt.Sprintf("%s [%d]", at, i), float64(out[i]), oracle, num(field("k"))*num(field("unit")))
		}
	}
	one, zero := []T{1}, make([]T, 1)
	report.expectError(op, f(nil, one, zero), "a")
	report.expectError(op, f(one, nil, zero), "b")
	report.expectError(op, f([]T{nan[T]()}, one, zero), "a")
	report.expectError(op, f(one, []T{1, nan[T]()}, make([]T, 2)), "b")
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

// Monomial data has no column header and has variable-width error rows. Keep
// its reader separate from fixture.Read, which requires a rectangular table.
func monomialRows[T Float](t *testing.T) [][]string {
	t.Helper()
	text, err := os.ReadFile(replayPath[T]("data/monomial"))
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		if !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

// replayMonomial matches tests/monomial.rs: O uses k*unit; X adds
// 1e-8*(1+abs(numpy)). Work beyond 2*n must keep its original value.
func replayMonomial[T Float](t *testing.T, op string, f func([]T, []T, []T) error) replayReport {
	t.Helper()
	report := replayReport{}
	for index, row := range monomialRows[T](t) {
		if row[0] != op {
			continue
		}
		at := fmt.Sprintf("monomial %s row=%d", op, index)
		if row[1] == "error" {
			monomialError(&report, at, row, f)
			continue
		}
		report.Rows++
		a, oracle, units, coarse := listT[T](row[1]), list(row[2]), list(row[3]), list(row[5])
		out, work := make([]T, len(oracle)), make([]T, 2*len(a)+1)
		for i := range out {
			out[i] = nan[T]()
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
		a = []T{nan[T]()}
	}
	out, work := []T{1, 1}, []T{1, 1}
	err := f(a, out, work)
	r.expectError(at, err, row[4])
	expected := ErrInvalidInput
	if row[3] == "EmptySlice" {
		expected = ErrEmptySlice
	}
	if !errors.Is(err, expected) {
		r.Failures = append(r.Failures, fmt.Sprintf("%s: expected %s, got %v", at, row[3], err))
	}
	for _, v := range append(out, work...) {
		r.compare(at+" error buffer", float64(v), 1, 0)
	}
}
