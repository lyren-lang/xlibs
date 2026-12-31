# xtea

Port of [xtea](https://crates.io/crates/xtea) 0.1.0: the block cipher XTEA

```
let env.deps.xtea

let keys := xtea.keyed key[0..16];
xtea.encrypt_blocks keys[0..64] data;
xtea.decrypt_blocks keys[0..64] data
```

Each block of 8 bytes is changed by itself, so equal blocks stay equal. The words of a block have their lowest byte first, as in the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| xtea.encrypt/8 | 112 ns | 85.9 ns | 1.31 |
| xtea.encrypt/4096 | 13.8 µs | 14.8 µs | 0.93 |
| xtea.decrypt/4096 | 13.8 µs | 14.8 µs | 0.93 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds xtea` times them again.

## Licence

MIT or Apache-2.0, as the crate.
