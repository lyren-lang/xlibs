# primal_check

Port of [primal-check](https://crates.io/crates/primal-check) 0.3.4: whether a number of 64 bits is prime, or a power

```
let env.deps.primal_check

let prime  := primal_check.miller_rabin 22801763489;  // true
let (y, k) := primal_check.as_perfect_power 1000;     // 10 and 3
let power  := primal_check.as_prime_power 1024;       // some (2, 10)
```

The answers are exact for all numbers. The port multiplies in the form of Montgomery, where the crate divides numbers of 128 bits, and needs 7 bases instead of up to 12.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| primal_check.miller_rabin/64 | 15.0 µs | 1.29 µs | 11.55 |
| primal_check.miller_rabin/32 | 290 ns | 296 ns | 0.98 |
| primal_check.miller_rabin/composite/64 | 1.22 µs | 200 ns | 6.13 |
| primal_check.as_perfect_power/64 | 298 ns | 92.1 ns | 3.24 |
| primal_check.as_perfect_power/power/63 | 58.9 ns | 30.2 ns | 1.95 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds primal_check` times them again.

## Licence

MIT or Apache 2.0, as the crate.
