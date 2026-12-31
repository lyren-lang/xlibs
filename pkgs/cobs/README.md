# cobs

Port of [cobs](https://crates.io/crates/cobs) 0.5.1: whole packets with the sentinel 0

```
let env.deps.cobs

let out := mut (vec.empty ());
cobs.encode_into out data;   // no closing zero
cobs.decode_into out packet  // fails with cobs.malformed
```

`cobs.malformed` has the offset at which the packet stops to be valid, where the crate says how much it had decoded. The encoder and decoder for single bytes are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| cobs.encode/sparse/4096 | 2.58 µs | 615 ns | 4.20 |
| cobs.decode/sparse/4096 | 3.40 µs | 385 ns | 8.84 |
| cobs.encode/dense/4096 | 2.89 µs | 1.89 µs | 1.53 |
| cobs.decode/dense/4096 | 3.29 µs | 2.11 µs | 1.56 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds cobs` times them again.

## Licence

MIT or Apache-2.0, as the crate.
