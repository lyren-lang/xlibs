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
| shlex.split/plain/41 | 259 ns | 131 ns | 1.97 |
| shlex.split/quoted/42 | 216 ns | 183 ns | 1.18 |
| shlex.quote/plain/24 | 53.5 ns | 28.6 ns | 1.87 |
| shlex.quote/quoted/24 | 103 ns | 108 ns | 0.95 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds shlex` times them again.

## Licence

MIT or Apache-2.0, as the crate.
