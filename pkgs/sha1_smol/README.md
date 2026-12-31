# sha1_smol

Port of [sha1_smol](https://crates.io/crates/sha1_smol) 1.0.1: the digest SHA-1, for data that has it already

```
let env.deps.sha1_smol

sha1_smol.hex_of (sha1_smol.sha1 data)
```

Two inputs with one digest can be made for SHA-1. Take a digest of the family SHA-2 for anything new. The input comes whole, not in parts.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| sha1_smol.sha1/64 | 121 ns | 146 ns | 0.83 |
| sha1_smol.sha1/4096 | 3.80 µs | 4.57 µs | 0.83 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds sha1_smol` times them again.

## Licence

BSD-3-Clause, as the crate.
