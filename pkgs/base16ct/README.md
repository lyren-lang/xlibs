# base16ct

Port of [base16ct](https://crates.io/crates/base16ct) 1.0.0: Base16 without tables or branches on the data

```
let env.deps.base16ct

base16ct.encode_lower data;
base16ct.decode_mixed "00ffA0"
```

Decoding fails with `bad_length` or `bad_digit`. The crate also writes into memory of the caller, which the port does not.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| base16ct.encode_lower/32 | 14.2 ns | 22.6 ns | 0.63 |
| base16ct.encode_lower/4096 | 434 ns | 1.04 µs | 0.42 |
| base16ct.decode_lower/64 | 25.4 ns | 12.6 ns | 2.02 |
| base16ct.decode_lower/8192 | 1.44 µs | 807 ns | 1.79 |
| base16ct.decode_mixed/8192 | 2.02 µs | 805 ns | 2.51 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds base16ct` times them again.

## Licence

MIT or Apache-2.0, as the crate.
