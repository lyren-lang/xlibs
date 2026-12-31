# bech32

Port of [bech32](https://crates.io/crates/bech32) 0.12.0: Bech32 and Bech32m

```
let env.deps.bech32

let text := bech32.encode bech32.bech32m "bc" data;
let back := bech32.decode text;  // back.prefix and back.data
```

A wrong text, a prefix that is not allowed and more than 1023 characters all fail with `bech32.malformed`. As in the crate, `decode` takes either kind and does not say which. Segwit addresses, codes of your own and the search for the wrong character are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| bech32.encode_m/32 | 214 ns | 151 ns | 1.41 |
| bech32.encode_m/600 | 2.78 µs | 2.28 µs | 1.22 |
| bech32.decode_only/32 | 337 ns | 257 ns | 1.31 |
| bech32.decode_only/600 | 5.34 µs | 3.80 µs | 1.40 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds bech32` times them again.

## Licence

MIT, as the crate.
