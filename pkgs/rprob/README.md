# rprob

Port of [rprob](https://github.com/mizchi/idealis/tree/2a0d17f8f624f8ccb9edbab6db85a85043dccba6/crates/rprob) at `2a0d17f`: explores all states of a model in the language of Idealis that can be reached, and says which of its properties hold

```
let env.deps.rprob

let m := mut (rprob.parse """
  model Door {
    entity Person
    var inside: set Person
    init { no inside }
    behavior enter(p: Person) { guard { p not in inside } update { inside = inside + p } }
    invariant Alone { lone inside }
    scope Person = 2, steps = 2
  }
  """);
rprob.trouble m                       // none, or what is wrong with the model
let s := mut (rprob.analyze m 1000);  // looks at no more than 1000 configurations and states
rprob.missing s                       // false
rprob.report m s
// Scope: Holds
// Declarations: Holds
// Alone: Violated { depth: 2 }
// action enter: Some(true)
```

`analyze` does what `analyze` of the crate does and counts states the same way, so both give up at the same one. `report` has a line for each finding. `scope`, `declared`, `check`, `transition` and `enabled` give them as values, with the fewest steps that lead to a violation or to what was to be reached.

It reads entities, enums, sums of them, `Bool`, `Int` and `Nat` with their scopes, `const`, `rel` and `var` with one or two columns and all multiplicities, facts, `init`, behaviors with guards, `let` and updates of whole relations or single keys, `derive`, invariants, `reachable`, `deadlock`, transitions with `before` and `after`, and configurations. In expressions it has the operations on sets, products, joins, `++`, closures, `reachableFrom`, `keys`, `values`, `select`, `map`, `sum`, `max`, `min`, `choose`, `if` and arithmetic.

## What is not here

A model that needs one of these has a `trouble`, and is never read in another way. The crate takes them.

- `data` and `variant`, sequences, and entities of numbers
- `always reachable`, and results of behaviors with `->` and `expect`
- `includes`, ordered enums and `unchecked`
- A member with the same name in two enums
- An integer where the port cannot tell that it is exactly one
- More than 62 atoms, where the integers of the scope count too. In the crate only the others count.
- Scopes in a `config`

It also does not have the rest of rprob: the temporal questions, witnesses and traces, a limit on the steps, and the program for the command line.

## Differences

The port takes some models that the crate refuses, and gives the answer that follows from the meaning of the rest.

- A `const` that no fact pins. The port tries all its values.
- Relations to `Int` or `Nat` with `set` or `some`, and a scope of `Int` without a number for `Nat`
- `r ++ k -> e` where `e` may be empty
- A single integer or a `choose` that no condition guards, if no state reads it while it is missing. If one does, `missing` is true and nothing else counts.
- Parameters of a `derive` are not tested for their types, nor is a `derive` that nothing uses, nor what a `config` says about things that do not count

The limit on the states also counts what is tried for the first states, but not in the same order as in the crate. So of a model without any first state one can say `Empty` where the other gives up with `Unknown`. This was so for 2 of 22,000 random models.

Messages for errors are not those of the crate.

A comparison tests that both say the same about random models and about damaged ones. Of the models in the repository of Idealis the crate takes 262 and this port 174 of those, and it agrees with the crate on all of them, also with limits of 7, 60 and 400 states. Of the other 88, 43 need `data` and 21 sequences.

## How it works

Sets are bits in the words of a state. A behavior becomes one step for each choice of its parameters, with its condition and what it does to the words, and what is known before the search is worked out then. Most conditions are a test of one word. Steps that each turn one bit, if it is not turned yet, are taken from the bits that are left, as in the crate.

What the relations that do not change decide alone is computed once for each choice of them, and steps that this rules out are not tried in any state. Parts that several properties or steps ask for are found once and computed once for each state. A closure is computed for all its rows together where they fit into one word.

The search goes through the states in the order of their depth and keeps them in one vector with a table of their places.

## Speed

A speed above 1 is faster than the crate. The time has the reading of the model in it.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rprob.analyze/parcels/20 | 1.06 ms | 309 µs | 3.44 |
| rprob.analyze/grants/10 | 1.88 ms | 1.08 ms | 1.74 |
| rprob.analyze/heap/20 | 270 µs | 109 µs | 2.47 |
| rprob.analyze/roads/10 | 120 µs | 86.8 µs | 1.38 |
| rprob.analyze/shelves/10 | 943 µs | 943 µs | 1.00 |
| rprob.analyze/trains/10 | 821 µs | 782 µs | 1.05 |
| rprob.analyze/small/500 | 62.1 µs | 19.7 µs | 3.14 |
| rprob.analyze/names/2000 | 4.90 µs | 4.77 µs | 1.03 |

x86_64, rustc 1.100.1, Lyren 1c2cdd68, 2027-01-02.
<!-- /speed -->

`just speeds rprob` times them again.

On the 174 models of Idealis the median was 3.3. The slowest had 0.81 times the speed of the crate, and two more were below 1.

## Licence

MIT, as the crate.
