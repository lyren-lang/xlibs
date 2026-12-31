# permutation

Port of [permutation](https://crates.io/crates/permutation) 0.4.1: orders of a list as values of their own

```
let env.deps.permutation

let order := mut (permutation.sorted compare items);
permutation.apply order values
```

`sorted` keeps the order of equal items. `apply` and `apply_inverse` give `false` for a list of another length, and `composed` gives `none`, where the crate panics.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| permutation.words/1024 | 8.13 µs | 17.2 µs | 0.47 |
| permutation.sort/1024 | 8.13 µs | 17.2 µs | 0.47 |
| permutation.apply/gather/1024 | 2.75 µs | 3.94 µs | 0.70 |
| permutation.apply/scatter/1024 | 2.64 µs | 3.91 µs | 0.67 |
| permutation.compose/512 | 582 ns | 1.09 µs | 0.53 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds permutation` times them again.

## Licence

MIT or Apache-2.0, as the crate.
