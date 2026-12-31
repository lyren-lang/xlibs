# path_clean

Port of [path-clean](https://crates.io/crates/path-clean) 1.0.1: the shortest path with the same meaning

```
let env.deps.path_clean

path_clean.clean "/home/./ada//src/../docs"  // /home/ada/docs
```

The paths are those of Unix, and nothing is looked up in the file system.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| path_clean.clean/short/1 | 67.6 ns | 46.3 ns | 1.46 |
| path_clean.clean/long/1 | 285 ns | 132 ns | 2.16 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds path_clean` times them again.

## Licence

MIT or Apache-2.0, as the crate.
