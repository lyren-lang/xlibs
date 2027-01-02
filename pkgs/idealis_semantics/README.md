# idealis_semantics

Port of [idealis-semantics](https://github.com/mizchi/idealis/tree/2a0d17f8f624f8ccb9edbab6db85a85043dccba6/crates/idealis-semantics) at `2a0d17f`: what a model in the language of Idealis means, as an evaluator that works on its values, finds paths to what it is asked for and takes the steps of a run again

```
let env.deps.idealis_semantics

let m := mut (idealis_semantics.parse """
  model Door {
    entity Person
    var inside: set Person
    init { no inside }
    behavior enter(p: Person) { guard { p not in inside } update { inside = inside + p } }
    behavior leave(p: Person) { guard { p in inside } update { inside = inside - p } }
    invariant Alone { lone inside }
    eventually Empty { some inside }
    scope Person = 2
  }
  """ "");                            // "" is for no configuration
let w := mut (idealis_semantics.build m);
idealis_semantics.trouble m           // none, or what is wrong with the model
let s := mut (idealis_semantics.analyze w 1000);
idealis_semantics.report m w s
// Scope: Holds
// Declarations: Holds
// Alone: Violated { depth: 2 }
// action enter: Some(true)
// action leave: Some(true)

match idealis_semantics.find_path "Alone" "" false m w 1000 with
  | none       -> "no such name"
  | some found -> (
    let found := mut found;
    idealis_semantics.path m w found
  )
// Answer: Violated { depth: 2 }
// Complete: true
// Scope: Holds
// Declarations: Holds
// Given:
// Start:
//   inside: {}
// enter(p: Person0):
//   inside: {Person0}
// enter(p: Person1):
//   inside: {Person0, Person1}

let run := mut (idealis_semantics.replay """
  Given:
  Start:
    inside: {}
  enter(p: Person0):
  leave(p: Person0):
  """ m w);
idealis_semantics.judge "Empty" 0 1000 m w run
// not_shown "lasso does not violate Empty", since somebody is inside again and again
```

[rprob](../rprob) answers the same questions as `analyze` much faster, with bits for sets. This one follows the meaning of the language as directly as it can, so it is there to check the other, and for what needs the values themselves. The crate has the same two sides.

- `analyze` explores the states as the crate does and counts them in the same order, and `report` has a line for each finding. If a value is read that is not there, as with `choose` from an empty set, the first line says so and what depends on the rest is `Unknown`. It asks each `always reachable` too, and says which choices of its parameters are trapped and from which depth on.
- `find_path` searches the fewest steps to a violation, or to what is reachable, and `path` writes them down with all values. `ask_deadlock` and `ask_step` put a question of this kind to a model before `build`: for a state that no step leads on from, and for a step of a behavior while a condition holds.
- `first_states` lists the states that a model can start in, for each choice of what does not change that its facts allow.
- `replay` takes the steps of a text in the form that `path` writes. The values behind a step can be left out, and if they are there they have to be right. `checks` says what each state and each step breaks, and `steps` lists what can be done next and what it returns.
- `judge` says whether a run breaks an `eventually`, an `eventually always`, a `leads_to`, an `until` or an `unless`. The run goes on for ever from its last state as it did from an earlier one, and counts only if it keeps the rules of fairness. A run without such a circle can break an `until` or an `unless`.

It reads the same language as the port of rprob, since it uses the front end of that, with these on top: `temporal` properties and `fairness`, relations between any sorts, sequences that have a place in any expression, and integers up to 2^60.

## What is not here

- Instances, and which of them and of the branches of an update are covered
- Pairs of runs that look the same to an observer, and the histories of those
- The examples in a model, and the values at the edges of a `data`
- The values of a `derive` in a state, and whether a single state is trapped or without a step. `report` and `find_path` say it of a whole model.
- A limit on the steps of a search, and budgets other than that for states
- Integers of more than 61 bits. The crate has 64.

## Differences

The port takes some models that the crate refuses. The crate wants to see from the text alone that a value is there where one is needed, as in `x + 1` with a `lone x`. The port finds out while it evaluates, and a value that is not there ends the search with a line that says so. It also lets an update read a value behind the step that the same step gives, does not ask for the brackets in `a and b = c` between truths, and compares the types of values less strictly where a `data` stands around a single one.

The port says what is wrong with a model where the crate panics, as when the scope has no size for an entity or no integers.

Messages for errors are not those of the crate. The crate says why a run cannot be replayed in the program that calls it, and the port in `trouble`.

A comparison tests that both say the same about random models, damaged ones, paths, first states, runs and properties of runs. Of the models in the repository of Idealis the crate answers for 310 with a limit of 300 states. The port has the same answers for all of these, and with their configurations too. Random runs through them gave the same states, steps and judgements, more than 20,000 runs and 15,000 judgements.

## How it works

The crate evaluates an expression as a tree and looks up names while it does. The port gives each expression its type first and turns it into nodes of four numbers, where a name is a slot or the place of a relation. An atom is a number of 64 bits. That of an integer has its value in it, and a `data`, a `variant` or a `sequence` is made once from its parts and found again in a table, so that equal values are equal numbers. A set is a sorted range of atoms at the end of one vector, and a relation has its pairs in order. The result of an operation moves down to where its parts started, so the vector grows no more than the values need.

What gives one atom, or a truth, makes no set: `n + 1`, `a = b` or the field of a single value only read numbers.

Each value of a relation that the search has seen has a number, so a state is one number for each `var`, and two states are equal if these are. The conditions of a behavior that read none of its parameters are tested before these are chosen. For each state the search notes from which one it was reached, and a path is found by going back. For `always reachable` it keeps all steps, and goes back from the states where the condition holds.

Before it starts, the search estimates as the crate does how many conditions each formula tests at most, and does not look at a model with one that is too large. So both give up on the same ones.

## Speed

A speed above 1 is faster than the crate. The time has the reading of the model in it.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| idealis_semantics.analyze/parcels/2 | 33.8 ms | 5.82 ms | 5.81 |
| idealis_semantics.analyze/grants/1 | 72.4 ms | 19.7 ms | 3.68 |
| idealis_semantics.analyze/heap/5 | 6.83 ms | 1.32 ms | 5.15 |
| idealis_semantics.analyze/roads/4 | 15.0 ms | 2.99 ms | 5.05 |
| idealis_semantics.analyze/shelves/1 | 53.6 ms | 14.8 ms | 3.62 |
| idealis_semantics.analyze/trains/1 | 39.8 ms | 9.74 ms | 4.09 |
| idealis_semantics.analyze/shop/1 | 340 ms | 37.5 ms | 9.06 |
| idealis_semantics.analyze/mail/1 | 34.3 ms | 5.84 ms | 5.88 |
| idealis_semantics.analyze/wards/1 | 853 ms | 90.4 ms | 9.44 |
| idealis_semantics.analyze/counter/1 | 374 ms | 18.3 ms | 20.40 |
| idealis_semantics.analyze/small/500 | 63.4 µs | 20.7 µs | 3.06 |
| idealis_semantics.analyze/names/2000 | 4.30 µs | 4.74 µs | 0.91 |
| idealis_semantics.witness/parcels/2 | 14.3 ms | 2.76 ms | 5.20 |
| idealis_semantics.replay/desk/200 | 377 µs | 89.6 µs | 4.21 |
| idealis_semantics.judge/desk/200 | 252 µs | 64.3 µs | 3.91 |

x86_64, rustc 1.100.1, Lyren 8ed28ca01, 2027-01-02.
<!-- /speed -->

`just speeds idealis_semantics` times them again.

## Licence

MIT, as the crate.
