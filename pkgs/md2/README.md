# md2

Port of [md2](https://crates.io/crates/md2) 0.11.0: the digest MD2, for data that has it already

```
let env.deps.md2

md2.hex_of (md2.md2 data)
```

MD2 is broken. Take a digest of the family SHA-2 for anything new.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| md2.md2/16 | 4.60 µs | 5.26 µs | 0.88 |
| md2.md2/1024 | 101 µs | 116 µs | 0.87 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds md2` times them again.

## Licence

MIT or Apache-2.0, as the crate.
