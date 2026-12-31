# siphash

Port of [siphasher](https://crates.io/crates/siphasher) 1.0.6: `sip13` and `sip24` with 64 bits over bytes

```
let env.deps.siphash

siphash.sip24 key0 key1 data
```

Hashes with 128 bits and the hashers that take their input in parts are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| siphash.sip13/64 | 13.7 ns | 16.3 ns | 0.85 |
| siphash.sip13/4096 | 903 ns | 769 ns | 1.17 |
| siphash.sip24/64 | 27.8 ns | 28.4 ns | 0.98 |
| siphash.sip24/4096 | 1.69 µs | 1.30 µs | 1.30 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds siphash` times them again.

## Licence

MIT or Apache-2.0, as the crate.
