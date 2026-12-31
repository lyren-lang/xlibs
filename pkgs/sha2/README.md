# sha2

Port of [sha2](https://crates.io/crates/sha2) 0.11.3: SHA-256 over bytes

```
let env.deps.sha2

sha2.hex_of (sha2.sha256 data)
```

The crate uses the SHA-2 instructions of the processor. Lyren has no way to them, so this computes each round with ordinary ones and stays far behind. SHA-224, SHA-384 and SHA-512 are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| sha2.sha256/64 | 35.2 ns | 378 ns | 0.09 |
| sha2.sha256/4096 | 1.51 µs | 12.0 µs | 0.13 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds sha2` times them again.

## Licence

MIT or Apache-2.0, as the crate.
