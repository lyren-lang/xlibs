# ulid

Port of [ulid](https://crates.io/crates/ulid) 3.0.0: texts and parts of ULIDs

```
let env.deps.ulid

let id := ulid.from_parts milliseconds high low;
ulid.encode id
ulid.decode "01ARZ3NDEKTSV4RRFFQ69G5FAV"  // fails with ulid.malformed
```

There is no clock and no random source: the caller brings both. A ULID is two `u64`, the higher bits first.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| ulid.encode/16 | 17.6 ns | 15.0 ns | 1.18 |
| ulid.decode/26 | 7.19 ns | 8.03 ns | 0.90 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds ulid` times them again.

## Licence

MIT, as the crate.
