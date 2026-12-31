# num_format

Port of [num-format](https://crates.io/crates/num-format) 0.4.4: whole numbers with separators between groups of digits

```
let env.deps.(num_format, num_format.(standard, indian))

let text := num_format.unsigned standard "," 1000000;    // 1,000,000
let text := num_format.unsigned indian "," 1000000;      // 10,00,000
let text := num_format.signed standard "." "-" (0 - 1000);  // -1.000
```

A separator or a sign of more than 8 bytes fails with `num_format.too_long`, as in the crate. The crate also has a table of locales and numbers of 128 bits, which the port does not.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| num_format.unsigned/standard/20 | 37.1 ns | 26.2 ns | 1.41 |
| num_format.unsigned/standard/7 | 21.5 ns | 15.9 ns | 1.35 |
| num_format.unsigned/indian/20 | 40.0 ns | 28.0 ns | 1.43 |
| num_format.signed/standard/19 | 36.4 ns | 25.6 ns | 1.42 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds num_format` times them again.

## Licence

MIT or Apache 2.0, as the crate.
