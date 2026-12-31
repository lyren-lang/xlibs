# zorder

Port of [zorder](https://crates.io/crates/zorder) 0.2.2: places on the Z-order curve

```
let env.deps.zorder

zorder.index2 3 5;        // 39
zorder.coordinates2 39    // (3, 5)
```

There are functions for two, three and four dimensions whose places fit in 64 bits. The wider ones of the crate and its way with the instructions of BMI2 are left out.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| zorder.index2/128 | 200 ns | 216 ns | 0.93 |
| zorder.index3/128 | 235 ns | 286 ns | 0.82 |
| zorder.index4/128 | 375 ns | 358 ns | 1.05 |
| zorder.coordinates2/128 | 209 ns | 233 ns | 0.90 |
| zorder.coordinates3/128 | 258 ns | 284 ns | 0.91 |
| zorder.coordinates4/128 | 369 ns | 369 ns | 1.00 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds zorder` times them again.

## Licence

MIT or Apache-2.0, as the crate.
