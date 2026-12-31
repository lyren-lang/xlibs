# twofish

Port of [twofish](https://crates.io/crates/twofish) 0.8.0: the block cipher Twofish

```
let env.deps.twofish

let cipher := twofish.keyed key;  // 16, 24 or 32 bytes
twofish.encrypt_blocks (vec.view cipher) data;
twofish.decrypt_blocks (vec.view cipher) data;
```

Any other size of the key fails with `twofish.bad_key`. Each block of 16 bytes stands for itself, as in the crate, so a mode such as CBC has to come on top.

The crate works out its boxes again for each byte and needs 100 bytes of memory for a key. The port keeps the four boxes of a key, which take 4 KiB. It looks up secret values in them, so the time may depend on the key and the data. The crate has smaller tables, but the same is true for it.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| twofish.keyed/16 | 2.16 µs | 1.41 µs | 1.53 |
| twofish.keyed/32 | 3.04 µs | 2.74 µs | 1.11 |
| twofish.encrypt/128/1024 | 194 µs | 4.59 µs | 42.47 |
| twofish.encrypt/256/1024 | 312 µs | 4.58 µs | 68.11 |
| twofish.decrypt/256/1024 | 318 µs | 4.55 µs | 69.94 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds twofish` times them again.

## Licence

MIT or Apache 2.0, as the crate.
