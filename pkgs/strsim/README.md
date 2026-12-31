# strsim

Port of [strsim](https://crates.io/crates/strsim) 0.11.1: Hamming, Levenshtein, normalized Levenshtein, Jaro and Jaro-Winkler

```
let env.deps.strsim

strsim.levenshtein  "kitten" "sitting"  // 3
strsim.jaro_winkler "martha" "marhta"
```

`hamming` answers `none` for texts of different lengths. `levenshtein` works on 64 rows at a time, which is why it gains with the length. The generic functions, Damerau-Levenshtein and Sørensen-Dice are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| strsim.levenshtein/ascii/16 | 199 ns | 114 ns | 1.74 |
| strsim.jaro_winkler/ascii/16 | 186 ns | 204 ns | 0.91 |
| strsim.levenshtein/ascii/128 | 12.9 µs | 1.71 µs | 7.51 |
| strsim.jaro_winkler/ascii/128 | 8.02 µs | 5.23 µs | 1.53 |
| strsim.levenshtein/unicode/128 | 18.2 µs | 2.32 µs | 7.84 |
| strsim.jaro_winkler/unicode/128 | 13.6 µs | 5.70 µs | 2.39 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds strsim` times them again.

## Licence

MIT, as the crate.
