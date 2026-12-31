# seahash

Port of [seahash](https://crates.io/crates/seahash) 4.1.0: `hash` and `hash_seeded` over bytes

```
let env.deps.seahash

seahash.hash (str.bytes "to be or not to be")  // 1988685042348123509
```

The hasher that takes its input in parts is not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| seahash.hash/16 | 2.11 ns | 2.61 ns | 0.81 |
| seahash.hash/4096 | 340 ns | 368 ns | 0.92 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds seahash` times them again.

## Licence

MIT, as the crate. The crate says so without a licence file, so the text here names its authors.
