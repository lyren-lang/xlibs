# fast_hilbert

Port of [fast_hilbert](https://crates.io/crates/fast_hilbert) 2.1.0: places on the Hilbert curve

```
let env.deps.fast_hilbert

let place := fast_hilbert.xy2h 8 3 5;
fast_hilbert.h2xy 8 place    // (3, 5)
```

The coordinates are `u32`. The other sizes and the checked functions of the crate are left out.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| fast_hilbert.xy2h/128 | 1.36 µs | 1.39 µs | 0.98 |
| fast_hilbert.xy2h_odd/128 | 564 ns | 585 ns | 0.96 |
| fast_hilbert.h2xy/128 | 1.56 µs | 1.73 µs | 0.90 |
| fast_hilbert.h2xy_odd/128 | 652 ns | 657 ns | 0.99 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds fast_hilbert` times them again.

## Licence

MIT, as the crate.
