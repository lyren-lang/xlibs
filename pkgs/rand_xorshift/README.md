# rand_xorshift

Port of [rand_xorshift](https://crates.io/crates/rand_xorshift) 0.5.0: the generator Xorshift with 128 bits

```
let env.deps.rand_xorshift

let g      := rand_xorshift.of_state 1 2 3 4;
let (n, g) := rand_xorshift.next g;
```

The four numbers are the seed of the crate, four bytes each with the lowest first. A generator is a value, and each number comes with the generator to go on with. No secret may depend on these numbers.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rand_xorshift.next/1000 | 988 ns | 1.02 µs | 0.96 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rand_xorshift` times them again.

## Licence

MIT or Apache-2.0, as the crate.
