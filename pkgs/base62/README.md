# base62

Port of [base62](https://crates.io/crates/base62) 2.3.0: numbers of up to 64 bits with 62 letters

```
let env.deps.base62

let text := base62.encode 1337;  // LZ
let back := base62.decode (str.bytes (string.view text));
```

`encode_alternative` and `decode_alternative` put the small letters before the large ones. `decode` fails with `base62.malformed` or `base62.too_large`. The crate goes up to 128 bits, which the port does not.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| base62.encode/11 | 12.6 ns | 13.6 ns | 0.93 |
| base62.encode/6 | 12.4 ns | 13.4 ns | 0.93 |
| base62.decode/11 | 3.81 ns | 4.41 ns | 0.86 |
| base62.decode/6 | 2.91 ns | 2.88 ns | 1.01 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds base62` times them again.

## Licence

MIT, as the crate.
