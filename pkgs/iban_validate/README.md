# iban_validate

Port of [iban_validate](https://crates.io/crates/iban_validate) 5.0.1: international bank account numbers

```
let env.deps.iban_validate

iban_validate.parse "DE44 5001 0517 5407 3249 31";         // some "DE44500105175407324931"
iban_validate.bank_identifier "DE44500105175407324931"    // some "50010517"
```

`parse_base` allows any two letters as the country. `grouped` puts the spaces back in. `none` stands for all errors.

The port has the rules of the registry that come with the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| iban_validate.parse/1 | 135 ns | 64.1 ns | 2.11 |
| iban_validate.parse/paper/1 | 139 ns | 85.3 ns | 1.64 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds iban_validate` times them again.

## Licence

MIT or Apache-2.0, as the crate.
