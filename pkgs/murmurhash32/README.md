# murmurhash32

Port of [murmurhash32](https://crates.io/crates/murmurhash32) 0.4.0: MurmurHash2 and MurmurHash3 with 32 bits

```
let env.deps.murmurhash32

murmurhash32.murmurhash3 murmurhash32.usual_seed data;
murmurhash32.murmurhash2 77 data
```

The seed is the first argument. No secret may depend on these hashes.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| murmurhash32.murmurhash2/16 | 3.24 ns | 3.24 ns | 1.00 |
| murmurhash32.murmurhash2/4096 | 1.08 µs | 1.09 µs | 0.99 |
| murmurhash32.murmurhash3/16 | 4.24 ns | 3.87 ns | 1.10 |
| murmurhash32.murmurhash3/4096 | 1.38 µs | 1.39 µs | 1.00 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds murmurhash32` times them again.

## Licence

MIT, as the crate.
