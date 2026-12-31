# xxhash

Port of [xxhash-rust](https://crates.io/crates/xxhash-rust) 0.8.21: `xxh32` and `xxh64` over bytes

```
let env.deps.xxhash

xxhash.xxh64 0 (str.bytes "abc")  // 4952883123889572249
```

XXH3 and the hashers that take their input in parts are not here.

`xxh32` of short inputs is behind because rustc turns the four lanes of the crate into vector instructions. Lyren cannot read bytes as lanes of 32 bits, so the port has to put its vectors together word by word. A long input is limited by the wait for each product, and there the port is ahead.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| xxhash.xxh32/64 | 3.13 ns | 4.85 ns | 0.65 |
| xxhash.xxh32/4096 | 597 ns | 455 ns | 1.31 |
| xxhash.xxh64/64 | 5.34 ns | 5.60 ns | 0.95 |
| xxhash.xxh64/4096 | 228 ns | 238 ns | 0.96 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds xxhash` times them again.

## Licence

BSL-1.0, as the crate.
