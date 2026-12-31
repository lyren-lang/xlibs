# csv_core

Port of [csv-core](https://crates.io/crates/csv-core) 0.1.13: reading and writing comma-separated values

```
let env.deps.csv_core

let table := csv_core.read csv_core.reading (str.bytes "a,\"b,c\"\n");
csv_core.write csv_core.writing csv_core.necessary table
```

`table` has the bytes of all fields side by side, the end of each field and the number of fields up to the end of each record. The crate reads and writes in steps with buffers of the caller, the port takes and returns the whole. `QuoteStyle::NonNumeric` is left out.

The port follows the crate in two cases that may surprise. If the last line is a comment without a line break, one more record with an empty field follows, see [rust-csv#363](https://github.com/BurntSushi/rust-csv/issues/363). And if a byte other than a line break ends the records, a comment goes on until the end of the input.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| csv_core.read_only/plain/40 | 11.3 µs | 2.83 µs | 4.01 |
| csv_core.read_only/quoted/40 | 11.6 µs | 2.68 µs | 4.35 |
| csv_core.write/40 | 14.0 µs | 5.50 µs | 2.55 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds csv_core` times them again.

## Licence

Unlicense or MIT, as the crate.
