# json_strip_comments

Port of [json-strip-comments](https://crates.io/crates/json-strip-comments) 3.1.3: JSON with comments and trailing commas made JSON

```
let env.deps.json_strip_comments

json_strip_comments.strip text  // fails with json_strip_comments.malformed
```

Comments and trailing commas become spaces, so that all else keeps its place. The crate changes a text in place, which `strip_in_place` does for a `vec`. `strip` makes a string and checks its UTF-8 again. The reader for streams is not here.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| json_strip_comments.strip/20 | 1.79 µs | 2.48 µs | 0.72 |
| json_strip_comments.strip_in_place/20 | 1.79 µs | 2.30 µs | 0.78 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds json_strip_comments` times them again.

## Licence

Apache-2.0, as the crate.
