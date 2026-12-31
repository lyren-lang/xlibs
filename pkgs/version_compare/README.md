# version_compare

Port of [version-compare](https://crates.io/crates/version-compare) 0.2.2: the order of version numbers

```
let env.deps.version_compare

version_compare.order "1.2.3" "1.10-beta"  // less
```

Text without a number fails with `version_compare.no_version`. As in the crate, a number and a word at the same place count as equal. The port is for ASCII: it takes all other characters as letters and does not know their case. The options of the crate and its operators are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| version_compare.order/1 | 59.1 ns | 21.6 ns | 2.73 |
| version_compare.order/2 | 182 ns | 56.4 ns | 3.24 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds version_compare` times them again.

## Licence

MIT, as the crate.
