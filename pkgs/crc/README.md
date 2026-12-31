# crc

Port of [crc](https://crates.io/crates/crc) 3.4.0: checksums by polynomial division with up to 32 bits

```
let env.deps.crc

let kind := crc.prepared crc.iso_hdlc_32;
crc.checksum kind data
```

Eleven algorithms of the catalogue have names, and `crc.algorithm` makes others out of their parameters. `prepared` computes 16 KB of tables, so keep what it answers. Checksums in pieces and those of 64 and 128 bits are not here.

The speeds are against `Table<16>`, the fastest kind of the crate and not its default.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| crc.iso_hdlc_32/16 | 8.70 ns | 8.23 ns | 1.06 |
| crc.iso_hdlc_32/4096 | 804 ns | 1.10 µs | 0.73 |
| crc.bzip2_32/4096 | 794 ns | 1.09 µs | 0.73 |
| crc.xmodem_16/4096 | 755 ns | 1.09 µs | 0.69 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds crc` times them again.

## Licence

MIT or Apache-2.0, as the crate.
