# geohash

Port of [geohash](https://crates.io/crates/geohash) 0.13.2: geohashes, the areas they name and their neighbours

```
let env.deps.geohash

geohash.encode 9 (place (x := 112.5584, y := 37.8324));
let (middle, wide, tall) := geohash.decode "ww8p1r4t8";
geohash.neighbor "ww8p1r4t8" geohash.north
```

`geohash.bounds` gives the whole area and `geohash.neighbors` all eight neighbours. Failures are `outside`, `bad_length`, `bad_letter` and `too_long`.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| geohash.encode/6 | 16.1 ns | 11.7 ns | 1.37 |
| geohash.encode/12 | 18.5 ns | 12.6 ns | 1.47 |
| geohash.decode/6 | 6.23 ns | 7.11 ns | 0.88 |
| geohash.decode/12 | 8.39 ns | 10.0 ns | 0.83 |
| geohash.neighbors/6 | 461 ns | 140 ns | 3.28 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds geohash` times them again.

## Licence

MIT or Apache-2.0, as the crate.
