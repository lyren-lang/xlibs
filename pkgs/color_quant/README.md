# color_quant

Port of [color_quant](https://crates.io/crates/color_quant) 1.1.0: fewer colours for an image with the network NeuQuant

```
let env.deps.color_quant

let palette := color_quant.made 10 256 pixels;
color_quant.rgba (vec.view palette);
color_quant.index_of r g b a (vec.view palette)
```

The pixels have four bytes each. `made` fails with `bad_size` for a factor that is not from 1 to 30, or a number of colours that is not from 1 to 256.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| color_quant.colours/256/1024 | 412 µs | 368 µs | 1.12 |
| color_quant.colours/16/1024 | 23.7 µs | 33.3 µs | 0.71 |
| color_quant.indexes/256/1024 | 144 µs | 118 µs | 1.22 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds color_quant` times them again.

## Licence

MIT, as the crate.
