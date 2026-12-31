# fastrand

Port of [fastrand](https://crates.io/crates/fastrand) 2.5.0: fast random numbers of the generator wyrand

```
let env.deps.fastrand

let (n, seed)    := fastrand.next 42;
let (dice, seed) := fastrand.below_u32 6 seed;
let (part, seed) := fastrand.next_f64 seed;
let seed         := fastrand.shuffle seed items[0..end];
```

The state is a number that each function takes and gives back, so the same seed gives the same sequence as `Rng::with_seed` of the crate. There are `next`, `next_u32`, `below_u32`, `below_u64`, `next_f64`, `alphanumeric`, `fill` for a slice of `u8` and `shuffle` for a slice of `u32`. The generator that each thread of the crate has, `f32`, other widths, ranges that do not start at 0 and choices from a list are not here. No secret may depend on the numbers.

## Speed

A speed above 1 is faster than the crate. `refill` and `reshuffle` go over the same room a hundred times.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| fastrand.next/1000 | 680 ns | 612 ns | 1.11 |
| fastrand.below_u32/1000 | 864 ns | 926 ns | 0.93 |
| fastrand.below_u64/1000 | 675 ns | 650 ns | 1.04 |
| fastrand.f64/1000 | 795 ns | 766 ns | 1.04 |
| fastrand.alphanumeric/1000 | 805 ns | 929 ns | 0.87 |
| fastrand.refill/4096 | 16.9 µs | 18.5 µs | 0.91 |
| fastrand.reshuffle/256 | 19.0 µs | 25.1 µs | 0.76 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds fastrand` times them again.

## Licence

MIT or Apache 2.0, as the crate.
