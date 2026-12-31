# base32

Port of [base32](https://crates.io/crates/base32) 1.0.0: Base32 of RFC 4648 with and without padding, of Crockford, z-base-32 and Nix

```
let env.deps.base32

let text := base32.encode base32.rfc4648 (str.bytes "hello");  // NBSWY3DP
let data := base32.decode base32.rfc4648 "NBSWY3DP";
```

The encodings are `rfc4648`, `rfc4648_lower`, `rfc4648_hex` and `rfc4648_hex_lower`, each also with `_nopad` behind its name, and `crockford`, `z` and `nix`. `decode` fails with `invalid_symbol`, `noncanonical`, `invalid_length` or `invalid_padding`. The crate also says where the symbol is and which bits are left over. An encoding of your own is a record with the letters and the value of each character, where the crate has functions that build it.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| base32.encode/4096 | 6.74 µs | 2.62 µs | 2.57 |
| base32.encode/20 | 46.3 ns | 29.2 ns | 1.58 |
| base32.encode/nix/20 | 43.4 ns | 40.9 ns | 1.06 |
| base32.decode/6560 | 5.94 µs | 3.27 µs | 1.82 |
| base32.decode/32 | 50.6 ns | 23.3 ns | 2.16 |
| base32.decode/nix/32 | 47.4 ns | 28.3 ns | 1.67 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds base32` times them again.

## Licence

MIT or Apache 2.0, as the crate.
