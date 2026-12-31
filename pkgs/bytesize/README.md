# bytesize

Port of [bytesize](https://crates.io/crates/bytesize) 2.9.0: numbers of bytes as people write them

```
let env.deps.bytesize

bytesize.shown bytesize.iec 1 1500000;  // 1.4 MiB
bytesize.parse "1.5 GiB"
```

The number behind the format is how many digits stand behind the point, at most 15. `bytesize.parse` fails with `malformed` where the crate gives an error, and gives the largest number of 64 bits for what is larger, as the crate does.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| bytesize.shown/bytes/1 | 37.6 ns | 12.6 ns | 2.97 |
| bytesize.shown/iec/1 | 86.5 ns | 16.7 ns | 5.16 |
| bytesize.shown/si/3 | 89.4 ns | 21.8 ns | 4.10 |
| bytesize.parse/bytes/7 | 5.31 ns | 5.03 ns | 1.06 |
| bytesize.parse/unit/7 | 10.7 ns | 9.23 ns | 1.17 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds bytesize` times them again.

## Licence

Apache-2.0, as the crate.
