# fletcher

Port of [fletcher](https://crates.io/crates/fletcher) 1.0.0: the checksums Fletcher-16, Fletcher-32 and Fletcher-64

```
let env.deps.fletcher

fletcher.fletcher16 0 data
```

The first number is the checksum of what came before, and 0 at the start. The crate takes `fletcher32` and `fletcher64` over numbers of 16 and 32 bits. Here they take bytes, the lowest one of a number first, with zeros for what the last number lacks.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| fletcher.fletcher16/64 | 16.5 ns | 14.8 ns | 1.11 |
| fletcher.fletcher16/4096 | 1.24 µs | 1.12 µs | 1.11 |
| fletcher.fletcher32/4096 | 605 ns | 677 ns | 0.89 |
| fletcher.fletcher64/4096 | 280 ns | 286 ns | 0.98 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds fletcher` times them again.

## Licence

MIT, as the crate.
