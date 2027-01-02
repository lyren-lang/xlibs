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

- `analyze` explores the states as the crate does and counts them in the same order, and `report` has a line for each finding. If a value is read that is not there, as with `choose` from an empty set, the first line says so and what depends on the rest is `Unknown`. It asks each `always reachable` too, and says which choices of its parameters are trapped and from which depth on. `analyze_within` also limits how many steps lead to a state and how many choices of parameters are tried.
- `find_path` searches the fewest steps to a violation, or to what is reachable, and `path` writes them down with all values. `ask_deadlock` and `ask_step` put a question of this kind to a model before `build`: for a state that no step leads on from, and for a step of a behavior while a condition holds.
- `cover` explores a model and `calls` says which choices of its parameters each behavior can take place with. After `ask_arms`, `arms_taken` has the nearest step that takes each arm of an `if` or a `match` in an update, and the path to it.
- `pair` searches for two states that look the same and are not: some values are equal in both, and another one is not. `run_pair` does this for whole runs, whose steps have to look the same too. `ask_event` names a step of a behavior for this, and some behaviors can be out of sight.
- `first_states` lists the states that a model can start in, for each choice of what does not change that its facts allow.
- `replay` takes the steps of a text in the form that `path` writes. The values behind a step can be left out, and if they are there they have to be right. `checks` says what each state and each step breaks, and `steps` lists what can be done next and what it returns. For the last state, `derived_values` evaluates a `derive`, `deadlock_here` says whether it is a deadlock, and `trapped_here` whether the condition of an `always reachable` is out of reach from there.
- `judge` says whether a run breaks an `eventually`, an `eventually always`, a `leads_to`, an `until` or an `unless`. The run goes on for ever from its last state as it did from an earlier one, and counts only if it keeps the rules of fairness. A run without such a circle can break an `until` or an `unless`.
- `example` judges a state or a step that is written by hand and that the model does not have to reach. It says which invariants or transitions hold there, and what it cannot know since a relation is missing. `reads` lists the relations that it has to give.
- `data_edges` has values at each bound in the `where` of a `data`, next to it and on both sides.

It reads the same language as the port of rprob, since it uses the front end of that, with these on top: `temporal` properties and `fairness`, relations between any sorts, sequences that have a place in any expression, and integers up to 2^60.

## What is not here

- Integers of more than 61 bits. The crate has 64.
- The crate gives its findings as records. The port gives them as text, in the form that `replay` reads where they are paths.

## Differences

The port takes some models that the crate refuses. The crate wants to see from the text alone that a value is there where one is needed, as in `x + 1` with a `lone x`. The port finds out while it evaluates, and a value that is not there ends the search with a line that says so. It also lets an update read a value behind the step that the same step gives, does not ask for the brackets in `a and b = c` between truths, compares the types of values less strictly where a `data` stands around a single one, and lets a relation have a set of integers for a key.

The port says what is wrong with a model where the crate panics, as when the scope has no size for an entity or no integers.

The crate finds no value that is a `data`, a `variant` or a sequence in an example, so a property that reads one has no answer there. The port reads them as they stand in a path.

If a value that is observed for `pair` has no meaning in some state, the port says so and ends. The crate can lose this if the model has more properties behind the one that names the point.

Messages for errors are not those of the crate. The crate says why a run cannot be replayed in the program that calls it, and the port in `trouble`.

A comparison tests that both say the same about random models, damaged ones, paths, first states, runs, properties of runs, and all other questions above. Of the models in the repository of Idealis the crate answers for 310 with a limit of 300 states. The port has the same answers for all of these, and with their configurations too. Random runs through them gave the same states, steps and judgements, more than 20,000 runs and 15,000 judgements.

## How it works

