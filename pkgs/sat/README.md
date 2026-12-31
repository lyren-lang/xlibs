# sat

Port of [batsat](https://crates.io/crates/batsat) 0.6.0: whether clauses can all hold, and values for which they do

```
let env.deps.sat

let s      := mut (sat.create 2);
let either := [0, 2];
let not_   := [1, 3];
sat.add either[0..2] s;    // a or b
sat.add not_[0..2] s;      // not a or not b
sat.solve s                // some, with 1 for true and 0 for false, or none
```

`2 * v` says that the variable `v` is true, and `2 * v + 1` that it is false. More clauses can follow after an answer.

The answers have to be the same as those of the crate, and a comparison tests that the values fit all clauses. The values themselves may differ, since the port is a program of its own and not a translation. It learns from conflicts as [MiniSat](http://minisat.se) does and takes its settings from there and from batsat. It has no assumptions, no theories and no proofs.

All of its memory is one `vec u32`. A program of Lyren has 256 MiB unless it is built with `--memory`, and `solve` fails with `oom` if that is not enough.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| sat.solve/dense/150 | 1.47 ms | 1.95 ms | 0.76 |
| sat.solve/loose/2000 | 19.3 ms | 25.4 ms | 0.76 |
| sat.solve/pigeons/7 | 22.1 ms | 34.5 ms | 0.64 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2027-01-01.
<!-- /speed -->

`just speeds sat` times them again.

These are three formulas. Chance decides much of such a time, above all if there is an answer to find. On 37 others that had no part in the choice of the settings (random ones, pigeonholes, colourings, factors and circuits), timed next to the crate, all answers were the same. The mean speed was 0.95 for the 22 without a solution. It was 1.33 for the 15 with one, from 0.20 to 120.

## Licence

MIT, as the crate.
