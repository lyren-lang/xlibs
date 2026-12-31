# email_address

Port of [email_address](https://crates.io/crates/email_address) 0.3.1: whether an email address is right, and its parts

```
let env.deps.email_address

let fine := email_address.is_valid "john@example.com";
let made := email_address.parse email_address.usual "John <john@example.com>";
// made.local, made.domain and made.display
let link := email_address.to_uri "john@example.com";  // mailto:john@example.com
```

`parse` fails with an `email_address.problem` that says what is wrong. The options are those of the crate: how many labels the domain needs, and whether IP addresses in brackets, names in front and long local parts are allowed. The crate compares domains without regard to case, which the port leaves to the caller.

## Speed

A speed above 1 is faster than the crate.

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| email_address.is_valid/24 | 113 ns | 60.3 ns | 1.87 |
| email_address.is_valid/name/40 | 125 ns | 138 ns | 0.90 |
| email_address.is_valid/ip/30 | 150 ns | 136 ns | 1.10 |
| email_address.parse/name/40 | 478 ns | 153 ns | 3.12 |
| email_address.to_uri/24 | 245 ns | 75.7 ns | 3.24 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds email_address` times them again.

## Licence

MIT or Apache 2.0, as the crate.
