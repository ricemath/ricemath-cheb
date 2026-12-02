package cheb

import (
	"errors"
	"fmt"
)

// Sentinels identify error kinds through errors.Is.
var (
	ErrInvalidInput   = errors.New("invalid input")
	ErrTooLarge       = errors.New("above limit")
	ErrLengthMismatch = errors.New("length mismatch")
	ErrSliceTooShort  = errors.New("slice too short")
	ErrEmptySlice     = errors.New("empty slice")
	ErrNoConvergence  = errors.New("no convergence")
)

// InvalidInputError reports an input outside its domain.
type (
	InvalidInputError struct{ Name, Reason string }
	// TooLargeError reports a size above its limit.
	TooLargeError struct {
		Name       string
		Value, Max int
	}
	// LengthMismatchError reports a slice with the wrong length.
	LengthMismatchError struct {
		Name            string
		Expected, Found int
	}
	// SliceTooShortError reports insufficient slice space.
	SliceTooShortError struct {
		Name          string
		Needed, Found int
	}
	// EmptySliceError reports a slice with no elements.
	EmptySliceError struct{ Name string }
	// NoConvergenceError reports an iteration that reached its limit.
	NoConvergenceError struct{ Reason string }
)

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

func (e *TooLargeError) Error() string {
	return fmt.Sprintf("%s = %d is above the limit %d", e.Name, e.Value, e.Max)
}

func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("slice %s has length %d, it must have length %d", e.Name, e.Found, e.Expected)
}

func (e *SliceTooShortError) Error() string {
	return fmt.Sprintf("slice %s has length %d, it must have length %d or more", e.Name, e.Found, e.Needed)
}
func (e *EmptySliceError) Error() string    { return fmt.Sprintf("slice %s is empty", e.Name) }
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is the sentinel for this error kind.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// Is reports whether target is the sentinel for this error kind.
func (e *TooLargeError) Is(target error) bool { return target == ErrTooLarge }

// Is reports whether target is the sentinel for this error kind.
func (e *LengthMismatchError) Is(target error) bool { return target == ErrLengthMismatch }

// Is reports whether target is the sentinel for this error kind.
func (e *SliceTooShortError) Is(target error) bool { return target == ErrSliceTooShort }

// Is reports whether target is the sentinel for this error kind.
func (e *EmptySliceError) Is(target error) bool { return target == ErrEmptySlice }

// Is reports whether target is the sentinel for this error kind.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
