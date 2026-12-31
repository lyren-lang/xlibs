# humansize

Port of [humansize](https://crates.io/crates/humansize) 2.1.3: sizes of files for people

```
let env.deps.humansize

humansize.format_size humansize.decimal_sizes 5128;    // "5.13 kB"
humansize.format_size humansize.binary_sizes 5128      // "5.01 KiB"
```

At most 18 decimal places come out.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| humansize.decimal/even/1 | 81.8 ns | 34.1 ns | 2.40 |
| humansize.decimal/1 | 60.7 ns | 43.8 ns | 1.39 |
| humansize.binary/1 | 63.9 ns | 44.8 ns | 1.43 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds humansize` times them again.

## Licence

MIT or Apache-2.0, as the crate.
