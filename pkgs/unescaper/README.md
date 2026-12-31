# unescaper

Port of [unescaper](https://crates.io/crates/unescaper) 0.2.0: texts with escapes behind a backslash

```
let env.deps.unescaper

unescaper.unescape text  // fails with unescaper.malformed
```

It knows `\n` and its like, `\u65e5`, `\u{1f600}`, `\xe9` and `\101`. The crate says where a wrong escape stands and why it is wrong, which the port does not. `unescape_lossy` is not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| unescaper.unescape/plain/200 | 552 ns | 21.1 ns | 26.14 |
| unescaper.unescape/escapes/200 | 438 ns | 190 ns | 2.30 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds unescaper` times them again.

## Licence

MIT, one of the two licences of the crate.
