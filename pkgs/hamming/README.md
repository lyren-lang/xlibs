# hamming

Port of [hamming](https://crates.io/crates/hamming) 0.1.3: how many bits are set or differ in bytes

```
let env.deps.hamming

hamming.weight data;
hamming.distance one other
```

`hamming.distance` fails with `unequal` for two lengths, where the crate panics. The bytes may lie at any address. The `distance_fast` of the crate, which wants both aligned alike, is not a function of its own here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| hamming.weight/64 | 5.46 ns | 5.26 ns | 1.04 |
| hamming.weight/4096 | 170 ns | 174 ns | 0.98 |
| hamming.distance/64 | 6.26 ns | 6.21 ns | 1.01 |
| hamming.distance/4096 | 218 ns | 219 ns | 1.00 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds hamming` times them again.

## Licence

MIT or Apache-2.0, as the crate.
