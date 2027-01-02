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

It reads entities, enums, sums of them, `Bool`, `Int` and `Nat` with their scopes, `const`, `rel` and `var` with one or two columns and all multiplicities, facts, `init`, behaviors with guards, `let` and updates of whole relations or single keys, `derive`, invariants, `reachable`, `deadlock`, `always reachable`, transitions with `before` and `after`, and configurations. The members of an `ordered enum` can be compared, and an entity can have the numbers from one to another. A `data` with fields or around one value, with or without a `where`, and a `variant` can have each other as parts and stand in relations and parameters. `D { f: x }`, `D(1)` and `Y(x)` make their values, and `v.f`, `v.value`, `is` and `payload` read them. A `sequence` has a greatest length, and its elements can be any of these or sequences again. `S[x, y]`, `append`, `tail`, `take`, `removeAt` and `removeAll` make one, and `len`, `at`, `elements` and `fold` read it. In expressions it has the operations on sets, products, joins, `++`, closures, `reachableFrom`, `keys`, `values`, `select`, `map`, `sum`, `max`, `min`, `choose`, `if` `match` and arithmetic.

A behavior can include others, all of them or one of several that are possible, each with its `when`. It can return something, which the one that includes it reads as `name.result`, and a guard can give names with `let`. What an update stores can depend on an `if` or a `match`.

`rprob.configured source "small"` reads a model with its `config small`, and the scope of that if it has one. `rprob.parse` reads it without any.

`rprob.asking source "small" "Home"` reads it to ask `always reachable Home` and nothing else: do steps lead from every state that can be reached to one where Home holds? `""` stands for no configuration. `analyze` and `report` then work as before, and `question` has the answer: `violated` says how deep the nearest state is from which no steps lead there. If Home has parameters, each choice of them counts, and a state where its `unless` holds needs no way. `parse` reads such questions and does not ask them, as `analyze` of the crate does not.

## What is not here

A model that needs one of these has a `trouble`, and is never read in another way. The crate takes them.

- Of sequences: the set of all values of a sort that has one in it, a `where` of a `data` with one, a parameter with more than 16,384 such values, and a value with more than 1,024 places
- A member with the same name in two enums
- An integer where the port cannot tell that it is exactly one
- More than 62 atoms, where the integers of the scope and the values of each `data` and `variant` count too. The crate has room for more.

It also does not have the rest of rprob: the temporal questions other than `always reachable`, witnesses and traces, a limit on the steps, and the program for the command line. What a `config` and an `expect` say about which properties count, or which are to fail, is read but changes nothing, as in `analyze` of the crate.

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

A comparison tests that both say the same about random models and about damaged ones. Of the models in the repository of Idealis the crate takes 262, four of them only with one of their configurations. The port takes them all and gives the same answers, with each of their 70 configurations and for each of their 28 questions with `always reachable`.

## How it works

Sets are bits in the words of a state. A behavior becomes one step for each choice of its parameters, with its condition and what it does to the words, and what is known before the search is worked out then. Most conditions are a test of one word. Steps that each turn one bit, if it is not turned yet, are taken from the bits that are left, as in the crate.

What the relations that do not change decide alone is computed once for each choice of them, and steps that this rules out are not tried in any state. Parts that several properties or steps ask for are found once and computed once for each state, and those that only some steps need wait until one of these is taken. A closure is computed for all its rows together where they fit into one word.

Each value of a `data` or `variant` that can be made from its parts is an atom of its own. A field is a relation from the values to those of the field, known before the search, and so is a payload. Values that break a `where` have atoms too, so that an update can make one and `Declarations` can say when.

A sequence has no atoms, since there are too many of them. It is kept as its places, each with the atoms of an element, and a place that is not taken has none. So are a `data` and a `variant` with a sequence in them, and where an element has places of its own there is a bit that says whether it is there. What an operation makes is worked out for each place before the search. Parts that are only copied, or only compared, and stand as far from each other as their neighbours are taken together. A guard that says what a parameter is, as `at(s, 0) = x` or `x = a or x = b`, leaves only these values to try.

A behavior that includes others becomes one step for each way to take it, and each part sees only its own names. A `data` whose numbers may leave the scope has no atom yet, so it keeps its parts while it has a name or a `fold` carries it along, and gets one only where the whole value is needed.

A large step whose new values depend on the same test in several places is taken apart. It becomes one step for the states where the test holds and one for the others, up to three times, and each has only what is left of its values then. Most of these are constants. The tests are asked one after the other, as in a tree, so the order of the states stays the same.

For `always reachable` the steps of all states are followed once more when the search is done. States that lead to each other are one group, and a group is fine if its condition holds in it or in one that it leads to. Up to 64 choices of the parameters are looked at together, as bits of one word.

The search goes through the states in the order of their depth and keeps them in one vector with a table of their places.

## Speed

A speed above 1 is faster than the crate. The time has the reading of the model in it.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rprob.analyze/parcels/20 | 1.45 ms | 373 µs | 3.90 |
| rprob.analyze/grants/10 | 2.17 ms | 1.27 ms | 1.71 |
| rprob.analyze/heap/20 | 287 µs | 117 µs | 2.44 |
| rprob.analyze/roads/10 | 123 µs | 99.9 µs | 1.24 |
| rprob.analyze/shelves/10 | 1.01 ms | 988 µs | 1.03 |
| rprob.analyze/trains/10 | 867 µs | 807 µs | 1.07 |
| rprob.analyze/shop/5 | 14.0 ms | 5.18 ms | 2.71 |
| rprob.analyze/mail/10 | 4.56 ms | 1.51 ms | 3.01 |
| rprob.analyze/wards/10 | 6.87 ms | 2.79 ms | 2.46 |
| rprob.analyze/counter/10 | 2.47 ms | 2.47 ms | 1.00 |
| rprob.always_reachable/wards/10 | 6.16 ms | 4.12 ms | 1.49 |
| rprob.analyze/small/500 | 65.5 µs | 19.7 µs | 3.32 |
| rprob.analyze/names/2000 | 4.89 µs | 4.15 µs | 1.18 |

x86_64, rustc 1.100.1, Lyren 8ed28ca01, 2027-01-02.
<!-- /speed -->

`just speeds rprob` times them again.

On the 258 models of Idealis that both take the median was 3.1, and 2.9 for the 72 with `data`, `variant` or `sequence`. Two are a little slower than in the crate, `permissions` with 0.85 and `permissions-open` with 0.86 in the middle of nine pairs of runs, and `merge` and `roracle-compare` are about as fast. The machine was not quiet, and single pairs of these four went from 0.57 to 1.67. `counter` was written for the benchmark, to have many ifs in each other.

## Licence

MIT, as the crate.
