# gcd

Port of [gcd](https://crates.io/crates/gcd) 2.3.0: the greatest common divisor

```
let env.deps.gcd

gcd.gcd 48 36;  // 12
gcd.gcd32 48 36
```

The crate has a way with shifts, which it takes by default, and one with divisions. Both give the same number. The port divides, as counting zeros takes several instructions in Lyren.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| gcd.gcd/1 | 44.2 ns | 50.4 ns | 0.88 |
| gcd.gcd32/1 | 21.0 ns | 24.6 ns | 0.86 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds gcd` times them again.

## Licence

MIT or Apache-2.0, as the crate.
