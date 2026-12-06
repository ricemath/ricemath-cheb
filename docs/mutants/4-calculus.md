Previously missed: 1; killed: 1; equivalent: 0.

| Location | Mutation | Result and reason |
|---|---|---|
| `src/calculus.rs:319`, `quadrature_weights` | `%` to `+` | The inner weights of the four-point f32 rule change because the larger cosine angle changes floating-point rounding. |

`tests/mutants_4_calculus.rs::four_point_weights_keep_the_rounded_cubic_rule`
checks the bits of both inner weights against the exact value `8/9` rounded to f32.
Symmetry and the exact integrals of `1` and `x^2` give these weights for
the nodes `-1`, `-1/2`, `1/2`, and `1`.

The focused test passes on the real code in less than 0.01 seconds.
The mutation check and the gate could not finish because the temporary disk
quota was exceeded. The kill count needs a completed mutation check.
There are no equivalent mutants in the supplied list.
