# rlp

Port of [rlp](https://crates.io/crates/rlp) 0.6.1: the Recursive Length Prefix of Ethereum

```
let env.deps.rlp

let from := rlp.open out;
rlp.add (str.bytes "cat") out;
rlp.add_number 1024 out;
rlp.close from out;

let list := rlp.read 0 (vec.len out) (vec.view out);
let cat  := rlp.read list.from list.end (vec.view out);
```

Bytes that are no RLP fail with `rlp.malformed`. The iterator of the crate ends without a word at a broken item, while here `read` fails. Traits for types of your own are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rlp.encode/10 | 638 ns | 500 ns | 1.27 |
| rlp.decode/10 | 1.04 µs | 533 ns | 1.97 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rlp` times them again.

## Licence

MIT or Apache-2.0, as the crate. The crate comes without the texts of the licences, so the MIT one here names its author.
