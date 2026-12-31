# polyline

Port of [polyline](https://crates.io/crates/polyline) 0.11.0: encoded polylines as Google Maps has them

```
let env.deps.polyline

polyline.encode 5 places;  // places holds place (x := longitude, y := latitude)
polyline.decode 5 "_p~iF~ps|U_ulLnnqC_mqNvxq`@"
```

The number is how many digits behind the point are kept, at most 9. A `polyline.problem` says what is wrong and where. As in the crate, a text may end before the last letter of a number.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| polyline.encode_near/100 | 607 ns | 680 ns | 0.89 |
| polyline.encode/100 | 856 ns | 1.03 µs | 0.83 |
| polyline.decode/100 | 726 ns | 856 ns | 0.85 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds polyline` times them again.

## Licence

MIT or Apache-2.0, as the crate.
