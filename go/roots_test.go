package cheb

import (
	"errors"
	"fmt"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

// errorKind names the kind of err as in the Rust error variants.
func errorKind(err error) string {
	sentinels := []struct {
		kind     string
		sentinel error
	}{
		{"EmptySlice", ErrEmptySlice},
		{"InvalidInput", ErrInvalidInput},
		{"TooLarge", ErrTooLarge},
		{"SliceTooShort", ErrSliceTooShort},
		{"NoConvergence", ErrNoConvergence},
	}
	for _, s := range sentinels {
		if errors.Is(err, s.sentinel) {
			return s.kind
		}
	}
	return ""
}

func rootsWorkLen(d int) int { return d*d + 2*d }

// replayRoots replays roots.tsv: exact count, rising order, |y-r| <= k*unit, error rows.
func replayRoots[T Float](t *testing.T) int {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/roots"))
	if err != nil {
		t.Fatal(err)
	}
	col, report := table.Col, replayReport{}
	for _, row := range table.Rows {
		report.Rows++
		iv := mustInterval[T](num(row[col("a")]), num(row[col("b")]))
		c, d := listT[T](row[col("coeffs")]), int(num(row[col("deg")]))
		out, work := make([]T, d), make([]T, rootsWorkLen(d))
		at := fmt.Sprintf("roots %s [%s, %s]", row[col("set")], row[col("a")], row[col("b")])
		n, errRoots := Roots(iv, c, out, work)
		if name := row[col("error")]; name != "-" {
			report.expectError(at, errRoots, name)
			continue
		}
		if want := int(num(row[col("count")])); errRoots != nil || n != want {
			report.Failures = append(report.Failures, fmt.Sprintf("%s: %d roots, %v, want %d", at, n, errRoots, want))
			continue
		}
		want, units := listT[float64](row[col("roots")]), listT[float64](row[col("units")])
		for i := range n {
			if i > 0 && out[i] < out[i-1] {
				report.Failures = append(report.Failures, fmt.Sprintf("%s: not rising at %d", at, i))
			}
			report.compare(fmt.Sprintf("%s root %d", at, i), float64(out[i]), want[i], num(row[col("k")])*units[i])
		}
		if d >= 1 {
			_, errShort := Roots(iv, c, out, make([]T, rootsWorkLen(d)-1))
			report.expectKind(at, errShort, ErrSliceTooShort, "work")
			_, errOut := Roots(iv, c, make([]T, d-1), work)
			report.expectKind(at, errOut, ErrSliceTooShort, "out")
		}
	}
	unit := IntervalUnit[T]()
	_, err = Roots(unit, nil, nil, nil)
	report.expectKind("empty", err, ErrEmptySlice, "coeffs")
	_, err = Roots(unit, []T{1, nan[T]()}, make([]T, 1), make([]T, 3))
	report.expectKind("nan", err, ErrInvalidInput, "coeffs")
	big := make([]T, 258)
	big[257] = 1
	_, err = Roots(unit, big, make([]T, 257), make([]T, rootsWorkLen(257)))
	report.expectKind("order", err, ErrTooLarge, "coeffs")
	return finishReplay(t, "roots", report)
}

func TestRootsReplayF64(t *testing.T) {
	if n := replayRoots[float64](t); n != 15 {
		t.Errorf("rows: %d", n)
	}
}

func TestRootsReplayF32(t *testing.T) {
	if n := replayRoots[float32](t); n != 15 {
		t.Errorf("rows: %d", n)
	}
}

func checkRootEdges[T Float](t *testing.T) {
	t.Helper()
	iv, e := IntervalUnit[T](), epsilon[T]()
	seven := func(n int) []T { return slices.Repeat([]T{7}, n) }
	out, work := seven(3), make([]T, 8)
	if n, err := Roots(iv, []T{1}, nil, nil); n != 0 || err != nil {
		t.Errorf("constant: %d %v", n, err)
	}
	// A tail at the strict trim threshold does not increase the degree.
	if n, err := Roots(iv, []T{0.5, 1, e}, out, work[:3]); n != 1 || err != nil || out[0] != -0.5 || out[1] != 7 {
		t.Errorf("trim: %d %v %v", n, err, out)
	}
	minNormal, maxValue := fromF64[T](0x1p-1022), fromF64[T](math.MaxFloat64)
	if is32[T]() {
		minNormal, maxValue = fromF64[T](0x1p-126), fromF64[T](math.MaxFloat32)
	}
	tiny := T(minNormal * e)
	for _, c := range [][]T{{0, tiny, tiny}, {0, maxValue, maxValue}} {
		n, err := Roots(iv, c, out, work)
		if n != 2 || err != nil || abs(out[0]+1) > 16*e || abs(out[1]-0.5) > 16*e {
			t.Errorf("scale %v: %d %v %v", c, n, err, out)
		}
	}
	out = seven(3)
	if n, err := Roots(iv, []T{2, 1}, out, work); n != 0 || err != nil || !slices.Equal(out, seven(3)) {
		t.Errorf("outside: %d %v %v", n, err, out)
	}
}

func TestRootsTrimAndScaleEdges(t *testing.T) {
	checkRootEdges[float32](t)
	checkRootEdges[float64](t)
}

func TestRootsCheckErrorsInContractOrder(t *testing.T) {
	iv := IntervalUnit[float64]()
	var report replayReport
	probe := func(name string, c, out, work []float64, sentinel error, input string) {
		_, err := Roots(iv, c, out, work)
		report.expectKind(name, err, sentinel, input)
	}
	probe("empty", nil, nil, nil, ErrEmptySlice, "coeffs")
	probe("inf", []float64{math.Inf(1)}, nil, nil, ErrInvalidInput, "coeffs")
	probe("zero", []float64{0, math.Copysign(0, -1)}, nil, nil, ErrInvalidInput, "coeffs")
	probe("long", make([]float64, 4098), nil, nil, ErrTooLarge, "coeffs")
	high := make([]float64, 258)
	high[257] = 1
	_, err := Roots(iv, high, nil, nil)
	var large *TooLargeError
	if !errors.As(err, &large) || large.Value != 257 || large.Max != 256 {
		t.Errorf("degree: %v", err)
	}
	probe("out", []float64{0, 1}, nil, nil, ErrSliceTooShort, "out")
	probe("work", []float64{0, 1}, make([]float64, 1), make([]float64, 2), ErrSliceTooShort, "work")
	var short *SliceTooShortError
	_, err = Roots(iv, []float64{0, 1}, make([]float64, 1), make([]float64, 2))
	if !errors.As(err, &short) || short.Needed != 3 || short.Found != 2 {
		t.Errorf("work detail: %v", err)
	}
	finishReplay(t, "roots errors", report)
}

func TestSeriesExtremaConstantAndTies(t *testing.T) {
	iv, work := IntervalUnit[float64](), make([]float64, 32)
	for _, c := range []struct {
		coeffs []float64
		want   [4]float64
	}{{[]float64{3}, [4]float64{-1, 3, -1, 3}}, {make([]float64, 3), [4]float64{-1, 0, -1, 0}}, {[]float64{0, 0, 1}, [4]float64{0, -1, -1, 1}}} {
		if got, err := SeriesExtrema(iv, c.coeffs, work); err != nil || got != c.want {
			t.Errorf("%v: %v %v, want %v", c.coeffs, got, err, c.want)
		}
	}
}

// extremaRow checks one row of extrema.tsv; it returns false for a row that is an error row.
func extremaRow[T Float](t *testing.T, r *replayReport, line string) {
	t.Helper()
	f := strings.Split(line, "\t")
	iv := mustInterval[T](num(f[1]), num(f[2]))
	var c []T
	for _, s := range strings.Split(f[3], ",") {
		if s != "" {
			c = append(c, T(num(s)))
		}
	}
	work := make([]T, int(num(f[4])))
	got, err := SeriesExtrema(iv, c, work)
	if strings.Contains(f[5], ":") {
		kind, name, _ := strings.Cut(f[5], ":")
		if errorKind(err) != kind || errorName(err) != name {
			r.Failures = append(r.Failures, fmt.Sprintf("%s: %v, want %s", line, err, f[5]))
		}
		r.ErrorRows++
		return
	}
	if err != nil {
		r.Failures = append(r.Failures, line+": "+err.Error())
		return
	}
	vb := num(f[7])
	for _, ref := range []string{f[5], f[6]} {
		want := listT[float64](ref)
		for _, j := range []int{1, 3} {
			r.compare(line, float64(got[j]), want[j], vb)
		}
		if f[9] == "True" {
			for _, j := range []int{0, 2} {
				r.compare(line, float64(got[j]), want[j], num(f[8]))
			}
		}
	}
	extremaProperties(r, line, iv, c, work, got, vb)
}

func extremaProperties[T Float](r *replayReport, line string, iv Interval[T], c, work []T, got [4]T, vb float64) {
	for i := 0; i <= 1000; i++ {
		tt := iv.A() + T(T(iv.B()-iv.A())*fromUsize[T](i))/1000
		y, err := EvalSeriesOn(iv, c, tt)
		if err != nil {
			r.Failures = append(r.Failures, line+": "+err.Error())
			break
		}
		if float64(got[1])-vb > float64(y) || float64(y) > float64(got[3])+vb {
			r.Failures = append(r.Failures, fmt.Sprintf("%s: %g outside %v", line, y, got))
			break
		}
	}
	negative := make([]T, len(c))
	for i, x := range c {
		negative[i] = -x
	}
	neg, err := SeriesExtrema(iv, negative, work)
	if err != nil {
		r.Failures = append(r.Failures, line+" neg: "+err.Error())
		return
	}
	r.compare(line+" neg min", float64(neg[1]), -float64(got[3]), vb)
	r.compare(line+" neg max", float64(neg[3]), -float64(got[1]), vb)
	if iv == IntervalUnit[T]() && len(c) > 1 && !slices.ContainsFunc(c[:len(c)-1], func(x T) bool { return x != 0 }) {
		r.compare(line+" min", float64(got[1]), -1, 16*float64(epsilon[T]()))
		r.compare(line+" max", float64(got[3]), 1, 16*float64(epsilon[T]()))
	}
}

func replayExtrema[T Float](t *testing.T, path string) {
	t.Helper()
	text, err := os.ReadFile(path) //nolint:gosec // The test supplies the path.
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, line := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		if !strings.HasPrefix(line, "#") {
			report.Rows++
			extremaRow[T](t, &report, line)
		}
	}
	t.Log("extrema rows:", strconv.Itoa(report.Rows))
	if report.Rows != 38 {
		report.Failures = append(report.Failures, fmt.Sprintf("%d rows", report.Rows))
	}
	finishReplay(t, "extrema", report)
}

func TestSeriesExtremaOracleAndProperties(t *testing.T) {
	replayExtrema[float64](t, "../tests/data/extrema.tsv")
	replayExtrema[float32](t, "../tests/data/extrema_f32.tsv")
}
