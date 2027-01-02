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

It reads entities, enums, sums of them, `Bool`, `Int` and `Nat` with their scopes, `const`, `rel` and `var` with one or two columns and all multiplicities, facts, `init`, behaviors with guards, `let` and updates of whole relations or single keys, `derive`, invariants, `reachable`, `deadlock`, transitions with `before` and `after`, and configurations. A `data` with fields or around one value, with or without a `where`, and a `variant` can have each other as parts and stand in relations and parameters. `D { f: x }`, `D(1)` and `Y(x)` make their values, and `v.f`, `v.value`, `is` and `payload` read them. In expressions it has the operations on sets, products, joins, `++`, closures, `reachableFrom`, `keys`, `values`, `select`, `map`, `sum`, `max`, `min`, `choose`, `if` and arithmetic.

## What is not here

A model that needs one of these has a `trouble`, and is never read in another way. The crate takes them.

- Sequences and entities of numbers
- `match`, and a part of a value that may leave the scope
- `always reachable`, and results of behaviors with `->` and `expect`
- `includes`, ordered enums and `unchecked`
- A member with the same name in two enums
- An integer where the port cannot tell that it is exactly one
- More than 62 atoms, where the integers of the scope and the values of each `data` and `variant` count too. The crate has room for more.
- Scopes in a `config`

It also does not have the rest of rprob: the temporal questions, witnesses and traces, a limit on the steps, and the program for the command line.

## Differences

The port takes some models that the crate refuses, and gives the answer that follows from the meaning of the rest.

- A `const` that no fact pins. The port tries all its values.
- Relations to `Int` or `Nat` with `set` or `some`, and a scope of `Int` without a number for `Nat`
- `r ++ k -> e` where `e` may be empty
- A single integer or a `choose` that no condition guards, if no state reads it while it is missing. If one does, `missing` is true and nothing else counts.
- An entity with a scope of 1, or any other sort with a single value, where exactly one is needed, and a `data` or `variant` as the set of its values
- Parameters of a `derive` are not tested for their types, nor is a `derive` that nothing uses, nor what a `config` says about things that do not count

The limit on the states also counts what is tried for the first states, but not in the same order as in the crate. So of a model without any first state one can say `Empty` where the other gives up with `Unknown`. This was so for 2 of 22,000 random models.

`all`, `some` and `select` over a sort with a `where` go through the values that hold it. The crate does the same when it writes the parts out, but when it visits them instead, as it does for large models or if a part computes a field, a value that stands in the model and breaks its `where` counts too. So it answers the same question in two ways, and the port in one.

If the only `var` of a model is a `set` of a `data` with a `where`, the crate does not notice that an update adds a value that breaks it, and says `Declarations: Holds`. With any other `var` beside it the crate says `Violated`, as the port does in both cases.

Messages for errors are not those of the crate.

A comparison tests that both say the same about random models and about damaged ones. Of the models in the repository of Idealis the crate takes 262 and this port 211 of those, and it agrees with the crate on all of them, also with limits of 7, 60, 400 and 3,000 states. Of the other 51, 26 need sequences.

## How it works

Sets are bits in the words of a state. A behavior becomes one step for each choice of its parameters, with its condition and what it does to the words, and what is known before the search is worked out then. Most conditions are a test of one word. Steps that each turn one bit, if it is not turned yet, are taken from the bits that are left, as in the crate.

What the relations that do not change decide alone is computed once for each choice of them, and steps that this rules out are not tried in any state. Parts that several properties or steps ask for are found once and computed once for each state. A closure is computed for all its rows together where they fit into one word.

Each value of a `data` or `variant` that can be made from its parts is an atom of its own. A field is a relation from the values to those of the field, known before the search, and so is a payload. Values that break a `where` have atoms too, so that an update can make one and `Declarations` can say when.

The search goes through the states in the order of their depth and keeps them in one vector with a table of their places.

## Speed

A speed above 1 is faster than the crate. The time has the reading of the model in it.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rprob.analyze/parcels/20 | 1.08 ms | 316 µs | 3.41 |
| rprob.analyze/grants/10 | 1.87 ms | 1.08 ms | 1.73 |
| rprob.analyze/heap/20 | 268 µs | 107 µs | 2.49 |
| rprob.analyze/roads/10 | 118 µs | 84.4 µs | 1.40 |
| rprob.analyze/shelves/10 | 945 µs | 957 µs | 0.99 |
| rprob.analyze/trains/10 | 801 µs | 804 µs | 1.00 |
| rprob.analyze/shop/5 | 12.9 ms | 6.07 ms | 2.14 |
| rprob.analyze/small/500 | 62.0 µs | 19.2 µs | 3.22 |
| rprob.analyze/names/2000 | 4.87 µs | 4.69 µs | 1.04 |

x86_64, rustc 1.100.1, Lyren 1c2cdd68, 2027-01-02.
<!-- /speed -->

`just speeds rprob` times them again.

On the 211 models of Idealis the median was 3.2. The slowest had 0.86 times the speed of the crate, and three more were below 1. Of the 37 with `data` or `variant` the median was 3.0 and the slowest 0.97.

## Licence

MIT, as the crate.
