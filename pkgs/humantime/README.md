# humantime

Port of [humantime](https://crates.io/crates/humantime) 2.4.0: durations as people write them

```
let env.deps.humantime

let all := humantime.parse_duration "1h 30m";  // fails with humantime.malformed
humantime.format_duration all
```

The crate says where a wrong text goes wrong, which the port does not. Dates of RFC 3339 are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| humantime.parse_only/1 | 70.1 ns | 80.3 ns | 0.87 |
| humantime.parse_only/2 | 12.3 ns | 14.8 ns | 0.83 |
| humantime.format/1 | 236 ns | 108 ns | 2.18 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds humantime` times them again.

## Licence

MIT or Apache-2.0, as the crate.
