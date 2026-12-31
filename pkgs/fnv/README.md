# fnv

Port of [fnv](https://crates.io/crates/fnv) 1.0.7: FNV-1a with 64 bits over bytes

```
let env.deps.fnv

let h := fnv.fnv1a (str.bytes "foobar");  // 9625390261332436968
fnv.with_key h more                       // go on with more bytes
```

The hash maps of the crate are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| fnv.fnv1a/16 | 5.22 ns | 5.05 ns | 1.03 |
| fnv.fnv1a/4096 | 4.02 µs | 4.03 µs | 1.00 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds fnv` times them again.

## Licence

MIT or Apache-2.0, as the crate.
