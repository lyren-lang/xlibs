# shlex

Port of [shlex](https://crates.io/crates/shlex) 2.0.1: `split`, `quote` and `join` of UTF-8 text

```
let env.deps.shlex

shlex.split "a 'b c' d\\ e"  // fails with shlex.unclosed
shlex.quote "it's"          // fails with shlex.nul
```

The failures have the offset of the fault. Texts that are not UTF-8 are not covered.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| shlex.split/plain/41 | 212 ns | 117 ns | 1.80 |
| shlex.split/quoted/42 | 182 ns | 156 ns | 1.17 |
| shlex.quote/plain/24 | 40.7 ns | 24.9 ns | 1.63 |
| shlex.quote/quoted/24 | 83.3 ns | 90.9 ns | 0.92 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds shlex` times them again.

## Licence

MIT or Apache-2.0, as the crate.
