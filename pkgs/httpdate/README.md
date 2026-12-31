# httpdate

Port of [httpdate](https://crates.io/crates/httpdate) 1.0.4: the dates of HTTP

```
let env.deps.httpdate

httpdate.format 784111777;                         // some "Sun, 06 Nov 1994 08:49:37 GMT"
httpdate.parse "Sun, 06 Nov 1994 08:49:37 GMT"    // some 784111777
```

A time is a number of seconds since 1970. From the year 10000 on `format` gives none, where the crate panics.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| httpdate.format/1 | 38.8 ns | 18.3 ns | 2.11 |
| httpdate.parse_only/fixed/1 | 27.4 ns | 12.2 ns | 2.25 |
| httpdate.parse_only/long/1 | 28.3 ns | 15.1 ns | 1.87 |
| httpdate.parse_only/old/1 | 28.4 ns | 11.9 ns | 2.37 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds httpdate` times them again.

## Licence

MIT or Apache-2.0, as the crate.
