# content_inspector

Port of [content_inspector](https://crates.io/crates/content_inspector) 0.2.4: whether data is text or binary

```
let env.deps.content_inspector

let kind := content_inspector.inspect data;    // utf8, binary and so on
content_inspector.is_text kind;
content_inspector.name_of kind                 // "UTF-8"
```

Only the first 1024 bytes count, as in the crate.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| content_inspector.is_text/long/1500 | 12.2 ns | 22.6 ns | 0.54 |
| content_inspector.is_text/short/40 | 3.01 ns | 6.66 ns | 0.45 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds content_inspector` times them again.

## Licence

MIT or Apache-2.0, as the crate.
