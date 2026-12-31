# tiny_keccak

Port of [tiny-keccak](https://crates.io/crates/tiny-keccak) 2.0.2: SHA-3, SHAKE and Keccak

```
let env.deps.tiny_keccak

tiny_keccak.sha3 tiny_keccak.bytes_32 data;
tiny_keccak.keccak tiny_keccak.bytes_32 data;  // as Ethereum has it
tiny_keccak.shake128 100 data
```

The input comes whole, not in parts. cSHAKE, KMAC, TupleHash, ParallelHash and KangarooTwelve are left out.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| tiny_keccak.keccak_256/64 | 187 ns | 302 ns | 0.62 |
| tiny_keccak.sha3_256/4096 | 5.19 µs | 7.03 µs | 0.74 |
| tiny_keccak.shake128/64 | 525 ns | 802 ns | 0.65 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds tiny_keccak` times them again.

## Licence

CC0-1.0, as the crate.
