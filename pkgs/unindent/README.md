# unindent

Port of [unindent](https://crates.io/crates/unindent) 0.2.5: the common indentation off a text of several lines

```
let env.deps.unindent

unindent.unindented "\n    one\n      two\n"
```

The first line stays as it is and does not count for the indentation, and an empty one goes, all as in the crate. `unindent.unindented_bytes` does the same with bytes.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| unindent.text/84 | 127 ns | 103 ns | 1.24 |
| unindent.text/2016 | 2.54 µs | 2.60 µs | 0.98 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds unindent` times them again.

## Licence

MIT or Apache-2.0, as the crate.
