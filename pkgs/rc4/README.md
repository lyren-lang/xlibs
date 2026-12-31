# rc4

Port of [rc4](https://crates.io/crates/rc4) 0.2.0: the stream cipher RC4, for data that has it already

```
let env.deps.rc4

let cipher := mut (rc4.keyed key);
rc4.apply cipher data
```

`keyed` fails with `bad_key` for a key without bytes or with more than 256. RC4 is broken. Take a cipher such as [salsa20](../salsa20) for anything new.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| rc4.applied/64 | 401 ns | 554 ns | 0.72 |
| rc4.applied/4096 | 3.56 µs | 4.45 µs | 0.80 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds rc4` times them again.

## Licence

MIT or Apache-2.0, as the crate.
