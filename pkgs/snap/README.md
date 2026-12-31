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
| snap.compress/echoes/16384 | 4.88 µs | 7.14 µs | 0.68 |
| snap.compress/noise/16384 | 2.04 µs | 1.37 µs | 1.49 |
| snap.decompress/echoes/16384 | 2.64 µs | 2.46 µs | 1.07 |
| snap.decompress/noise/16384 | 401 ns | 280 ns | 1.43 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds snap` times them again.

## Licence

BSD-3-Clause, as the crate.
