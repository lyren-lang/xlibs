# semver

Port of [semver](https://crates.io/crates/semver) 1.0.28: versions, their order, requirements and matching

```
let env.deps.semver

let v      := semver.parse "1.4.10";
let wanted := semver.parse_requirement ">=1.2.3, <1.8.0";
semver.matches wanted v  // true
```

`semver.malformed` has the offset of the fault, where the crate has a message.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| semver.version/5 | 60.7 ns | 58.2 ns | 1.04 |
| semver.version/pre/27 | 189 ns | 127 ns | 1.49 |
| semver.requirement/15 | 165 ns | 118 ns | 1.40 |
| semver.matches/22 | 51.9 ns | 62.9 ns | 0.83 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds semver` times them again.

## Licence

MIT or Apache-2.0, as the crate.
