# sm3

Port of [sm3](https://crates.io/crates/sm3) 0.5.0: the digest SM3 of GB/T 32905

```
let env.deps.sm3

sm3.hex_of (sm3.sm3 data)
```

The input comes whole, not in parts.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| sm3.sm3/64 | 284 ns | 304 ns | 0.94 |
| sm3.sm3/4096 | 9.27 µs | 9.59 µs | 0.97 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds sm3` times them again.

## Licence

MIT or Apache-2.0, as the crate.
