# roff

Port of [roff](https://crates.io/crates/roff) 1.1.1: man pages and other texts in ROFF

```
let env.deps.roff

let page := mut (roff.new_page ());
roff.control "TH" page;
roff.argument "CORRUPT" page;
roff.argument "1" page;
roff.end_line page;
roff.bold "corrupt" page;
roff.roman " - modify files" page;
roff.end_line page;
let text := roff.view page;
```

The port writes each part at once and keeps no list of lines, so the calls have to come in the order of the page. `roff.new_part` starts a text without the lines that make apostrophes look right, as `to_roff` does in the crate.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| roff.render/84 | 917 ns | 145 ns | 6.31 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds roff` times them again.

## Licence

MIT or Apache 2.0, as the crate.
