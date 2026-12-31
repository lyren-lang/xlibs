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
| snap.compress/echoes/16384 | 4.27 µs | 5.94 µs | 0.72 |
| snap.compress/noise/16384 | 1.75 µs | 1.20 µs | 1.46 |
| snap.decompress/echoes/16384 | 2.28 µs | 2.21 µs | 1.03 |
| snap.decompress/noise/16384 | 346 ns | 222 ns | 1.56 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds snap` times them again.

## Licence

BSD-3-Clause, as the crate.
