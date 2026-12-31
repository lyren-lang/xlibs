# diff

Port of [diff](https://crates.io/crates/diff) 0.1.13: what changed between two texts

```
let env.deps.diff

diff.chars "abc" "axc";    // both (0, 0), left 1, right 1, both (2, 2)
diff.lines "a\nb" "a\nc"
```

The steps have the places of the characters or lines, not the characters or lines themselves. `numbers` compares two rows of `u32`.

The crate fills a table with a number for each pair. The port keeps one bit for each and works on 64 of them at once, as Hyyrö has shown, and finds the same steps.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| diff.chars/200 | 43.2 µs | 18.3 µs | 2.36 |
| diff.lines/400 | 10.8 µs | 8.91 µs | 1.22 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds diff` times them again.

## Licence

MIT or Apache-2.0, as the crate.
