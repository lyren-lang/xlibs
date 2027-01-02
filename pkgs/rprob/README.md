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

It reads entities, enums, sums of them, `Bool`, `Int` and `Nat` with their scopes, `const`, `rel` and `var` with one or two columns and all multiplicities, facts, `init`, behaviors with guards, `let` and updates of whole relations or single keys, `derive`, invariants, `reachable`, `deadlock`, transitions with `before` and `after`, and configurations. A `data` with fields or around one value, with or without a `where`, and a `variant` can have each other as parts and stand in relations and parameters. `D { f: x }`, `D(1)` and `Y(x)` make their values, and `v.f`, `v.value`, `is` and `payload` read them. A `sequence` has a greatest length, and its elements can be any of these or sequences again. `S[x, y]`, `append`, `tail`, `take`, `removeAt` and `removeAll` make one, and `len`, `at`, `elements` and `fold` read it. In expressions it has the operations on sets, products, joins, `++`, closures, `reachableFrom`, `keys`, `values`, `select`, `map`, `sum`, `max`, `min`, `choose`, `if` and arithmetic.

## What is not here

A model that needs one of these has a `trouble`, and is never read in another way. The crate takes them.

- Entities of numbers
- Of sequences: the set of all values of a sort that has one in it, a `where` of a `data` with one, a type for the second name of `fold`, a parameter with more than 16,384 such values, and a value with more than 1,024 places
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
- `at(s, i)` where exactly one value is needed. Here too `missing` is true if a state reads it while it is not there.
- Parameters of a `derive` are not tested for their types, nor is a `derive` that nothing uses, nor what a `config` says about things that do not count. The same goes for what stands behind a condition that is never true.

The limit on the states also counts what is tried for the first states, but not in the same order as in the crate. So where one gives up with `Unknown`, the other may still have an answer. This was so for 2 of 22,000 random models, and with sequences for about one of 1,000. The crate also gives up after it has tried 2,000,000 arguments of sorts like `sequence`, which the port does not count.

`all`, `some` and `select` over a sort with a `where` go through the values that hold it. The crate does the same when it writes the parts out, but when it visits them instead, as it does for large models or if a part computes a field, a value that stands in the model and breaks its `where` counts too. So it answers the same question in two ways, and the port in one.

If the only `var` of a model is a `set` of a `data` with a `where`, the crate does not notice that an update adds a value that breaks it, and says `Declarations: Holds`. With any other `var` beside it the crate says `Violated`, as the port does in both cases.

The crate panics for some models with a set of sequences of `Nat` in which an `Int` stands that may be negative, as `S[r] + S[1]`. To the port a sequence with a negative number in it is none of `S`.

Messages for errors are not those of the crate.

A comparison tests that both say the same about random models and about damaged ones. Of the models in the repository of Idealis the crate takes 262 and this port 234 of those, and it agrees with the crate on all of them, with limits of 7, 60, 400 and 3,000 states. The other 28 need what is listed above, no more than three of them the same.

## How it works

Sets are bits in the words of a state. A behavior becomes one step for each choice of its parameters, with its condition and what it does to the words, and what is known before the search is worked out then. Most conditions are a test of one word. Steps that each turn one bit, if it is not turned yet, are taken from the bits that are left, as in the crate.

What the relations that do not change decide alone is computed once for each choice of them, and steps that this rules out are not tried in any state. Parts that several properties or steps ask for are found once and computed once for each state. A closure is computed for all its rows together where they fit into one word.

Each value of a `data` or `variant` that can be made from its parts is an atom of its own. A field is a relation from the values to those of the field, known before the search, and so is a payload. Values that break a `where` have atoms too, so that an update can make one and `Declarations` can say when.

A sequence has no atoms, since there are too many of them. It is kept as its places, each with the atoms of an element, and a place that is not taken has none. So are a `data` and a `variant` with a sequence in them, and where an element has places of its own there is a bit that says whether it is there. What an operation makes is worked out for each place before the search. Parts that are only copied, or only compared, and stand as far from each other as their neighbours are taken together. A guard that says what a parameter is, as `at(s, 0) = x` or `x = a or x = b`, leaves only these values to try.

The search goes through the states in the order of their depth and keeps them in one vector with a table of their places.

## Speed

A speed above 1 is faster than the crate. The time has the reading of the model in it.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rprob.analyze/parcels/20 | 1.44 ms | 433 µs | 3.34 |
| rprob.analyze/grants/10 | 2.32 ms | 1.37 ms | 1.70 |
| rprob.analyze/heap/20 | 298 µs | 121 µs | 2.46 |
| rprob.analyze/roads/10 | 126 µs | 91.8 µs | 1.38 |
| rprob.analyze/shelves/10 | 1.01 ms | 978 µs | 1.04 |
| rprob.analyze/trains/10 | 919 µs | 818 µs | 1.12 |
| rprob.analyze/shop/5 | 14.0 ms | 6.17 ms | 2.28 |
| rprob.analyze/mail/10 | 4.52 ms | 1.68 ms | 2.69 |
| rprob.analyze/small/500 | 63.8 µs | 20.6 µs | 3.08 |
| rprob.analyze/names/2000 | 4.98 µs | 5.44 µs | 0.92 |

x86_64, rustc 1.100.1, Lyren 1c2cdd68, 2027-01-02.
<!-- /speed -->

`just speeds rprob` times them again.

On the 234 models of Idealis the median was 3.1, and 3.1 too for the 62 with `data`, `variant` or `sequence`. Three were slower than the crate: in the middle of nine pairs of runs `permissions-open` had 0.85 times its speed, `permissions` 0.81 and `roracle-compare` 0.77. The machine was not quiet, and single pairs went from 0.43 to 1.44. None of the three has a sequence, and they take as many instructions as before there were any.

## Licence

MIT, as the crate.
