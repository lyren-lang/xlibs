# qoi

Port of [qoi](https://crates.io/crates/qoi) 0.4.1: pictures in the format QOI

```
let env.deps.qoi

qoi.encode width height pixels;    // some data
qoi.decode data                    // some image
```

Pixels have 3 or 4 bytes. `encode` always writes sRGB as the colour space, `decode` gives the one of the file as `linear`. Decoding into another number of channels and streams are left out.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| qoi.encode/rgb/4096 | 7.93 µs | 10.9 µs | 0.72 |
| qoi.encode/rgba/4096 | 8.67 µs | 12.9 µs | 0.67 |
| qoi.decode/rgb/4096 | 6.14 µs | 6.82 µs | 0.90 |
| qoi.decode/rgba/4096 | 6.42 µs | 7.48 µs | 0.86 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds qoi` times them again.

## Licence

MIT or Apache-2.0, as the crate.
