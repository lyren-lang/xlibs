# adler32

Port of [adler32](https://crates.io/crates/adler32) 1.2.0: Adler-32 that can also drop bytes

```
let env.deps.adler32

let sum := adler32.of_bytes window;
adler32.hash (adler32.add next (adler32.remove 32 first sum))
```

`remove` takes the number of bytes that the sum stands for, and the first of them. The sums of whole texts come from [adler2](../adler2). The function of the crate that reads a file is left out.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| adler32.of_bytes/64 | 14.9 ns | 10.7 ns | 1.38 |
| adler32.of_bytes/4096 | 1.11 µs | 258 ns | 4.31 |
| adler32.rolled/1024 | 3.80 µs | 4.03 µs | 0.94 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds adler32` times them again.

## Licence

Zlib, as the crate. This is an altered version.
