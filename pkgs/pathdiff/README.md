# pathdiff

Port of [pathdiff](https://crates.io/crates/pathdiff) 0.2.3: the way from one path to another

```
let env.deps.pathdiff

pathdiff.diff "/home/ada/src" "/home/ada/docs"  // ../src
```

The paths are those of Unix, and nothing is looked up in the file system. The answer is `none` where the crate gives `None`: for a relative path as seen from an absolute one, and for a base that goes up with `..` where the path does not.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| pathdiff.diff/down/1 | 113 ns | 76.5 ns | 1.48 |
| pathdiff.diff/across/4 | 267 ns | 146 ns | 1.83 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds pathdiff` times them again.

## Licence

MIT or Apache-2.0, as the crate.
