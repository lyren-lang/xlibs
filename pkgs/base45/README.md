# base45

Port of [base45](https://crates.io/crates/base45) 3.2.0: Base45 of RFC 9285, as QR codes hold it

```
let env.deps.base45

let text := base45.encode (str.bytes "ietf!");  // QED8WEX0
let data := base45.decode "QED8WEX0";
```

`decode` fails with `base45.malformed`. As in the crate, a last group of two letters that stands for more than 255 is not refused, although the RFC asks for it, and only its low 8 bits count.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| base45.encode/32 | 71.2 ns | 42.1 ns | 1.69 |
| base45.encode/4096 | 2.90 µs | 3.49 µs | 0.83 |
| base45.decode/48 | 146 ns | 37.9 ns | 3.85 |
| base45.decode/6144 | 50.4 µs | 4.30 µs | 11.71 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds base45` times them again.

## Licence

MIT, as the crate. The crate says so without a licence file, so the text here names its author.
