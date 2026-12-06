Previously missed: 1; killed: 1; equivalent: 0.

| Location | Mutation | Result and reason |
|---|---|---|
| `src/calculus.rs:319`, `quadrature_weights` | `%` to `+` | The inner weights of the four-point f32 rule change because the larger cosine angle changes floating-point rounding. |

`tests/mutants_4_calculus.rs::four_point_weights_keep_the_rounded_cubic_rule`
checks the bits of both inner weights against the exact value `8/9` rounded to f32.
Symmetry and the exact integrals of `1` and `x^2` give these weights for
the nodes `-1`, `-1/2`, `1/2`, and `1`.

The focused test passes on the real code in less than 0.01 seconds.
The focused cargo-mutants check reports one mutant tested and one caught.
The full calculus run with cargo-mutants 27.1.0 reports 176 mutants tested:
164 caught, 12 that could not compile, zero missed, and zero timeouts.
There are no equivalent mutants in the supplied list.

The gate passes the checks before the Wine harness. The harness cannot start
because Wine cannot create its server directory under `/run/user/1000` in
the read-only sandbox. The gate does not reach `GATE GREEN` in this environment.
