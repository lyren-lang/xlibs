# Guests for wite

`just components` runs [run.sh](run.sh). It joins programs and libraries of four compilers with [wite](../../pkgs/wite), checks the components and runs them, as they are and made smaller.

[guests](guests) has core modules as the compilers gave them, without notes on their tools. Their code is in [sources](sources), and [kit.wit](wit/kit.wit) has their worlds. The components in Lyren are built each time.

| Guest | Made by |
| --- | --- |
| `rust-*.wasm` | rustc for `wasm32-unknown-unknown`, with wit-bindgen 0.64.1 |
| `c-*.wasm` | clang for `wasm32`, with the C bindings of wit-bindgen 0.64.1 and [c-memory.c](sources/c-memory.c) as their C library |
| `moonbit-*.wasm` | moon for `wasm`, with the MoonBit bindings of wit-bindgen 0.64.1 |
