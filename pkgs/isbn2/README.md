# isbn2

Port of [isbn2](https://crates.io/crates/isbn2) 0.4.0: International Standard Book Numbers

```
let env.deps.isbn2

// for n of some n from isbn2.parse "9783161484100"
isbn2.hyphenate n;             // some "978-3-16-148410-0"
isbn2.registration_group n     // some "German language"
```

`to_isbn10` and `to_isbn13` turn one kind into the other and `text_of` writes the digits. `none` stands for all errors.

The port has the ranges of 18 December 2020 that come with the crate. Numbers that the agency has given out since then may have no hyphens.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| isbn2.hyphenate/1 | 41.3 ns | 57.0 ns | 0.72 |
| isbn2.group/1 | 37.6 ns | 41.9 ns | 0.90 |
| isbn2.to_isbn10/1 | 37.9 ns | 41.8 ns | 0.91 |
| isbn2.to_isbn13/1 | 39.0 ns | 43.2 ns | 0.90 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds isbn2` times them again.

## Licence

MIT, as the crate.
