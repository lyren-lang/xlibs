# heck

Port of [heck](https://crates.io/crates/heck) 0.5.0: all eight cases

```
let env.deps.heck

heck.snake       "XMLHttpRequest"    // "xml_http_request"
heck.upper_camel "xml http-request"  // "XmlHttpRequest"
```

`just tables` writes [kinds.lyr](kinds.lyr), which says what is a letter, from the data of Rust.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| heck.snake/ascii/28 | 387 ns | 271 ns | 1.43 |
| heck.upper_camel/ascii/32 | 418 ns | 259 ns | 1.61 |
| heck.title/ascii/31 | 401 ns | 260 ns | 1.54 |
| heck.snake/unicode/22 | 659 ns | 741 ns | 0.89 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds heck` times them again.

## Licence

MIT or Apache-2.0, as the crate.
