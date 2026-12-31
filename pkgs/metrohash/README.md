# metrohash

Port of [metrohash](https://crates.io/crates/metrohash) 1.0.7: MetroHash of 64 and of 128 bits

```
let env.deps.metrohash

metrohash.hash64 0 data;
let (a, b) := metrohash.hash128 0 data
```

The first number is the seed. Data goes in as a whole, where the crate also takes it in parts.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| metrohash.hash64/8 | 3.12 ns | 3.11 ns | 1.00 |
| metrohash.hash64/63 | 12.3 ns | 12.0 ns | 1.02 |
| metrohash.hash64/4096 | 197 ns | 196 ns | 1.00 |
| metrohash.hash128/63 | 17.4 ns | 17.4 ns | 1.00 |
| metrohash.hash128/4096 | 193 ns | 188 ns | 1.02 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds metrohash` times them again.

## Licence

MIT, as the crate.
