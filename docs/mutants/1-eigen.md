Before: 74 missed; killed by this row: 68; equivalent: 6.

The row tests exact values, input errors, overwritten storage, and QR similarity.
No production line changes. The source locations below refer to the packet.

| Location in src/eigen.rs | Mutation | Code fact |
|---|---|---|
| scale_to_unit:144, guard comparison | `<` to `<=` | Finite f64 values need at most 1023 halvings, so the guard cannot reach 4096. |
| scale_to_unit:148 | `+=` to `*=` | Finite inputs reach the scale interval before the guard limit, so a guard that stays zero has no effect. |
| scale_to_unit:150, guard comparison | `<` to `<=` | Finite f64 values need at most 1074 doublings, so the guard cannot reach 8192. |
| scale_to_unit:150, positive maximum | `>` to `>=` | The zero maximum returns early, and doubling a positive finite maximum keeps it positive. |
| scale_to_unit:154 | `+=` to `*=` | Finite inputs reach the scale interval before the guard limit, so a guard that stays zero has no effect. |
| reflector:360 | `||` to `&&` | With nonzero sigma, beta has nonzero magnitude and the sign opposite x, so neither beta nor x minus beta is zero. |

Timeout audit:

| Location | Mutation | Limit |
|---|---|---|
| drive_qr:192 | `-=` to `+=` | No local iteration limit; checked slice access returns an error when the increasing high index leaves the matrix. |
| drive_qr:192 | `-=` to `/=` | No local iteration limit; division by one leaves high fixed and a small subdiagonal can repeat forever. |
| drive_qr:210 | `-=` to `+=` | No local iteration limit; checked slice access returns an error when the increasing high index leaves the matrix. |
| unreduced_start:269 | `-=` to `/=` | No iteration limit; division by one leaves low fixed when its subdiagonal is not small. |
| sort_pairs:487 | `-=` to `/=` | No iteration limit; division by one leaves j fixed and the predecessor comparison can stay true. |

The removed QR limit is checked in a child process with a two-second deadline.
The other tests finish in less than one second. The exact Jordan-chain cases
use the identity plus a nilpotent chain; the shift reverses the chain and its signs.
