# roman

Port of [roman](https://crates.io/crates/roman) 0.2.2: Roman numerals from 1 to 3999

```
let env.deps.roman

roman.write 1984;
roman.read "MCMLXXXIV"
```

`roman.write_lower` and `roman.read_lower` do the same with small letters. Only the shortest numeral for a number is read.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| roman.write/1984 | 50.4 ns | 10.6 ns | 4.73 |
| roman.write/3888 | 64.1 ns | 13.4 ns | 4.77 |
| roman.read/1984 | 61.9 ns | 7.94 ns | 7.80 |
| roman.read/3888 | 81.8 ns | 13.1 ns | 6.24 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds roman` times them again.

## Licence

MIT, as the crate.
