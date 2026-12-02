//go:build cgo

package chebcgo

/*
#include "ricemath_cheb.h"
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	cheb "github.com/ricemath/ricemath-cheb-rust/go"
)

type callbackState[T cheb.Float] struct {
	f        func(T) T
	panicked bool
	value    any
}

func (s *callbackState[T]) call(x T) (out T) {
	out = T(math.NaN())
	if s.panicked {
		return out
	}
	done := false
	defer func() {
		if !done {
			s.value = recover()
			s.panicked = true
			out = T(math.NaN())
		}
	}()
	out = s.f(x)
	done = true
	return out
}

func (s *callbackState[T]) repanic() {
	if s.panicked {
		panic(s.value)
	}
}

// chebCallback uses a handle whose scalar storage stays live for the C call.
//
//export chebCallback
func chebCallback(x C.double, ctx unsafe.Pointer) C.double {
	h := *(*cgo.Handle)(ctx)
	return C.double(h.Value().(*callbackState[float64]).call(float64(x)))
}

// chebCallbackF32 is the float32 callback boundary.
//
//export chebCallbackF32
func chebCallbackF32(x C.float, ctx unsafe.Pointer) C.float {
	h := *(*cgo.Handle)(ctx)
	return C.float(h.Value().(*callbackState[float32]).call(float32(x)))
}
