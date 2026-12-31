# natord

Port of [natord](https://crates.io/crates/natord) 1.0.9: the order of names with numbers in them

```
let env.deps.natord

natord.order "part 9" "part 10"  // less
```

The order without regard to case is not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| natord.order/names/22 | 45.1 ns | 45.1 ns | 1.00 |
| natord.order/numbers/24 | 23.7 ns | 28.9 ns | 0.82 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds natord` times them again.

## Licence

MIT, as the crate.
