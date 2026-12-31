# md5

Port of [md-5](https://crates.io/crates/md-5) 0.11.0: MD5 over bytes

```
let env.deps.md5

md5.hex_of (md5.md5 data)
```

Two inputs with the same MD5 are easy to make, so use it to find damage and not to stop anyone.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| md5.md5/64 | 150 ns | 173 ns | 0.87 |
| md5.md5/4096 | 4.99 µs | 5.93 µs | 0.84 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds md5` times them again.

## Licence

MIT or Apache-2.0, as the crate.
