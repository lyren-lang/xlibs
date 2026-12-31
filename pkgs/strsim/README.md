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
| strsim.levenshtein/ascii/16 | 215 ns | 125 ns | 1.71 |
| strsim.jaro_winkler/ascii/16 | 205 ns | 216 ns | 0.95 |
| strsim.levenshtein/ascii/128 | 13.8 µs | 1.84 µs | 7.47 |
| strsim.jaro_winkler/ascii/128 | 8.78 µs | 5.60 µs | 1.57 |
| strsim.levenshtein/unicode/128 | 19.4 µs | 2.54 µs | 7.63 |
| strsim.jaro_winkler/unicode/128 | 14.6 µs | 6.06 µs | 2.41 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds strsim` times them again.

## Licence

MIT, as the crate.
