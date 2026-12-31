# y4m

Port of [y4m](https://crates.io/crates/y4m) 0.8.0: uncompressed video in YUV4MPEG2

```
let env.deps.y4m

let video := y4m.open data;
let first := y4m.next_frame video video.frames;
let next  := y4m.next_frame video first.rest;
```

The port reads from bytes in memory, and the planes of a frame are parts of them, while the crate copies each frame out of a reader. `y4m.write_header` and `y4m.write_frame` write a video. Frames of more than a gibibyte fail with `too_large`, which is the limit that the crate starts with.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| y4m.open/64 | 255 ns | 138 ns | 1.85 |
| y4m.frames/24664 | 681 ns | 182 ns | 3.72 |
| y4m.write/24664 | 2.09 µs | 1.04 µs | 2.01 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds y4m` times them again.

## Licence

MIT, as the crate.
