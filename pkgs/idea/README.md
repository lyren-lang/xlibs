# idea

Port of [idea](https://crates.io/crates/idea) 0.6.0: the block cipher IDEA, for data that has it already

```
let env.deps.idea

let keys := idea.ahead key[0..16];
idea.turn_blocks keys[0..52] data;
let back := idea.back key[0..16];
idea.turn_blocks back[0..52] data
```

Each block of 8 bytes is changed by itself, so equal blocks stay equal. The keys tell the direction.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| idea.encrypt/8 | 69.1 ns | 60.4 ns | 1.14 |
| idea.encrypt/4096 | 28.4 µs | 28.8 µs | 0.99 |
| idea.decrypt/4096 | 28.5 µs | 28.8 µs | 0.99 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds idea` times them again.

## Licence

MIT or Apache-2.0, as the crate.
