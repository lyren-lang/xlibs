# unsigned_varint

Port of [unsigned-varint](https://crates.io/crates/unsigned-varint) 0.8.0: numbers in groups of 7 bits, as Multiformats has them

```
let env.deps.unsigned_varint

unsigned_varint.write 300 out;
let (n, next) := unsigned_varint.read_u64 0 (vec.view out);
```

A number that stops too early, does not fit or is longer than it has to be fails with `unsigned_varint.malformed`. Reading knows `u32` and `u64`. Numbers of 8, 16 and 128 bits and the codecs for streams are not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| unsigned_varint.encode/200 | 1.13 µs | 952 ns | 1.20 |
| unsigned_varint.decode_all/200 | 425 ns | 503 ns | 0.85 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds unsigned_varint` times them again.

## Licence

MIT, as the crate.
