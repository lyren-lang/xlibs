# urlencoding

Port of [urlencoding](https://crates.io/crates/urlencoding) 2.1.3: percent-encoding for parts of a URL

```
let env.deps.urlencoding

urlencoding.encode "a b&c";      // "a%20b%26c"
urlencoding.decode "a%20b%26c"   // some "a b&c"
```

`encode_binary` and `decode_binary` take bytes. The port returns a new string or `vec` in all cases, where the crate gives back the input if nothing changes.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| urlencoding.encode/text/1 | 109 ns | 92.4 ns | 1.18 |
| urlencoding.encode/plain/1 | 52.7 ns | 44.2 ns | 1.19 |
| urlencoding.decode/text/1 | 76.6 ns | 75.6 ns | 1.01 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds urlencoding` times them again.

## Licence

MIT, as the crate.
