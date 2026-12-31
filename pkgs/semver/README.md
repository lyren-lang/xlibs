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
| semver.version/5 | 69.0 ns | 70.4 ns | 0.98 |
| semver.version/pre/27 | 219 ns | 155 ns | 1.41 |
| semver.requirement/15 | 189 ns | 139 ns | 1.36 |
| semver.matches/22 | 60.0 ns | 78.6 ns | 0.76 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds semver` times them again.

## Licence

MIT or Apache-2.0, as the crate.
