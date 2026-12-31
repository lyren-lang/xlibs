# fast_glob

Port of [fast-glob](https://crates.io/crates/fast-glob) 1.1.2: paths that fit a pattern

```
let env.deps.fast_glob

fast_glob.glob_match "src/**/*.{js,ts}" "src/a/b.ts"    // true
```

`glob_match_bytes` takes bytes. `valid` tells whether all brackets of a pattern close, but not what is wrong with it.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| fast_glob.glob_match/stars/1 | 85.6 ns | 122 ns | 0.70 |
| fast_glob.glob_match/braces/1 | 243 ns | 316 ns | 0.77 |
| fast_glob.glob_match/plain/1 | 45.7 ns | 45.3 ns | 1.01 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds fast_glob` times them again.

## Licence

MIT, as the crate, which goes back to glob-match by Devon Govett.
