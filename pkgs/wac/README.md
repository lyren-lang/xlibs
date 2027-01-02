# wac

Port of [mwac](https://github.com/mizchi/mwac), the composer of WebAssembly components in [wite](https://github.com/mizchi/wite), which is written in MoonBit. It follows [wac](https://github.com/bytecodealliance/wac) 0.12.1, and a component of any compiler will do. [wite](../wite) is the program around it.

```
let env.deps.(wac.book, wac.graph, wac.plug)

let w    := mut (book.create ());
let from := book.load socket w;
let _    := graph.add_package (book.intern "socket" w) from (vec.len w.data) w;
let from := book.load library w;
let _    := graph.add_package (book.intern "library" w) from (vec.len w.data) w;
plug.all 0 2 w;
let out  := graph.encode false w;
```

Everything is in a `book`, which its functions change: types are nodes with numbers, and names have numbers too. What is wrong comes as `cells.problem`, with a text for people.

Each module is a library of its own, such as `external (package := "wac", name := "graph")`.

| Module | Covers |
| --- | --- |
| [cells](cells.lyr), [names](names.lyr), [book](book.lyr) | lists and tables of numbers, names and their versions, and what the others share |
| [decode](decode.lyr), [show](show.lyr) | what a component imports and exports, and the same as a text |
| [words](words.lyr), [wit](wit.lyr) | the tokens of WIT and WAC, and the worlds and interfaces of WIT packages |
| [fit](fit.lyr) | whether one type can stand for another one |
| [graph](graph.lyr), [plug](plug.lyr) | instances that give each other what they need, by hand or as `wac plug` finds them |
| [compose](compose.lyr) | documents in the language WAC |
| [emit](emit.lyr) | the bytes of types, imports and exports |

## Single functions and interfaces

Components with the same interface fit together whatever made them. `plug` and `compose` also connect those that differ only in how they group their functions:

- A component imports an interface, and the other one exports its functions one by one, as components of Lyren do.
- A component imports single functions, and the other one has them in an interface.

The types are compared in both cases. Nothing is converted, and a resource has to come from an interface.

## Documents

[compose](compose.lyr) reads WAC: `let`, `new` with named and inferred arguments and `...`, access with `.` and `[]`, `import`, `export` with `as` and `...`, `targets`, and WIT between them. These differ from wac:

- Types that a document tells can be used in it, but the component does not export them.
- An import that is written and one that `...` asks for become one if they have the same name and fit. wac refuses them.
- An argument that is only a type, and no resource, can be missing. wac asks for it.

Names with options, such as `implements`, are not read. Packages come from files and never from a registry.

## Licence

Apache-2.0, as wite.
