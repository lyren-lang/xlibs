# punycode

Port of [punycode](https://crates.io/crates/punycode) 0.4.1: Punycode of RFC 3492, for a label of a host name in other letters than ASCII

```
let env.deps.punycode

punycode.encode "bücher";
punycode.decode "bcher-kva"
```

Both fail with `malformed` where the crate gives an error. They neither add nor take off the `xn--` in front of a label.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| punycode.encode/6 | 95.9 ns | 109 ns | 0.87 |
| punycode.decode/9 | 76.1 ns | 55.8 ns | 1.37 |
| punycode.encode/28 | 967 ns | 884 ns | 1.09 |
| punycode.decode/28 | 467 ns | 439 ns | 1.06 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds punycode` times them again.

## Licence

MIT, as the crate.
