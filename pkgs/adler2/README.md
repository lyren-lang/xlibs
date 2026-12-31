# adler2

Port of [adler2](https://crates.io/crates/adler2) 2.0.1: Adler-32 over bytes

```
let env.deps.adler2

let sum := adler2.adler32 (str.bytes "Wikipedia");  // 0x11e60398
adler2.resumed sum more                             // go on with more bytes
```

It adds eight bytes at a time, as four sums of 16 bits in one word.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| adler2.adler32/16 | 7.01 ns | 3.65 ns | 1.92 |
| adler2.adler32/4096 | 599 ns | 257 ns | 2.33 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds adler2` times them again.

## Licence

0BSD, MIT or Apache-2.0, as the crate.