The crate evaluates an expression as a tree and looks up names while it does. The port gives each expression its type first and turns it into nodes of four numbers, where a name is a slot or the place of a relation. An atom is a number of 64 bits. That of an integer has its value in it, and a `data`, a `variant` or a `sequence` is made once from its parts and found again in a table, so that equal values are equal numbers. A set is a sorted range of atoms at the end of one vector, and a relation has its pairs in order. The result of an operation moves down to where its parts started, so the vector grows no more than the values need.

What gives one atom, or a truth, makes no set: `n + 1`, `a = b` or the field of a single value only read numbers.

Each value of a relation that the search has seen has a number, so a state is one number for each `var`, and two states are equal if these are. The conditions of a behavior that read none of its parameters are tested before these are chosen. For each state the search notes from which one it was reached, and a path is found by going back. For `always reachable` it keeps all steps, and goes back from the states where the condition holds.

For two states that look the same, states with equal observed values are in one group. Each group keeps only its first state, which is the nearest one, and a later one that differs from it makes a pair with it. For two runs the search goes over pairs of states, with the steps of each state kept once they are known, where the crate finds them again for each pair.

Before it starts, the search estimates as the crate does how many conditions each formula tests at most, and does not look at a model with one that is too large. So both give up on the same ones.

## Speed

A speed above 1 is faster than the crate. The time has the reading of the model in it.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| idealis_semantics.analyze/parcels/2 | 33.1 ms | 5.80 ms | 5.71 |
| idealis_semantics.analyze/grants/1 | 70.2 ms | 19.4 ms | 3.61 |
| idealis_semantics.analyze/heap/5 | 6.90 ms | 1.31 ms | 5.25 |
| idealis_semantics.analyze/roads/4 | 15.1 ms | 2.94 ms | 5.14 |
| idealis_semantics.analyze/shelves/1 | 52.0 ms | 14.4 ms | 3.61 |
| idealis_semantics.analyze/trains/1 | 38.0 ms | 9.66 ms | 3.94 |
| idealis_semantics.analyze/shop/1 | 291 ms | 35.7 ms | 8.15 |
| idealis_semantics.analyze/mail/1 | 33.2 ms | 5.79 ms | 5.74 |
| idealis_semantics.analyze/wards/1 | 771 ms | 88.5 ms | 8.71 |
| idealis_semantics.analyze/counter/1 | 372 ms | 16.8 ms | 22.14 |
| idealis_semantics.analyze/small/500 | 69.1 µs | 21.1 µs | 3.28 |
| idealis_semantics.analyze/names/2000 | 4.24 µs | 4.91 µs | 0.86 |
| idealis_semantics.witness/parcels/2 | 14.2 ms | 2.64 ms | 5.40 |
| idealis_semantics.replay/desk/200 | 424 µs | 92.2 µs | 4.61 |
| idealis_semantics.judge/desk/200 | 305 µs | 65.6 µs | 4.66 |
| idealis_semantics.values/desk/200 | 302 µs | 64.6 µs | 4.67 |
| idealis_semantics.trapped/desk/200 | 299 µs | 65.1 µs | 4.59 |
| idealis_semantics.limits/parcels/2 | 543 µs | 98.8 µs | 5.49 |
| idealis_semantics.calls/vault/20 | 2.54 ms | 603 µs | 4.21 |
| idealis_semantics.branches/vault/20 | 2.92 ms | 571 µs | 5.11 |
| idealis_semantics.data/vault/200 | 244 µs | 48.3 µs | 5.05 |
| idealis_semantics.needs/vault/200 | 207 µs | 41.1 µs | 5.05 |
| idealis_semantics.examples/vault/200 | 227 µs | 40.9 µs | 5.56 |
| idealis_semantics.observe/vault/20 | 2.80 ms | 550 µs | 5.09 |
| idealis_semantics.histories/vault/1 | 222 ms | 2.70 ms | 82.49 |

x86_64, rustc 1.100.1, Lyren c0c121b3e, 2027-01-02.
<!-- /speed -->

`just speeds idealis_semantics` times them again.

## Licence

MIT, as the crate.
