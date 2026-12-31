# oorandom

Port of [oorandom](https://crates.io/crates/oorandom) 11.1.5: small generators of random numbers with 32 and 64 bits

```
let env.deps.oorandom

let g := oorandom.made32 4 oorandom.usual_increment32;
let (n, g) := oorandom.next32 g;
let (roll, g) := oorandom.range32 1 7 g
```

Each function gives a number and the generator to go on with. `float32` gives an `f64` that has the value of the `f32` of the crate. No secret may depend on these numbers.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| oorandom.next32/64 | 52.2 ns | 61.1 ns | 0.86 |
| oorandom.next64/64 | 86.4 ns | 99.3 ns | 0.87 |
| oorandom.float64/64 | 90.7 ns | 102 ns | 0.89 |
| oorandom.range32/64 | 77.4 ns | 93.1 ns | 0.83 |
| oorandom.range64/64 | 119 ns | 135 ns | 0.88 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds oorandom` times them again.

## Licence

MIT, as the crate.
