# leb128

Port of [leb128](https://crates.io/crates/leb128) 0.2.7: numbers in groups of 7 bits, with a sign or without, as DWARF and WebAssembly have them

```
let env.deps.leb128

leb128.write_signed (-129) out;
let (n, next) := leb128.read_signed 0 (vec.view out);  // -129 and 2
```

`write_unsigned` and `read_unsigned` do the same for a `u64`, and `unsigned_size` and `signed_size` say how many bytes a number takes. Reading starts at a place in the bytes and gives the place behind the number, where the crate reads from a stream. It fails with `leb128.overflow` or `leb128.too_short`.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| leb128.write_unsigned/200 | 993 ns | 1.10 µs | 0.90 |
| leb128.write_signed/200 | 1.02 µs | 1.22 µs | 0.84 |
| leb128.sizes/200 | 956 ns | 344 ns | 2.77 |
| leb128.read_unsigned/200 | 1.15 µs | 814 ns | 1.42 |
| leb128.read_signed/200 | 491 ns | 496 ns | 0.99 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds leb128` times them again.

## Licence

MIT or Apache 2.0, as the crate.
