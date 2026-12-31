# crc16

Port of [crc16](https://crates.io/crates/crc16) 0.4.0: CRC-16 in 23 kinds

```
let env.deps.crc16

let tables := crc16.prepared crc16.modbus;
crc16.sum (vec.view tables) data
```

The tables come from [crc](../crc), and a sum can not go on from another one as in the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| crc16.arc/16 | 12.5 ns | 6.93 ns | 1.80 |
| crc16.arc/4096 | 7.27 µs | 364 ns | 19.95 |
| crc16.xmodem/4096 | 7.70 µs | 416 ns | 18.51 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds crc16` times them again.

## Licence

MIT, as the crate.
