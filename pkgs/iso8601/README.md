# iso8601

Port of [iso8601](https://crates.io/crates/iso8601) 0.6.6: dates, times and durations of ISO 8601

```
let env.deps.iso8601

match iso8601.read_datetime "2015-06-26T16:43:23.123+02:00" with
  | some both -> iso8601.write_datetime both out
  | none      -> ()
```

`read_date`, `read_time`, `read_datetime` and `read_duration` give `none` where the crate gives an error with a text. As in the crate, they leave out what follows a valid front, and a day may be one that its month does not have. `iso8601.length` turns a duration into seconds and nanoseconds, with 365 days for a year and 30 for a month.

The parts of the crate for chrono and serde are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| iso8601.parse/29 | 62.7 ns | 17.0 ns | 3.68 |
| iso8601.parse/20 | 54.7 ns | 12.9 ns | 4.22 |
| iso8601.both/29 | 281 ns | 147 ns | 1.92 |
| iso8601.parse_span/20 | 41.5 ns | 18.9 ns | 2.20 |
| iso8601.span/20 | 184 ns | 111 ns | 1.65 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds iso8601` times them again.

## Licence

MIT, as the crate.
