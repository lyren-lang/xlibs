# cityhash

Port of [cityhash-rs](https://crates.io/crates/cityhash-rs) 1.0.1: CityHash with 128 bits in the versions 1.0.2, 1.0.3 and 1.1.0

```
let env.deps.cityhash

let (high, low) := cityhash.hash_110 data;
```

`hash_102`, `hash_103` and `hash_110` give different numbers for the same bytes. ClickHouse uses `hash_102`. The crate also has versions that use the instructions for CRC, which Lyren does not have.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| cityhash.hash_102/4096 | 158 ns | 179 ns | 0.88 |
| cityhash.hash_103/4096 | 166 ns | 193 ns | 0.86 |
| cityhash.hash_110/4096 | 168 ns | 197 ns | 0.85 |
| cityhash.hash_110/64 | 6.91 ns | 7.62 ns | 0.91 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds cityhash` times them again.

## Licence

MIT or Apache 2.0, as the crate.
