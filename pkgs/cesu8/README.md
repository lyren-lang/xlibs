# cesu8

Port of [cesu8](https://crates.io/crates/cesu8) 1.1.0: CESU-8 and the modified UTF-8 of Java

```
let env.deps.cesu8

let data := cesu8.encode_java text;
cesu8.decode_java (vec.view data)  // fails with cesu8.malformed
```

The crate borrows an input that needs no change, while the port always makes a new one. Like the crate, `decode` takes any valid UTF-8 as it is.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| cesu8.encode/1000 | 1.11 µs | 252 ns | 4.41 |
| cesu8.decode/1000 | 704 ns | 676 ns | 1.04 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds cesu8` times them again.

## Licence

MIT or Apache-2.0, as the crate. The crate comes without the texts of the licences, so the MIT one here names its author.
