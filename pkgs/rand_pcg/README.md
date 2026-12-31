# rand_pcg

Port of [rand_pcg](https://crates.io/crates/rand_pcg) 0.10.3: the generator PCG32

```
let env.deps.rand_pcg

let g      := rand_pcg.made 42 54;
let (n, g) := rand_pcg.next g;
```

A generator is a value, and each number comes with the generator to go on with. `advance` goes many numbers ahead in a few steps. The generators with 128 bits are not here. No secret may depend on these numbers.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rand_pcg.next/1000 | 782 ns | 921 ns | 0.85 |
| rand_pcg.advance/1 | 58.6 ns | 46.2 ns | 1.27 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rand_pcg` times them again.

## Licence

MIT or Apache-2.0, as the crate.
