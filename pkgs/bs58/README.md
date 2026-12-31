# bs58

Port of [bs58](https://crates.io/crates/bs58) 0.5.1: the Bitcoin alphabet without a checksum

```
let env.deps.bs58

bs58.encode (str.bytes "Hello World!")  // "2NEpo7TZRRrLZSi2U"
bs58.decode "2NEpo7TZRRrLZSi2U"         // fails with bs58.stray
```

`bs58.stray` has the offset of the character that is no digit.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| bs58.encode/32 | 1.32 µs | 260 ns | 5.10 |
| bs58.encode/256 | 84.0 µs | 8.06 µs | 10.42 |
| bs58.decode/44 | 611 ns | 261 ns | 2.34 |
| bs58.decode/350 | 46.8 µs | 7.01 µs | 6.67 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds bs58` times them again.

## Licence

MIT or Apache-2.0, as the crate.
