# ripemd

Port of [ripemd](https://crates.io/crates/ripemd) 0.2.0: RIPEMD-160 over bytes

```
let env.deps.ripemd

ripemd.hex_of (ripemd.ripemd160 data)
```

RIPEMD-128, RIPEMD-256 and RIPEMD-320 are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| ripemd.ripemd160/64 | 318 ns | 401 ns | 0.79 |
| ripemd.ripemd160/4096 | 10.5 µs | 13.2 µs | 0.80 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds ripemd` times them again.

## Licence

MIT or Apache-2.0, as the crate.
