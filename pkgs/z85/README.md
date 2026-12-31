# z85

Port of [z85](https://crates.io/crates/z85) 3.0.7: Base85 of ZeroMQ, with the padding of the crate

```
let env.deps.z85

z85.encode data
z85.decode "HelloWorld"  // fails with z85.malformed
```

`z85.malformed` has the offset of the faulty group, or of up to eight groups in front of which all is well. As in the crate, text of a size that is no multiple of four gets a last group that begins with `#`.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| z85.encode/32 | 28.5 ns | 30.4 ns | 0.94 |
| z85.encode/4096 | 2.18 µs | 2.61 µs | 0.84 |
| z85.decode/40 | 35.5 ns | 27.3 ns | 1.30 |
| z85.decode/5120 | 2.48 µs | 2.56 µs | 0.97 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds z85` times them again.

## Licence

MIT or Apache-2.0, as the crate.
