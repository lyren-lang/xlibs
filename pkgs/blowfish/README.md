# blowfish

Port of [blowfish](https://crates.io/crates/blowfish) 0.10.0: the block cipher Blowfish

```
let env.deps.blowfish

let cipher := blowfish.keyed key;  // fails with blowfish.bad_key
blowfish.encrypt_blocks cipher data;
```

Use it to read data that is encrypted with it already, and a newer cipher for all else. Blocks of 8 bytes are too small for much data under one key. `encrypt_blocks` treats each block on its own, so equal blocks look equal. A mode that hides this is up to the caller. The variant with the lowest byte first and the steps for bcrypt are not here. The time depends on key and data by way of the cache, as in the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| blowfish.keyed/16 | 22.4 µs | 28.2 µs | 0.80 |
| blowfish.encrypt/1024 | 2.94 µs | 3.63 µs | 0.81 |
| blowfish.decrypt/1024 | 2.92 µs | 3.63 µs | 0.80 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds blowfish` times them again.

## Licence

MIT or Apache-2.0, as the crate.
