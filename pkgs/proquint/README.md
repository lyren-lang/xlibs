# proquint

Port of [proquint](https://crates.io/crates/proquint) 0.1.0: numbers as words that can be spoken

```
let env.deps.proquint

proquint.write32 0x7f000001;  // lusab-babad
proquint.read32 "lusab-babad"
```

There are functions for 16, 32 and 64 bits. The crate also takes IPv4 addresses, which are numbers of 32 bits here. All characters that are no letter of such a word are skipped, as in the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| proquint.write32/1 | 32.2 ns | 9.14 ns | 3.53 |
| proquint.write64/1 | 56.6 ns | 12.9 ns | 4.37 |
| proquint.read32/1 | 18.1 ns | 6.47 ns | 2.80 |
| proquint.read64/1 | 37.8 ns | 13.6 ns | 2.77 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds proquint` times them again.

## Licence

BSD-3-Clause, as the crate.
