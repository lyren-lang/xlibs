# data_url

Port of [data-url](https://crates.io/crates/data-url) 0.3.2: the type and the bytes of `data:` URLs, by the rules of browsers

```
let env.deps.data_url

let url  := data_url.parse "data:text/plain;base64,SGVsbG8=#top";
let kind := data_url.mime_type url;  // text/plain
let body := data_url.decode url;     // Hello
let name := data_url.fragment url;   // some top
```

`parse` fails with `data_url.not_a_data_url` or `data_url.no_comma`, and `decode` with `data_url.invalid_base64`. The type comes as one text, where the crate also has its parts and parameters one by one. The crate can hand the bytes to a function piece by piece, which the port does not do.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| data_url.decode/base64/4096 | 3.94 µs | 1.92 µs | 2.05 |
| data_url.decode/marks/4096 | 2.63 µs | 2.55 µs | 1.03 |
| data_url.decode/plain/4096 | 2.10 µs | 476 ns | 4.41 |
| data_url.mime_type/24 | 331 ns | 159 ns | 2.08 |
| data_url.mime_type/quoted/27 | 348 ns | 212 ns | 1.64 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds data_url` times them again.

## Licence

MIT or Apache 2.0, as the crate.
