# des

Port of [des](https://crates.io/crates/des) 0.9.0: the block ciphers DES and triple DES, for data that has them already

```
let env.deps.des

let cipher := des.ede key;  // 16 or 24 bytes
des.encrypt_blocks (vec.view cipher) data;
des.decrypt_blocks (vec.view cipher) data;
```

`des.des` takes a key of 8 bytes, and `des.eee` encrypts three times. `des.is_weak` finds the weak keys. New data deserves a newer cipher.

Each block stands for itself, as in the crate, so a mode such as CBC has to come on top. The crate moves the bits of each round one by one, while the port has the result of these moves in its table. Both look up secret values in tables, so the time may depend on the key and the data.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| des.keyed/8 | 248 ns | 239 ns | 1.04 |
| des.encrypt/des/1024 | 24.6 µs | 10.1 µs | 2.43 |
| des.keyed/24 | 806 ns | 593 ns | 1.36 |
| des.encrypt/ede/1024 | 82.3 µs | 27.0 µs | 3.05 |
| des.decrypt/ede/1024 | 83.0 µs | 27.7 µs | 3.00 |
| des.is_weak/24 | 18.3 ns | 9.13 ns | 2.01 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds des` times them again.

## Licence

MIT or Apache 2.0, as the crate.
