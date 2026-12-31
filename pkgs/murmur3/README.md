# murmur3

Port of [murmur3](https://crates.io/crates/murmur3) 0.6.1: `hash32` and `hash128` (x64) over bytes

```
let env.deps.murmur3

let sum    := murmur3.hash32 0 (str.bytes "Hello, world!");
let (a, b) := murmur3.hash128 0 (str.bytes "Hello, world!")
```

The input is a slice and not a reader. `hash128` gives the lower 64 bits first.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| murmur3.hash32/64 | 70.9 ns | 16.0 ns | 4.43 |
| murmur3.hash32/4096 | 4.04 µs | 1.47 µs | 2.74 |
| murmur3.hash128/64 | 21.2 ns | 9.51 ns | 2.23 |
| murmur3.hash128/4096 | 964 ns | 600 ns | 1.61 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds murmur3` times them again.

## Licence

MIT or Apache-2.0, as the crate.
