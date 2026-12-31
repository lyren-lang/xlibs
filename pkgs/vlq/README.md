# vlq

Port of [vlq](https://crates.io/crates/vlq) 0.5.1: numbers in the letters of Base64, as source maps have them

```
let env.deps.vlq

vlq.write (-7) out;
let (number, next) := vlq.read 0 data
```

`vlq.read` gives the place behind the number, where the crate moves an iterator, and fails with `too_short`, `bad_letter` or `overflow`.

The least number of 64 bits comes out as -2^62, as it does from the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| vlq.write/short/256 | 649 ns | 714 ns | 0.91 |
| vlq.write/long/256 | 1.93 µs | 2.40 µs | 0.80 |
| vlq.read/map/1200 | 1.20 µs | 1.06 µs | 1.14 |
| vlq.read/long/256 | 1.39 µs | 1.33 µs | 1.05 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds vlq` times them again.

## Licence

MIT or Apache-2.0, as the crate.
