# xlibs

Rust crates ported to [Lyren](https://github.com/lyren-lang/lyren), each compared with its original for equal answers and for speed.

| Package | Port of | Covers |
| --- | --- | --- |
| [murmur3](pkgs/murmur3/murmur3.lyr) | murmur3 0.6.1 | `hash32`, `hash128` (x64) over bytes |
| [cobs](pkgs/cobs/cobs.lyr) | cobs 0.5.1 | whole packets with the sentinel 0 |
| [strsim](pkgs/strsim/strsim.lyr) | strsim 0.11.1 | Hamming, Levenshtein, normalized Levenshtein, Jaro, Jaro-Winkler |
| [bs58](pkgs/bs58/bs58.lyr) | bs58 0.5.1 | the Bitcoin alphabet, no checksum |
| [heck](pkgs/heck/heck.lyr) | heck 0.5.0 | all eight cases |
| [xxhash](pkgs/xxhash/xxhash.lyr) | xxhash-rust 0.8.21 | `xxh32`, `xxh64` over bytes |
| [siphash](pkgs/siphash/siphash.lyr) | siphasher 1.0.6 | `sip13`, `sip24` with 64 bits over bytes |
| [shlex](pkgs/shlex/shlex.lyr) | shlex 2.0.1 | `split`, `quote`, `join` of UTF-8 text |
| [semver](pkgs/semver/semver.lyr) | semver 1.0.28 | versions, their order, requirements and matching |

[oracle](pkgs/oracle/oracle.lyr) is the library that compares. It follows roracle of [idealis](https://github.com/mizchi/idealis).

## Use

You need cargo and [just](https://github.com/casey/just). Run everything from the root.

```sh
just boot    # once: fetch the pinned Lyren and build its compiler
just check   # equal answers
just bench   # equal answers, then times
just ci      # layout, types, tests and check
```

To compare some packages only, name them: `just bench cobs heck`.

`just hooks` makes `git push` look for secrets first, which needs `pnpm install`. With mise, entering the directory runs `just hooks` for you.

`compare` ends with one of these codes. `just` passes them on.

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
- `semver` and `shlex` report the offset of a fault, the crates a message or nothing. Here too only the failure is compared.

## Add a port

1. Write `pkgs/<name>/<name>.lyr` and its `.config.lyr`, and copy the licence files of the crate. List the package in `.config.lyr` and `compare/.config.lyr`.
2. Pin the crate with `=` in `reference/Cargo.toml` and answer its operations in `reference/src/main.rs`.
3. Answer the same operations in `compare/ports.lyr` and add cases to `compare/cases.lyr`.
4. Run `just ci`, then `just bench`.

## Licence

MIT, see [LICENSE](LICENSE). Each port follows the licence of its crate, in its own directory: `strsim` is MIT, `xxhash` is BSL-1.0, and the others are MIT or Apache-2.0 at your choice.
