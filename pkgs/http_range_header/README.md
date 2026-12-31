# http_range_header

Port of [http-range-header](https://crates.io/crates/http-range-header) 1.1.0: the ranges that the HTTP header Range asks for

```
let env.deps.http_range_header

let ranges := http_range_header.parse "bytes=0-499, -200" size;
```

`parse` also does what `validate` does in the crate. It fails with `malformed`, `rejected` or `unsatisfiable`, where the crate has more detail. A server should answer the last with status 416. The limit is 100 ranges, which the crate can change.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| http_range_header.parse_only/1 | 49.0 ns | 16.8 ns | 2.91 |
| http_range_header.parse_only/4 | 98.0 ns | 68.6 ns | 1.43 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds http_range_header` times them again.

## Licence

MIT, as the crate.
