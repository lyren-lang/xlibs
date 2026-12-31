# crc

Port of [crc](https://crates.io/crates/crc) 3.4.0: checksums by polynomial division with up to 32 bits

```
let env.deps.crc

let kind := crc.prepared crc.iso_hdlc_32;
crc.checksum (vec.view kind) data
```

Eleven algorithms of the catalogue have names, and `crc.algorithm` makes others out of their parameters. `prepared` computes 16 KB of tables, so keep what it answers. Checksums in pieces and those of 64 and 128 bits are not here.

From 1024 bytes on, most of the data goes away with `xor` on vectors before the tables see the rest. This works for the polynomials of the named algorithms. Others use the tables alone.

The speeds are against `Table<16>`, the fastest kind of the crate and not its default.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| crc.iso_hdlc_32/16 | 8.05 ns | 6.66 ns | 1.21 |
| crc.iso_hdlc_32/4096 | 795 ns | 404 ns | 1.97 |
| crc.bzip2_32/4096 | 783 ns | 406 ns | 1.93 |
| crc.xmodem_16/4096 | 730 ns | 409 ns | 1.78 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds crc` times them again.

## Licence

MIT or Apache-2.0, as the crate.
