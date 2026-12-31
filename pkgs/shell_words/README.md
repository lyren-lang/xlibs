# shell_words

Port of [shell-words](https://crates.io/crates/shell-words) 1.1.1: words as a shell reads and quotes them

```
let env.deps.shell_words

shell_words.split "git commit -m 'it works'";
shell_words.quote "it works";
shell_words.join words
```

`shell_words.split` fails with `unclosed` where the crate gives an error. The [port of shlex](../shlex) does the same with other rules for quoting.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| shell_words.split/plain/41 | 243 ns | 123 ns | 1.98 |
| shell_words.split/quoted/42 | 221 ns | 165 ns | 1.33 |
| shell_words.quote/plain/24 | 32.4 ns | 21.9 ns | 1.48 |
| shell_words.quote/quoted/24 | 95.5 ns | 67.7 ns | 1.41 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds shell_words` times them again.

## Licence

MIT or Apache-2.0, as the crate.
