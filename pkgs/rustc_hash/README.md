# rustc_hash

Port of [rustc-hash](https://crates.io/crates/rustc-hash) 2.1.5: the fast hash of the tables in the Rust compiler

```
let env.deps.rustc_hash

let one   := rustc_hash.hash 0 (str.bytes "hello");
let state := rustc_hash.add (str.bytes "hello") 0;
let two   := rustc_hash.finish (rustc_hash.add_number 42 state);
```

The state is a number and starts at 0 or at a seed. The results are those of the crate where a `usize` has 64 bits. Rust puts a byte `0xff` behind a `str` that it hashes, which `add` does not. The hash is no help against keys that an attacker picks. The maps and sets of the crate are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rustc_hash.hash/8 | 0.83 ns | 1.11 ns | 0.75 |
| rustc_hash.hash/32 | 1.24 ns | 1.43 ns | 0.87 |
| rustc_hash.hash/4096 | 180 ns | 186 ns | 0.97 |
| rustc_hash.keys/100 | 95.4 ns | 100 ns | 0.95 |
| rustc_hash.numbers/100 | 76.6 ns | 78.3 ns | 0.98 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rustc_hash` times them again.

## Licence

MIT or Apache 2.0, as the crate.
