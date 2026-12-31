# integer_encoding

Port of [integer-encoding](https://crates.io/crates/integer-encoding) 4.1.0: integers with a variable or a fixed number of bytes

```
let env.deps.integer_encoding

integer_encoding.write_var 300 out;
integer_encoding.read_var data;  // some (300, 2)
integer_encoding.write_signed_var (-7) out
```

`read_var_below` takes the greatest number that may come, which stands for the smaller types of the crate. Readers and writers of streams are left out.

## Speed

A speed above 1 is faster than the crate. This port is below the goal of 0.8 and still [to be investigated](../../PERFORMANCE.md#to-be-investigated).

<!-- speed -->
| case | crate | port | speed |
| --- | ---: | ---: | ---: |
| integer_encoding.write_var/128 | 871 ns | 797 ns | 1.09 |
| integer_encoding.write_signed_var/128 | 849 ns | 834 ns | 1.02 |
| integer_encoding.read_var/128 | 265 ns | 383 ns | 0.69 |
| integer_encoding.read_signed_var/128 | 269 ns | 420 ns | 0.64 |

Apple M3 Pro, rustc 1.100.1, Lyren fc3ad461, 2026-12-31.
<!-- /speed -->

`just speeds integer_encoding` times them again.

## Licence

MIT, as the crate.
