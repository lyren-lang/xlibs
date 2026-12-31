# xxhash

Port of [xxhash-rust](https://crates.io/crates/xxhash-rust) 0.8.21: `xxh32` and `xxh64` over bytes

```
let env.deps.xxhash

xxhash.xxh64 0 (str.bytes "abc")  // 4952883123889572249
```

XXH3 and the hashers that take their input in parts are not here.

`xxh32` of short inputs is behind because rustc turns the four lanes of the crate into vector instructions. Lyren cannot read bytes as lanes of 32 bits, so the port multiplies one lane at a time. A long input is limited by the wait for each product, and there the port is ahead.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| xxhash.xxh32/64 | 3.40 ns | 6.67 ns | 0.51 |
| xxhash.xxh32/4096 | 684 ns | 514 ns | 1.33 |
| xxhash.xxh64/64 | 5.76 ns | 5.98 ns | 0.96 |
| xxhash.xxh64/4096 | 260 ns | 259 ns | 1.00 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds xxhash` times them again.

## Licence

BSL-1.0, as the crate.
