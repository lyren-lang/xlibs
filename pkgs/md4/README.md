# md4

Port of [md4](https://crates.io/crates/md4) 0.11.0: the digest MD4, for data that has it already

```
let env.deps.md4

md4.hex_of (md4.md4 data)
```

MD4 is broken. Take a digest of the family SHA-2 for anything new.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| md4.md4/64 | 93.8 ns | 111 ns | 0.84 |
| md4.md4/4096 | 3.30 µs | 3.97 µs | 0.83 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds md4` times them again.

## Licence

MIT or Apache-2.0, as the crate.
