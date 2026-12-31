# termtree

Port of [termtree](https://crates.io/crates/termtree) 1.0.0: trees drawn with lines

```
let env.deps.termtree

let empty := termtree.node ("lib.rs", nil);
let whole := termtree.node ("src", cons (empty, nil));
termtree.render whole
// src
// └── lib.rs
```

A node made with `termtree.lines` keeps all lines of its text in their place, as `with_multiline` does. `termtree.render_with` takes other characters than the usual ones, for a whole tree. The crate can also give some nodes characters of their own.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| termtree.render/7 | 446 ns | 306 ns | 1.45 |
| termtree.render/401 | 20.5 µs | 20.2 µs | 1.01 |
| termtree.render/lines/3 | 283 ns | 228 ns | 1.24 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds termtree` times them again.

## Licence

MIT, as the crate.
