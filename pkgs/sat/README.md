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

The answers have to be the same as those of the crate, and a comparison tests that the values fit all clauses. The values themselves may differ, since the port is a program of its own and not a translation. It learns from conflicts as [MiniSat](http://minisat.se) does and takes its settings from there and from batsat. It has no assumptions and no theories.

All of its memory is one `vec u32`. A program of Lyren has 256 MiB unless it is built with `--memory`, and `solve` fails with `oom` if that is not enough.

## Why there is no answer

```
let env.deps.(sat.proof, sat.refutation)

let given  := [2, 0, 2, 1, 1, 1, 3];  // a or b, not a, not b: the clauses, each with its size in front
let learnt := mut (vec.empty ());
refutation.refute 2 given[0..7] learnt               // as solve, and notes what it learns
proof.certificate 2 given[0..7] (vec.view learnt)    // some reasons, or none if they fail
```

`certificate` goes through the learnt clauses without trust in the solver. It gives those that are needed, each with the clauses that it follows from. `solve` itself does no more work than before.

`learnt` also says which clauses the solver forgets, so that the check can do without them, too. `refute` with the check took 1.9 to 2.4 times as long as `solve` on five formulas.

[proofs/sat_refutation.lyr](../../proofs/sat_refutation.lyr) checks these reasons once more with a proof that this is right. `just refute FILE` does so for a file in the format of DIMACS. It has room for small problems only: random ones with 80 variables and 440 clauses went through, and those with 90 and 480 did not.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| sat.solve/dense/150 | 1.56 ms | 1.19 ms | 1.31 |
| sat.solve/loose/2000 | 20.3 ms | 614 µs | 33.01 |
| sat.solve/pigeons/7 | 23.3 ms | 11.1 ms | 2.08 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2027-01-01.
<!-- /speed -->

`just speeds sat` times them again.

These are three formulas. Chance decides much of such a time, above all if there is an answer to find. On 37 others that had no part in the choice of the settings (random ones, pigeonholes, colourings, factors and circuits), timed next to the crate, all answers were the same. The mean speed was 0.95 for the 22 without a solution. It was 1.33 for the 15 with one, from 0.20 to 120.

## Licence

MIT, as the crate.
