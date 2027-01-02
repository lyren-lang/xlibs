# wite

Port of the build tool [wite](https://github.com/mizchi/wite) for WebAssembly, which is written in MoonBit. It puts modules and components of different compilers together, makes them smaller, and says what their bytes are for. It needs no other tool. [wac](../wac) is the library for components.

```sh
just wite                 # build .work/release/wite/wite
wite plug app.wasm kit.wasm -Oz -o program.wasm
```

`app.wasm` and `kit.wasm` can be components or core modules of any compiler. A core module becomes a component on the way.

| Command | Does |
| --- | --- |
| `show FILE` | says what a component imports and exports, or each world of a WIT file or folder |
| `new MODULE -o OUT` | makes a component of a core module, as `wasm-tools component new` |
| `plug SOCKET PLUG... -o OUT` | gives what the plugs export to the socket, as `wac plug` |
| `compose FILE.wac -o OUT` | puts packages together as a document says, as `wac compose` |
| `build FILE -o OUT` | makes a module, a component, or what a document says smaller |
| `analyze FILE` | says how large the sections and functions are, what is needed, and with `--why NAME` what needs a function |

`wite help` has the options.

## Modules of different compilers

A core module says in a note which world it has. The bindings of wit-bindgen for Rust and C write it. Other compilers leave it out, and then `--wit` gives the world:

```sh
wite new moonbit.wasm --wit wit --world app --encoding utf16 -o app.wasm
```

Without `--world`, wite takes the world that fits the module. `--encoding` is how the module keeps its texts. Components that differ in it still work together, since the host converts between them.

| Compiler | Gives | How |
| --- | --- | --- |
| Rust, C | core modules with a note | as they are |
| MoonBit | core modules without a note, with UTF-16 | `--wit`, `--encoding utf16` |
| Lyren | components with single functions | as they are, also where others have an interface |
| Rust for `wasm32-wasip2`, others with a component as their output | components | as they are |
| Go, others with WASI 0.1 | core modules that need an adapter | first `wasm-tools component new --adapt` |

[tests/wite](../../tests/wite) has guests of the first four. `just components` joins each program with each library, checks the components with wasm-tools and runs them with wasmtime, as they are and made smaller.

## Smaller programs

`build` follows what the exports, the start function and the parts of imported tables and memories need, and drops the rest. Then:

- functions that do the same become one, also those that call such functions, and equal types do too
- calls of functions that are as short as the call become what the function does
- code that never runs goes, and so do some instructions that change nothing
- names, debug information and notes on tools go, unless `-g` keeps the names

In a component, a module keeps only those exports that the component uses. wite starts with the modules that come last, so what one of them no longer imports can go from the others.

In bytes, with `-Oz`, and with `--strip-debug` for the other two. wite in MoonBit is commit 558b6c5:

| | before | this port | wite in MoonBit | wasm-opt 123 |
| --- | ---: | ---: | ---: | ---: |
| zlib by C, with debug information | 171100 | 70089 | 69492 | 65763 |
| kit by Rust | 48217 | 38725 | 38880 | 36069 |
| kit by C | 5567 | 3820 | 3839 | 3790 |
| kit by MoonBit | 13771 | 13204 | not valid | 12003 |
| a component by Rust | 58215 | 42920 | 43299 | - |

321 files of the tests of the specification, from the crate wasm-testsuite 0.7.10, gave the same results in wasmtime after `build` as before. They cover WebAssembly 3.0. wite cannot read the compact import section that is proposed. If the data of a memory that nobody uses would not fit into it, the old module fails at its start and the new one does not.

## Not ported

- the dev server, the plugin for Vite, `init`, `add` and `deps`, and `wite.config.jsonc`
- packages from a registry. `--dep NAME=PATH` and the folder `deps` have them as files
- `profile` and `diff`
- the optimizations of wite that look at several instructions at once, such as its inlining of larger functions. wasm-opt does more, and takes what wite gives

Also not there: async functions, modules with the names of `cm32p2`, and the adapter for WASI 0.1.

## Licence

Apache-2.0, as wite.
