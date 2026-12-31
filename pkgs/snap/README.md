# snap

Port of [snap](https://crates.io/crates/snap) 1.1.2: the raw format of Snappy

```
let env.deps.snap

let out := mut (vec.empty ());
snap.compress_into   out data;
snap.decompress_into out packed  // fails with snap.malformed
```

`compress_into` makes the same bytes as the crate. `snap.malformed` has the offset of the fault. The frame format is not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| snap.compress/echoes/16384 | 4.28 µs | 6.38 µs | 0.67 |
| snap.compress/noise/16384 | 1.80 µs | 1.21 µs | 1.48 |
| snap.decompress/echoes/16384 | 2.29 µs | 2.29 µs | 1.00 |
| snap.decompress/noise/16384 | 373 ns | 225 ns | 1.65 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds snap` times them again.

## Licence

BSD-3-Clause, as the crate.
