# ralloy

Port of [ralloy](https://github.com/mizchi/idealis/tree/2a0d17f8f624f8ccb9edbab6db85a85043dccba6/crates/ralloy) at `2a0d17f`: whether a model in the language of Alloy has an instance within its scopes, or a counterexample to what it asserts

```
let env.deps.ralloy

let m := mut (ralloy.parse "sig A { next: lone A } run { some next } for 2");
ralloy.trouble m     // none, or what is wrong with the model
ralloy.commands m    // 1
ralloy.label 0 m     // "command-0", or the name in front of the command
match ralloy.analyze 0 m with
  | ralloy.instance c -> ralloy.shown m c   // "A: A$1\nnext: A$1->A$1\n"
  | ralloy.counterexample c -> ralloy.shown m c
  | ralloy.no_instance -> "there is none"
  | ralloy.no_counterexample -> "it holds"
```

`parse` does what `Model::parse` does and has the same messages for errors. It knows signatures with their multiplicities, parents, fields and facts, enums, facts, predicates, functions, assertions, `run` and `check` with scopes and `expect`, and all formulas and expressions of Alloy without time: quantifiers, comprehensions, `let`, `sum`, closures, integers with a width and the built-in module `util/boolean`. `analyze` does the same as `Model::analyze`, but has no limit on its work, so it never gives up. `scope`, `bits` and `expects` say what the crate has in `Command`.

## What is not here

A model that needs one of these is refused with a message that starts with `Unsupported`, and never read in another way. The crate takes them.

- Time: `var` signatures and fields, `always`, `eventually`, `after`, `until` and the others, `'`, and scopes for steps
- Modules other than `util/boolean`, such as `util/ordering`, and `pred/totalOrder`
- `first`, `last`, `next`, `prev` and the other names for the order of an enum, and a field with one of these names in a model with an enum
- Fields of the same name in several signatures, and field ranges that name each other
- Subset signatures of several parents
- Quantifiers over relations, and `run` of a predicate with a `set`, `lone` or `some` parameter
- `div` and `rem`
- Scopes as ranges and with increments
- Joins over more than five columns in total, and comprehensions with more than five variables

It also does not have the rest of ralloy: `parse_with_modules`, `check_instance`, the outline, the linter, the JSON protocol, the other solvers and the program for the command line.

## Differences

- An instance can be another one than that of the crate, since a model often has many.
- A message can differ if a model has several faults, as the passes do not find them in the same order.
- `analyze` fails with `oom` if a search needs more memory than the program has.

A comparison tests that both say the same about random models and about damaged ones, and gives the instances of this port to `check_instance` of the crate. Of the 181 models in the tests of ralloy this port takes 143 and agrees on all of them. The other 38 need something from the list above, 25 of them time.

## How it works

Each field becomes a table of the tuples that it may have, with a gate for each. Joins, closures and quantifiers combine these gates in a circuit that shares equal parts, and a [SAT solver](../sat) looks for values. Atoms of a signature can stand for each other. If the solver does not find an answer soon, the circuit gets conditions that put them into an order, which leaves it fewer cases.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| ralloy.commands/long/15 | 689 µs | 180 µs | 3.82 |
| ralloy.analyze/folders/4 | 55.3 ms | 29.6 ms | 1.87 |
| ralloy.analyze/ring/5 | 10.4 ms | 2.59 ms | 4.02 |
| ralloy.analyze/random/3 | 423 µs | 45.8 µs | 9.24 |

x86_64, rustc 1.100.1, Lyren 1c2cdd68, 2027-01-01.
<!-- /speed -->

`just speeds ralloy` times them again.

## Licence

MIT, as the crate. [NOTICE](NOTICE) says which sources the crate follows.
