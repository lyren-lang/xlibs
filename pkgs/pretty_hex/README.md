# pretty_hex

Port of [pretty-hex](https://crates.io/crates/pretty-hex) 0.5.2: bytes as a table of hexadecimal digits

```
let env.deps.pretty_hex

let table := pretty_hex.pretty data;
let line  := pretty_hex.simple data;
```

`styled` takes a `style` with what the crate has in `HexConfig`: title, characters, width, groups, limit, first address and whether to skip lines of zeros.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| pretty_hex.pretty/1024 | 19.3 µs | 14.3 µs | 1.34 |
| pretty_hex.simple/1024 | 16.3 µs | 8.69 µs | 1.88 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds pretty_hex` times them again.

## Licence

MIT, as the crate.
