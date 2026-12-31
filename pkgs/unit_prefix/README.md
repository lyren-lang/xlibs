# unit_prefix

Port of [unit-prefix](https://crates.io/crates/unit-prefix) 0.5.2: numbers with a prefix such as kilo or kibi

```
let env.deps.unit_prefix

unit_prefix.decimal 8542.0;  // prefixed (kilo, 8.542)
unit_prefix.parse "7.5 MB"
```

The numbers are `f64`. `parse` fails with `malformed` for all errors of the crate.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| unit_prefix.decimal/2 | 1.06 ns | 3.98 ns | 0.27 |
| unit_prefix.binary/8 | 2.11 ns | 9.90 ns | 0.21 |
| unit_prefix.parse/6 | 12.4 ns | 19.1 ns | 0.65 |
| unit_prefix.parse/8 | 14.3 ns | 20.0 ns | 0.72 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds unit_prefix` times them again.

## Licence

MIT, as the crate.
