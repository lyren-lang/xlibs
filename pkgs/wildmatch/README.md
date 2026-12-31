# wildmatch

Port of [wildmatch](https://crates.io/crates/wildmatch) 2.7.0: `*` and `?` in UTF-8 text

```
let env.deps.wildmatch

wildmatch.matches "src/*.test.??" "src/a/b.test.ts"  // true
```

The crate prepares a pattern once, which is not part of its times. The port needs no preparation. Matching without regard to case and wildcards of your own are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| wildmatch.matches/path/47 | 40.7 ns | 28.7 ns | 1.42 |
| wildmatch.matches/line/420 | 415 ns | 248 ns | 1.67 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds wildmatch` times them again.

## Licence

MIT, as the crate.
