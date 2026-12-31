# gray_codes

Port of [gray-codes](https://crates.io/crates/gray-codes) 0.1.1: codes in which neighbours differ in one bit

```
let env.deps.gray_codes

gray_codes.of_index 5;      // 7
gray_codes.to_index 7;      // 5
gray_codes.next_code 3 2;   // some 6
gray_codes.changes 3        // the insertions and removals that lead through all sets
```

The functions replace the iterators of the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| gray_codes.of_index/128 | 78.4 ns | 80.9 ns | 0.97 |
| gray_codes.to_index/128 | 99.2 ns | 105 ns | 0.94 |
| gray_codes.next_64/128 | 112 ns | 119 ns | 0.94 |
| gray_codes.changes/1023 | 3.98 µs | 4.24 µs | 0.94 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds gray_codes` times them again.

## Licence

MIT or Apache-2.0, as the crate.
