package cheb

import (
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

type pointSet struct {
	n    int
	x, w []float64
	k    float64
}

// readPointSets groups the rows of points.tsv of one kind by their set size n.
func readPointSets[T Float](t *testing.T, kind string) []pointSet {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/points"))
	if err != nil {
		t.Fatal(err)
	}
	var sets []pointSet
	for _, row := range table.Rows {
		if row[table.Col("kind")] != kind {
			continue
		}
		n := int(num(row[table.Col("n")]))
		if len(sets) == 0 || sets[len(sets)-1].n != n {
			sets = append(sets, pointSet{n: n, k: num(row[table.Col("k")])})
		}
		s := &sets[len(sets)-1]
		s.x = append(s.x, num(row[table.Col("x")]))
		s.w = append(s.w, num(row[table.Col("w")]))
	}
	return sets
}

// expectKind records a failure unless err matches the sentinel and names the input.
func (r *replayReport) expectKind(at string, err, sentinel error, name string) {
	r.expectError(at, err, name)
	if !errorIs(err, sentinel) {
		r.Failures = append(r.Failures, fmt.Sprintf("%s: wrong error kind %v", at, err))
	}
}

// replayPoints replays points.tsv: values within k*eps, symmetry, rising order, middle 0, ends.
func replayPoints[T Float](t *testing.T, kind string, f func([]T) error) int {
	t.Helper()
	sets := readPointSets[T](t, kind)
	report := replayReport{}
	for _, s := range sets {
		report.Rows++
		at := fmt.Sprintf("points %s n=%d", kind, s.n)
		y := make([]T, s.n)
		if err := f(y); err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		for j, v := range y {
			report.compare(fmt.Sprintf("%s j=%d", at, j), float64(v), s.x[j], s.k*float64(epsilon[T]()))
			if v != -y[s.n-1-j] || (j > 0 && v <= y[j-1]) {
				report.Failures = append(report.Failures, fmt.Sprintf("%s j=%d: not symmetric or not rising", at, j))
			}
		}
		if (s.n%2 == 1 && y[s.n/2] != 0) || (kind == "second" && s.n > 1 && (y[0] != -1 || y[s.n-1] != 1)) {
			report.Failures = append(report.Failures, at+": middle or ends wrong")
		}
	}
	report.expectKind(kind, f(nil), ErrEmptySlice, "out")
	report.expectKind(kind, f(make([]T, 4098)), ErrTooLarge, "out")
	return finishReplay(t, kind, report)
}

func finishReplay(t *testing.T, op string, report replayReport) int {
	t.Helper()
	t.Logf("%s: %d rows, %d error probes, worst error %g", op, report.Rows, report.ErrorRows, report.WorstError)
	if len(report.Failures) > 0 {
		t.Error(report.message())
	}
	return report.Rows
}

func TestChebyshevPointsFirstReplaysTheFixtures(t *testing.T) {
	if n := replayPoints(t, "first", ChebyshevPointsFirst[float64]); n != 16 {
		t.Errorf("f64 sets: %d", n)
	}
	if n := replayPoints(t, "first", ChebyshevPointsFirst[float32]); n != 16 {
		t.Errorf("f32 sets: %d", n)
	}
}

func TestChebyshevPointsSecondReplaysTheFixtures(t *testing.T) {
	if n := replayPoints(t, "second", ChebyshevPointsSecond[float64]); n != 16 {
		t.Errorf("f64 sets: %d", n)
	}
	if n := replayPoints(t, "second", ChebyshevPointsSecond[float32]); n != 16 {
		t.Errorf("f32 sets: %d", n)
	}
}

func TestChebyshevPointsSecondSetsAreNested(t *testing.T) {
	for _, m := range []int{1, 2, 8, 64, 2048} {
		small, large := make([]float64, m+1), make([]float64, 2*m+1)
		if err := ChebyshevPointsSecond(small); err != nil {
			t.Fatal(err)
		}
		if err := ChebyshevPointsSecond(large); err != nil {
			t.Fatal(err)
		}
		for j := 0; j <= m; j++ {
			if math.Abs(small[j]-large[2*j]) > 0x1p-52 {
				t.Errorf("m=%d j=%d: %g vs %g", m, j, small[j], large[2*j])
			}
		}
	}
}

func TestChebyshevPointsSmallSetsAndErrors(t *testing.T) {
	one := []float64{5}
	if err := ChebyshevPointsSecond(one); err != nil || one[0] != 0 {
		t.Errorf("second n=1: %v %v", one, err)
	}
	one[0] = 5
	if err := ChebyshevPointsFirst(one); err != nil || one[0] != 0 {
		t.Errorf("first n=1: %v %v", one, err)
	}
	two := make([]float32, 2)
	if err := ChebyshevPointsSecond(two); err != nil || two[0] != -1 || two[1] != 1 {
		t.Errorf("second n=2: %v %v", two, err)
	}
	var report replayReport
	report.expectKind("first", ChebyshevPointsFirst[float64](nil), ErrEmptySlice, "out")
	report.expectKind("second", ChebyshevPointsSecond(make([]float64, 4098)), ErrTooLarge, "out")
	finishReplay(t, "small", report)
	var large *TooLargeError
	if err := ChebyshevPointsFirst(make([]float64, 4098)); !asTooLarge(err, &large) || large.Value != 4098 || large.Max != 4097 {
		t.Errorf("too large detail: %v", err)
	}
}
