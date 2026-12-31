# shell_escape

Port of [shell-escape](https://crates.io/crates/shell-escape) 0.1.5: arguments as a shell takes them back

```
let env.deps.shell_escape

shell_escape.unix "it's here";  // 'it'\''s here'
shell_escape.windows "a b"  // "a b" with its quotes
```

The crate chooses by the system it runs on. Here the name of the function does.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| shell_escape.unix/plain/1 | 35.4 ns | 27.8 ns | 1.27 |
| shell_escape.unix/quoted/1 | 84.2 ns | 41.4 ns | 2.03 |
| shell_escape.windows/1 | 109 ns | 56.1 ns | 1.94 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds shell_escape` times them again.

## Licence

MIT or Apache-2.0, as the crate.
