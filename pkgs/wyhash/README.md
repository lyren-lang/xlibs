# wyhash

Port of [wyhash](https://crates.io/crates/wyhash) 0.6.0: the hash in its version final3, its secrets and its random numbers

```
let env.deps.wyhash

let hash       := wyhash.hash 0 wyhash.usual (str.bytes "hello");
let key        := wyhash.make_secret 42;
let (n, state) := wyhash.next 42;
```

The version v1 of the crate, its option `mum32bit` and its hasher that takes the data piece by piece are not here. Neither the hash nor the numbers are fit for cryptography.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| wyhash.hash/8 | 1.63 ns | 1.84 ns | 0.89 |
| wyhash.hash/32 | 1.85 ns | 1.36 ns | 1.36 |
| wyhash.hash/4096 | 120 ns | 123 ns | 0.98 |
| wyhash.next/1000 | 310 ns | 368 ns | 0.84 |
| wyhash.make_secret/1 | 1.74 µs | 2.02 µs | 0.86 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds wyhash` times them again.

## Licence

MIT or Apache 2.0, as the crate.
