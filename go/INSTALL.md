# Install

## Requirements

- Go 1.24 or newer (the `go` line of `go.mod`).
- No C compiler.

## Add the module

```sh
go get ricemath.com/cheb@latest
```

For a fixed version, use `go get ricemath.com/cheb@v0.1.1`.

Import the package:

```go
import "ricemath.com/cheb"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/cheb"
)

func main() {
	out := make([]float64, 1)
	_ = cheb.SeriesAdd([]float64{-0.5}, []float64{1}, out)
	fmt.Println(out[0])
}
```

The program prints `0.5`.

## Direct proxy

With `GOPROXY=direct`, use Go 1.25 or later. The go-import page of ricemath.com names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` in your application. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb/go
go test ./...
```

The tests that need the repository run only in a clone.

## Maintainers

The folder `cgo` holds a package that calls the Rust C library. It needs cgo and the build tag `ricemath_capi`. Build the C library first. See the package comment of `ricemath.com/cheb/cgo`.
