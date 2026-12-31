# ascii85

Port of [ascii85](https://crates.io/crates/ascii85) 0.2.1: Ascii85 between `<~` and `~>`

```
let env.deps.ascii85

ascii85.encode data;
ascii85.decode "<~87cURDZ~>"
```

`ascii85.decode` fails with `malformed` where the crate gives an error. That includes every `z`, which stands for four zeros elsewhere: the crate reads it and then turns it down.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| ascii85.encode/32 | 38.2 ns | 45.7 ns | 0.84 |
| ascii85.encode/4096 | 3.08 µs | 2.67 µs | 1.15 |
| ascii85.decode/44 | 94.3 ns | 33.8 ns | 2.79 |
| ascii85.decode/5124 | 6.47 µs | 2.37 µs | 2.73 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds ascii85` times them again.

## Licence

MIT or Apache-2.0, as the crate.
