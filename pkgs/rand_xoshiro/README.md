# rand_xoshiro

Port of [rand_xoshiro](https://crates.io/crates/rand_xoshiro) 0.8.2: the generators xoshiro256++, xoshiro256** and xoshiro256+

```
let env.deps.rand_xoshiro

let g      := rand_xoshiro.seeded 7;
let (n, g) := rand_xoshiro.plus_plus g;
```

The same seed gives the same numbers as in the crate. A generator is a value, and each number comes with the generator to go on with. `jump` and `long_jump` make sequences that do not meet. The generators with 64, 128 and 512 bits are not here. No secret may depend on these numbers.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rand_xoshiro.plus_plus/1000 | 823 ns | 811 ns | 1.01 |
| rand_xoshiro.star_star/1000 | 894 ns | 889 ns | 1.01 |
| rand_xoshiro.plus/1000 | 807 ns | 779 ns | 1.04 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rand_xoshiro` times them again.

## Licence

MIT or Apache-2.0, as the crate.
