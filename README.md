# xlibs

Rust crates ported to [Lyren](https://github.com/lyren-lang/lyren), each compared with its original for equal answers and for speed.

| Package | Port of | Covers |
| --- | --- | --- |
| [murmur3](pkgs/murmur3/murmur3.lyr) | murmur3 0.6.1 | `hash32`, `hash128` (x64) over bytes |
| [cobs](pkgs/cobs/cobs.lyr) | cobs 0.5.1 | whole packets with the sentinel 0 |
| [strsim](pkgs/strsim/strsim.lyr) | strsim 0.11.1 | Hamming, Levenshtein, normalized Levenshtein, Jaro, Jaro-Winkler |
| [bs58](pkgs/bs58/bs58.lyr) | bs58 0.5.1 | the Bitcoin alphabet, no checksum |
| [heck](pkgs/heck/heck.lyr) | heck 0.5.0 | all eight cases |

[oracle](pkgs/oracle/oracle.lyr) is the library that compares. It follows roracle of [idealis](https://github.com/mizchi/idealis).

## Use

You need cargo, [pkf](https://github.com/mizchi/pkfire) and pkl. Run everything from the root.

```sh
pkf run boot    # once: fetch the pinned Lyren and build its compiler
pkf run check   # equal answers
pkf run bench   # equal answers, then times
pkf run ci      # layout, types, tests and check
```

To compare some packages only, build with `pkf run check` once, then:

```sh
.work/release/compare/compare bench cobs heck
```

| Exit code | Meaning |
| ---: | --- |
| 0 | all matched |
| 2 | an answer differed |
| 3 | no verdict: an error, an unknown or an invalid answer |
| 64 | wrong usage |

## How it compares

`compare` starts two programs, [reference](reference/src/main.rs) with the crates and [port](compare/port.lyr) with the ports, and sends both the same cases. Each repeats a case as often as asked and reports the time it took, so starting a program is not part of a time.

- An error, an unknown or an invalid answer never counts as a match, not even if both sides give the same one.
- Times are taken only after all cases matched. Every timed round is compared again, and one difference withdraws all times.
- The side that goes first changes with each sample. The speed is the median time of the crate over that of the port, so above 1 the port is faster.

## Known differences

- `heck` finds letters with the general categories L and N. Rust also counts Other_Alphabetic, such as some combining vowel signs, so words with those can split elsewhere. The cases do not cover them.
- `cobs.decode_into` reports where a packet is malformed, the crate how much it had decoded. Only the failure itself is compared.

## Add a port

1. Write `pkgs/<name>/<name>.lyr` and its `.config.lyr`, and copy the licence files of the crate. List the package in `.config.lyr` and `compare/.config.lyr`.
2. Pin the crate with `=` in `reference/Cargo.toml` and answer its operations in `reference/src/main.rs`.
3. Answer the same operations in `compare/ports.lyr` and add cases to `compare/cases.lyr`.
4. Run `pkf run ci`, then `pkf run bench`.

## Licence

MIT, see [LICENSE](LICENSE). Each port follows the licence of its crate, in its own directory: `strsim` is MIT, and `bs58`, `cobs`, `heck` and `murmur3` are MIT or Apache-2.0 at your choice.
