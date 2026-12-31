# quoted_printable

Port of [quoted_printable](https://crates.io/crates/quoted_printable) 0.5.2: the encoding of RFC 2045 for the bodies of mails

```
let env.deps.quoted_printable

let out  := quoted_printable.encode data;
let back := quoted_printable.decode (vec.view out);
```

`decode` leaves out bytes that must not be there and takes a wrong escape as it is. `decode_strict` fails with `quoted_printable.malformed` instead. `encode_binary` encodes line ends as well. The crate can take another length of a line than 76, which the port does not.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| quoted_printable.encode/2000 | 2.68 µs | 1.49 µs | 1.80 |
| quoted_printable.decode/2000 | 4.42 µs | 1.48 µs | 2.99 |
| quoted_printable.decode_strict/2000 | 5.50 µs | 2.48 µs | 2.22 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds quoted_printable` times them again.

## Licence

0BSD, as the crate.
