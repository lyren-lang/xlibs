# salsa20

Port of [salsa20](https://crates.io/crates/salsa20) 0.11.0: Salsa20 with 20 rounds from the start of the stream

```
let env.deps.salsa20

salsa20.apply_into out key[0..32] nonce[0..8] data
```

The cipher hides data but does not show whether someone changed it. It computes four blocks at a time. XSalsa20, fewer rounds and places inside the stream are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| salsa20.apply/64 | 69.5 ns | 82.2 ns | 0.85 |
| salsa20.apply/4096 | 3.84 µs | 3.44 µs | 1.12 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds salsa20` times them again.

## Licence

MIT or Apache-2.0, as the crate.
