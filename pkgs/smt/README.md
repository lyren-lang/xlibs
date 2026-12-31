# smt

Port of [rusmt](https://github.com/mizchi/idealis/tree/d8690fe2e47ef09913b6c0ef442cf2e0f7df1ff9/crates/rusmt) at `d8690fe`: whether a formula of SMT-LIB over truth values and linear integers can hold, and values for which it does

```
let env.deps.smt

let p := mut (smt.parse "(declare-const x Int)(assert (< 3 (* 2 x) 5))");
smt.trouble p   // none, or what is wrong with the text
smt.solve p     // fit values, none_fit or unknown reason
smt.name 0 p    // "x", the name of the first value
```

It takes `set-logic` with `QF_UF`, `QF_LIA` or `QF_IDL`, `declare-const`, `declare-fun` without arguments, `assert` and `check-sat`, with the operators that rusmt knows and the same messages for errors. `solve` does the same as `solve_cdcl` of the crate with `Limits { linear: true }`. A truth value is 1 or 0 in the values, in the order of the declarations.

It does not have the rest of rusmt: `push` and `pop`, the cache, the JSON protocol and the other solvers.

## Differences

- Integers have 64 bits here and any size in rusmt. If a sum or a product does not fit, the answer is `unknown "overflow"` and never a wrong one. Large constants lead to that, and so do many long equations.
- Both give up on some systems of long equations, but not on the same ones. Here that is `unknown "depth"`.
- `solve` fails with `oom` if the clauses that it learns need more memory than the program has.

A comparison tests that both say the same, and that the formula still holds with the values put into it. 2,100 more formulas with constants up to 2⁶⁶ gave no wrong answer.

## How it works

A [SAT solver](../sat) guesses which comparisons hold. Differences of two variables go to a graph without cycles below zero, after [Cotton and Maler](https://doi.org/10.1007/11814948_19). Longer sums go to a simplex tableau of integers with one divisor for each row, and to a search for whole numbers. Either gives the comparisons that cannot hold together back as a clause.

## Why there is no answer

`just refute FILE.smt2` proves in Lyren that a formula over truth values and differences of two variables has no solution, without trust in this solver. It has room for small problems only: five jobs on one machine with 120 cycles went through. The [README](../../README.md) of the repository says what it relies on.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| smt.solve/jobs/fit/12 | 591 µs | 111 µs | 5.33 |
| smt.solve/jobs/late/6 | 5.58 ms | 1.37 ms | 4.05 |
| smt.solve/bag/6 | 115 µs | 25.6 µs | 4.49 |
| smt.solve/small/3 | 69.3 µs | 14.3 µs | 4.85 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2027-01-01.
<!-- /speed -->

`just speeds smt` times them again.

## Licence

MIT, as the crate.
