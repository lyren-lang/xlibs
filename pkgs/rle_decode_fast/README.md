# rle_decode_fast

Port of [rle-decode-fast](https://crates.io/crates/rle-decode-fast) 1.0.3: repeating what stands in a buffer, for decoders of LZ77

```
let env.deps.rle_decode_fast

// data holds "ab"
rle_decode_fast.rle_decode 2 5 data    // "abababa"
```

A distance of 0 or beyond the start fails with `bad_distance`, where the crate panics.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rle_decode_fast.rle_decode/1/1000 | 86.4 ns | 41.6 ns | 2.07 |
| rle_decode_fast.rle_decode/3/1000 | 87.1 ns | 107 ns | 0.81 |
| rle_decode_fast.rle_decode/40/1000 | 69.8 ns | 45.3 ns | 1.54 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rle_decode_fast` times them again.

## Licence

MIT or Apache-2.0, as the crate.
