# jumphash

Port of [jumphash](https://crates.io/crates/jumphash) 0.1.10: jump consistent hashing

```
let env.deps.jumphash

jumphash.slot 100 hash;
jumphash.slot_of key0 key1 100 data
```

`slot` takes a hash that is there already, and `slot_of` hashes bytes with SipHash 1-3 first, from [siphash](../siphash).

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| jumphash.slot/10 | 1.24 ns | 1.88 ns | 0.66 |
| jumphash.slot/65536 | 13.4 ns | 19.9 ns | 0.68 |
| jumphash.slot_of/1000 | 22.7 ns | 31.8 ns | 0.71 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds jumphash` times them again.

## Licence

ISC, as the crate.
