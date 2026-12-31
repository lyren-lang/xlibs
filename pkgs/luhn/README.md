# luhn

Port of [luhn](https://crates.io/crates/luhn) 1.0.2: the check digit of card numbers and ISIN codes

```
let env.deps.luhn

luhn.valid "4111 1111 1111 1111";
luhn.checksum "US037833100"
```

`luhn.checksum` gives the digit in ASCII, as the crate does, and fails with `malformed` where the crate panics. The crate adds up in 8 bits and gives wrong digits, or panics in a debug build, for sums above 255, which takes at least 29 digits. The port does not.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| luhn.valid/16 | 21.5 ns | 10.1 ns | 2.12 |
| luhn.checksum/11 | 53.7 ns | 12.6 ns | 4.23 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds luhn` times them again.

## Licence

MIT, as the crate.
