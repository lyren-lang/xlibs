# xlibs

Rust crates ported to [Lyren](https://github.com/lyren-lang/lyren), each compared with its original for equal answers and for speed.

A speed is the time of the crate over that of the port, so above 1 the port is faster. The table has the slowest and the fastest case of each package. Its README has all of them, and the machine.

<!-- speed -->
| Package | Port of | Covers | Speed |
| --- | --- | --- | ---: |
| [adler2](pkgs/adler2) | [adler2](https://crates.io/crates/adler2) 2.0.1 | Adler-32 over bytes | 1.92 to 2.33 |
| [adler32](pkgs/adler32) | [adler32](https://crates.io/crates/adler32) 1.2.0 | Adler-32 that can also drop bytes | 0.94 to 4.31 |
| [ascii85](pkgs/ascii85) | [ascii85](https://crates.io/crates/ascii85) 0.2.1 | Ascii85 between `<~` and `~>` | 0.84 to 2.79 |
| [base16ct](pkgs/base16ct) | [base16ct](https://crates.io/crates/base16ct) 1.0.0 | Base16 without tables or branches on the data | 0.42 to 2.51 |
| [base32](pkgs/base32) | [base32](https://crates.io/crates/base32) 1.0.0 | Base32 of RFC 4648 with and without padding, of Crockford, z-base-32 and Nix | 1.06 to 2.57 |
| [base45](pkgs/base45) | [base45](https://crates.io/crates/base45) 3.2.0 | Base45 of RFC 9285, as QR codes hold it | 0.83 to 11.71 |
| [base62](pkgs/base62) | [base62](https://crates.io/crates/base62) 2.3.0 | numbers of up to 64 bits with 62 letters | 0.86 to 1.01 |
| [bech32](pkgs/bech32) | [bech32](https://crates.io/crates/bech32) 0.12.0 | Bech32 and Bech32m | 1.22 to 1.41 |
| [blowfish](pkgs/blowfish) | [blowfish](https://crates.io/crates/blowfish) 0.10.0 | the block cipher Blowfish | 0.80 to 0.81 |
| [bs58](pkgs/bs58) | [bs58](https://crates.io/crates/bs58) 0.5.1 | the Bitcoin alphabet without a checksum | 2.33 to 10.43 |
| [bytesize](pkgs/bytesize) | [bytesize](https://crates.io/crates/bytesize) 2.9.0 | numbers of bytes as people write them | 1.06 to 5.16 |
| [cesu8](pkgs/cesu8) | [cesu8](https://crates.io/crates/cesu8) 1.1.0 | CESU-8 and the modified UTF-8 of Java | 1.04 to 4.41 |
| [cityhash](pkgs/cityhash) | [cityhash-rs](https://crates.io/crates/cityhash-rs) 1.0.1 | CityHash with 128 bits in the versions 1.0.2, 1.0.3 and 1.1.0 | 0.85 to 0.91 |
| [cobs](pkgs/cobs) | [cobs](https://crates.io/crates/cobs) 0.5.1 | whole packets with the sentinel 0 | 1.57 to 9.97 |
| [color_quant](pkgs/color_quant) | [color_quant](https://crates.io/crates/color_quant) 1.1.0 | fewer colours for an image with the network NeuQuant | 0.71 to 1.22 |
| [content_inspector](pkgs/content_inspector) | [content_inspector](https://crates.io/crates/content_inspector) 0.2.4 | whether data is text or binary | 0.45 to 0.54 |
| [crc](pkgs/crc) | [crc](https://crates.io/crates/crc) 3.4.0 | checksums by polynomial division with up to 32 bits | 1.21 to 1.97 |
| [crc16](pkgs/crc16) | [crc16](https://crates.io/crates/crc16) 0.4.0 | CRC-16 in 23 kinds | 1.80 to 19.95 |
| [csv_core](pkgs/csv_core) | [csv-core](https://crates.io/crates/csv-core) 0.1.13 | reading and writing comma-separated values | 2.55 to 4.35 |
| [data_url](pkgs/data_url) | [data-url](https://crates.io/crates/data-url) 0.3.2 | the type and the bytes of `data:` URLs, by the rules of browsers | 1.03 to 4.41 |
| [des](pkgs/des) | [des](https://crates.io/crates/des) 0.9.0 | the block ciphers DES and triple DES, for data that has them already | 1.04 to 3.05 |
| [diff](pkgs/diff) | [diff](https://crates.io/crates/diff) 0.1.13 | what changed between two texts | 1.22 to 2.36 |
| [email_address](pkgs/email_address) | [email_address](https://crates.io/crates/email_address) 0.3.1 | whether an email address is right, and its parts | 0.90 to 3.24 |
| [fast_glob](pkgs/fast_glob) | [fast-glob](https://crates.io/crates/fast-glob) 1.1.2 | paths that fit a pattern | 0.70 to 1.01 |
| [fast_hilbert](pkgs/fast_hilbert) | [fast_hilbert](https://crates.io/crates/fast_hilbert) 2.1.0 | places on the Hilbert curve | 0.90 to 0.99 |
| [fastrand](pkgs/fastrand) | [fastrand](https://crates.io/crates/fastrand) 2.5.0 | fast random numbers of the generator wyrand | 0.76 to 1.11 |
| [fletcher](pkgs/fletcher) | [fletcher](https://crates.io/crates/fletcher) 1.0.0 | the checksums Fletcher-16, Fletcher-32 and Fletcher-64 | 0.89 to 1.11 |
| [fnv](pkgs/fnv) | [fnv](https://crates.io/crates/fnv) 1.0.7 | FNV-1a with 64 bits over bytes | 1.00 to 1.03 |
| [gcd](pkgs/gcd) | [gcd](https://crates.io/crates/gcd) 2.3.0 | the greatest common divisor | 0.86 to 0.88 |
| [geohash](pkgs/geohash) | [geohash](https://crates.io/crates/geohash) 0.13.2 | geohashes, the areas they name and their neighbours | 0.83 to 3.28 |
| [gray_codes](pkgs/gray_codes) | [gray-codes](https://crates.io/crates/gray-codes) 0.1.1 | codes in which neighbours differ in one bit | 0.94 to 0.97 |
| [hamming](pkgs/hamming) | [hamming](https://crates.io/crates/hamming) 0.1.3 | how many bits are set or differ in bytes | 0.98 to 1.04 |
| [heck](pkgs/heck) | [heck](https://crates.io/crates/heck) 0.5.0 | all eight cases | 0.93 to 1.61 |
| [http_range_header](pkgs/http_range_header) | [http-range-header](https://crates.io/crates/http-range-header) 1.1.0 | the ranges that the HTTP header Range asks for | 1.43 to 2.91 |
| [httpdate](pkgs/httpdate) | [httpdate](https://crates.io/crates/httpdate) 1.0.4 | the dates of HTTP | 1.87 to 2.37 |
| [humansize](pkgs/humansize) | [humansize](https://crates.io/crates/humansize) 2.1.3 | sizes of files for people | 1.39 to 2.40 |
| [humantime](pkgs/humantime) | [humantime](https://crates.io/crates/humantime) 2.4.0 | durations as people write them | 0.83 to 2.18 |
| [iban_validate](pkgs/iban_validate) | [iban_validate](https://crates.io/crates/iban_validate) 5.0.1 | international bank account numbers | 1.64 to 2.11 |
| [idea](pkgs/idea) | [idea](https://crates.io/crates/idea) 0.6.0 | the block cipher IDEA, for data that has it already | 0.99 to 1.14 |
| [idealis_semantics](pkgs/idealis_semantics) | [idealis-semantics](https://github.com/mizchi/idealis/tree/2a0d17f8f624f8ccb9edbab6db85a85043dccba6/crates/idealis-semantics) at `2a0d17f` | what a model in the language of Idealis means, as an evaluator that works on its values, finds paths to what it is asked for and takes the steps of a run again | 0.93 to 22.55 |
| [integer_encoding](pkgs/integer_encoding) | [integer-encoding](https://crates.io/crates/integer-encoding) 4.1.0 | integers with a variable or a fixed number of bytes | 0.64 to 1.09 |
| [isbn2](pkgs/isbn2) | [isbn2](https://crates.io/crates/isbn2) 0.4.0 | International Standard Book Numbers | 0.72 to 0.91 |
| [iso8601](pkgs/iso8601) | [iso8601](https://crates.io/crates/iso8601) 0.6.6 | dates, times and durations of ISO 8601 | 1.65 to 4.22 |
| [json_strip_comments](pkgs/json_strip_comments) | [json-strip-comments](https://crates.io/crates/json-strip-comments) 3.1.3 | JSON with comments and trailing commas made JSON | 0.80 to 0.88 |
| [jumphash](pkgs/jumphash) | [jumphash](https://crates.io/crates/jumphash) 0.1.10 | jump consistent hashing | 0.66 to 0.71 |
| [leb128](pkgs/leb128) | [leb128](https://crates.io/crates/leb128) 0.2.7 | numbers in groups of 7 bits, with a sign or without, as DWARF and WebAssembly have them | 0.84 to 2.77 |
| [luhn](pkgs/luhn) | [luhn](https://crates.io/crates/luhn) 1.0.2 | the check digit of card numbers and ISIN codes | 2.12 to 4.23 |
| [md2](pkgs/md2) | [md2](https://crates.io/crates/md2) 0.11.0 | the digest MD2, for data that has it already | 0.87 to 0.88 |
| [md4](pkgs/md4) | [md4](https://crates.io/crates/md4) 0.11.0 | the digest MD4, for data that has it already | 0.83 to 0.84 |
| [md5](pkgs/md5) | [md-5](https://crates.io/crates/md-5) 0.11.0 | MD5 over bytes | 0.84 to 0.87 |
| [metrohash](pkgs/metrohash) | [metrohash](https://crates.io/crates/metrohash) 1.0.7 | MetroHash of 64 and of 128 bits | 1.00 to 1.02 |
| [murmur3](pkgs/murmur3) | [murmur3](https://crates.io/crates/murmur3) 0.6.1 | `hash32` and `hash128` (x64) over bytes | 1.61 to 4.33 |
| [murmurhash32](pkgs/murmurhash32) | [murmurhash32](https://crates.io/crates/murmurhash32) 0.4.0 | MurmurHash2 and MurmurHash3 with 32 bits | 0.99 to 1.10 |
| [natord](pkgs/natord) | [natord](https://crates.io/crates/natord) 1.0.9 | the order of names with numbers in them | 0.82 to 1.00 |
| [num_format](pkgs/num_format) | [num-format](https://crates.io/crates/num-format) 0.4.4 | whole numbers with separators between groups of digits | 1.35 to 1.43 |
| [oorandom](pkgs/oorandom) | [oorandom](https://crates.io/crates/oorandom) 11.1.5 | small generators of random numbers with 32 and 64 bits | 0.83 to 0.89 |
| [path_clean](pkgs/path_clean) | [path-clean](https://crates.io/crates/path-clean) 1.0.1 | the shortest path with the same meaning | 1.46 to 2.16 |
| [pathdiff](pkgs/pathdiff) | [pathdiff](https://crates.io/crates/pathdiff) 0.2.3 | the way from one path to another | 1.48 to 1.83 |
| [permutation](pkgs/permutation) | [permutation](https://crates.io/crates/permutation) 0.4.1 | orders of a list as values of their own | 0.47 to 0.70 |
| [polyline](pkgs/polyline) | [polyline](https://crates.io/crates/polyline) 0.11.0 | encoded polylines as Google Maps has them | 0.83 to 0.89 |
| [pretty_hex](pkgs/pretty_hex) | [pretty-hex](https://crates.io/crates/pretty-hex) 0.5.2 | bytes as a table of hexadecimal digits | 1.34 to 1.88 |
| [primal_check](pkgs/primal_check) | [primal-check](https://crates.io/crates/primal-check) 0.3.4 | whether a number of 64 bits is prime, or a power | 0.98 to 11.55 |
| [proquint](pkgs/proquint) | [proquint](https://crates.io/crates/proquint) 0.1.0 | numbers as words that can be spoken | 2.77 to 4.37 |
| [punycode](pkgs/punycode) | [punycode](https://crates.io/crates/punycode) 0.4.1 | Punycode of RFC 3492, for a label of a host name in other letters than ASCII | 0.87 to 1.37 |
| [qoi](pkgs/qoi) | [qoi](https://crates.io/crates/qoi) 0.4.1 | pictures in the format QOI | 0.67 to 0.90 |
| [quoted_printable](pkgs/quoted_printable) | [quoted_printable](https://crates.io/crates/quoted_printable) 0.5.2 | the encoding of RFC 2045 for the bodies of mails | 1.80 to 2.99 |
| [ralloy](pkgs/ralloy) | [ralloy](https://github.com/mizchi/idealis/tree/2a0d17f8f624f8ccb9edbab6db85a85043dccba6/crates/ralloy) at `2a0d17f` | whether a model in the language of Alloy has an instance within its scopes, or a counterexample to what it asserts | 1.87 to 9.24 |
| [rand_pcg](pkgs/rand_pcg) | [rand_pcg](https://crates.io/crates/rand_pcg) 0.10.3 | the generator PCG32 | 0.85 to 1.27 |
| [rand_xorshift](pkgs/rand_xorshift) | [rand_xorshift](https://crates.io/crates/rand_xorshift) 0.5.0 | the generator Xorshift with 128 bits | 0.96 to 0.96 |
| [rand_xoshiro](pkgs/rand_xoshiro) | [rand_xoshiro](https://crates.io/crates/rand_xoshiro) 0.8.2 | the generators xoshiro256++, xoshiro256** and xoshiro256+ | 1.01 to 1.04 |
| [rc4](pkgs/rc4) | [rc4](https://crates.io/crates/rc4) 0.2.0 | the stream cipher RC4, for data that has it already | 0.72 to 0.80 |
| [ripemd](pkgs/ripemd) | [ripemd](https://crates.io/crates/ripemd) 0.2.0 | RIPEMD-160 over bytes | 1.36 to 1.37 |
| [rle_decode_fast](pkgs/rle_decode_fast) | [rle-decode-fast](https://crates.io/crates/rle-decode-fast) 1.0.3 | repeating what stands in a buffer, for decoders of LZ77 | 0.81 to 2.07 |
| [rlp](pkgs/rlp) | [rlp](https://crates.io/crates/rlp) 0.6.1 | the Recursive Length Prefix of Ethereum | 1.27 to 1.97 |
| [roff](pkgs/roff) | [roff](https://crates.io/crates/roff) 1.1.1 | man pages and other texts in ROFF | 6.31 to 6.31 |
| [roman](pkgs/roman) | [roman](https://crates.io/crates/roman) 0.2.2 | Roman numerals from 1 to 3999 | 4.73 to 7.80 |
| [rprob](pkgs/rprob) | [rprob](https://github.com/mizchi/idealis/tree/2a0d17f8f624f8ccb9edbab6db85a85043dccba6/crates/rprob) at `2a0d17f` | explores all states of a model in the language of Idealis that can be reached, and says which of its properties hold | 0.93 to 3.32 |
| [rustc_hash](pkgs/rustc_hash) | [rustc-hash](https://crates.io/crates/rustc-hash) 2.1.5 | the fast hash of the tables in the Rust compiler | 0.75 to 0.98 |
| [salsa20](pkgs/salsa20) | [salsa20](https://crates.io/crates/salsa20) 0.11.0 | Salsa20 with 20 rounds from the start of the stream | 0.85 to 1.12 |
| [sat](pkgs/sat) | [batsat](https://crates.io/crates/batsat) 0.6.0 | whether clauses can all hold, and values for which they do | 1.31 to 33.01 |
| [seahash](pkgs/seahash) | [seahash](https://crates.io/crates/seahash) 4.1.0 | `hash` and `hash_seeded` over bytes | 0.81 to 0.92 |
| [semver](pkgs/semver) | [semver](https://crates.io/crates/semver) 1.0.28 | versions, their order, requirements and matching | 0.83 to 1.49 |
| [sha1_smol](pkgs/sha1_smol) | [sha1_smol](https://crates.io/crates/sha1_smol) 1.0.1 | the digest SHA-1, for data that has it already | 0.83 to 0.83 |
| [sha2](pkgs/sha2) | [sha2](https://crates.io/crates/sha2) 0.11.3 | SHA-256 over bytes | 0.09 to 0.13 |
| [shell_escape](pkgs/shell_escape) | [shell-escape](https://crates.io/crates/shell-escape) 0.1.5 | arguments as a shell takes them back | 1.27 to 2.03 |
| [shell_words](pkgs/shell_words) | [shell-words](https://crates.io/crates/shell-words) 1.1.1 | words as a shell reads and quotes them | 1.33 to 1.98 |
| [shlex](pkgs/shlex) | [shlex](https://crates.io/crates/shlex) 2.0.1 | `split`, `quote` and `join` of UTF-8 text | 0.92 to 1.80 |
| [siphash](pkgs/siphash) | [siphasher](https://crates.io/crates/siphasher) 1.0.6 | `sip13` and `sip24` with 64 bits over bytes | 0.85 to 1.30 |
| [sm3](pkgs/sm3) | [sm3](https://crates.io/crates/sm3) 0.5.0 | the digest SM3 of GB/T 32905 | 0.94 to 0.97 |
| [smt](pkgs/smt) | [rusmt](https://github.com/mizchi/idealis/tree/d8690fe2e47ef09913b6c0ef442cf2e0f7df1ff9/crates/rusmt) at `d8690fe` | whether a formula of SMT-LIB over truth values and linear integers can hold, and values for which it does | 4.05 to 5.33 |
| [snap](pkgs/snap) | [snap](https://crates.io/crates/snap) 1.1.2 | the raw format of Snappy | 0.72 to 1.56 |
| [strsim](pkgs/strsim) | [strsim](https://crates.io/crates/strsim) 0.11.1 | Hamming, Levenshtein, normalized Levenshtein, Jaro and Jaro-Winkler | 0.91 to 7.84 |
| [termtree](pkgs/termtree) | [termtree](https://crates.io/crates/termtree) 1.0.0 | trees drawn with lines | 1.01 to 1.45 |
| [tiny_keccak](pkgs/tiny_keccak) | [tiny-keccak](https://crates.io/crates/tiny-keccak) 2.0.2 | SHA-3, SHAKE and Keccak | 0.62 to 0.74 |
| [twofish](pkgs/twofish) | [twofish](https://crates.io/crates/twofish) 0.8.0 | the block cipher Twofish | 1.11 to 69.94 |
| [ulid](pkgs/ulid) | [ulid](https://crates.io/crates/ulid) 3.0.0 | texts and parts of ULIDs | 0.90 to 1.18 |
| [unescaper](pkgs/unescaper) | [unescaper](https://crates.io/crates/unescaper) 0.2.0 | texts with escapes behind a backslash | 2.30 to 26.14 |
| [unindent](pkgs/unindent) | [unindent](https://crates.io/crates/unindent) 0.2.5 | the common indentation off a text of several lines | 0.98 to 1.24 |
| [unit_prefix](pkgs/unit_prefix) | [unit-prefix](https://crates.io/crates/unit-prefix) 0.5.2 | numbers with a prefix such as kilo or kibi | 0.21 to 0.72 |
| [unsigned_varint](pkgs/unsigned_varint) | [unsigned-varint](https://crates.io/crates/unsigned-varint) 0.8.0 | numbers in groups of 7 bits, as Multiformats has them | 0.85 to 1.20 |
| [urlencoding](pkgs/urlencoding) | [urlencoding](https://crates.io/crates/urlencoding) 2.1.3 | percent-encoding for parts of a URL | 1.01 to 1.19 |
| [version_compare](pkgs/version_compare) | [version-compare](https://crates.io/crates/version-compare) 0.2.2 | the order of version numbers | 2.73 to 3.24 |
| [vlq](pkgs/vlq) | [vlq](https://crates.io/crates/vlq) 0.5.1 | numbers in the letters of Base64, as source maps have them | 0.80 to 1.14 |
| [wildmatch](pkgs/wildmatch) | [wildmatch](https://crates.io/crates/wildmatch) 2.7.0 | `*` and `?` in UTF-8 text | 1.42 to 1.67 |
| [wyhash](pkgs/wyhash) | [wyhash](https://crates.io/crates/wyhash) 0.6.0 | the hash in its version final3, its secrets and its random numbers | 0.84 to 1.36 |
| [xtea](pkgs/xtea) | [xtea](https://crates.io/crates/xtea) 0.1.0 | the block cipher XTEA | 0.93 to 1.31 |
| [xxhash](pkgs/xxhash) | [xxhash-rust](https://crates.io/crates/xxhash-rust) 0.8.21 | `xxh32` and `xxh64` over bytes | 0.65 to 1.31 |
| [y4m](pkgs/y4m) | [y4m](https://crates.io/crates/y4m) 0.8.0 | uncompressed video in YUV4MPEG2 | 1.85 to 3.72 |
| [z85](pkgs/z85) | [z85](https://crates.io/crates/z85) 3.0.7 | Base85 of ZeroMQ, with the padding of the crate | 0.84 to 1.30 |
| [zorder](pkgs/zorder) | [zorder](https://crates.io/crates/zorder) 0.2.2 | places on the Z-order curve | 0.82 to 1.05 |
<!-- /speed -->

## To be investigated

These cases are below the goal of 0.8, the slowest first. [PERFORMANCE.md](PERFORMANCE.md) says what is known about them. `just speeds` keeps the list up to date.

<!-- slow -->
| Case | Speed |
| --- | ---: |
| [sha2.sha256/64](pkgs/sha2) | 0.09 |
| [sha2.sha256/4096](pkgs/sha2) | 0.13 |
| [unit_prefix.binary/8](pkgs/unit_prefix) | 0.21 |
| [unit_prefix.decimal/2](pkgs/unit_prefix) | 0.27 |
| [base16ct.encode_lower/4096](pkgs/base16ct) | 0.42 |
| [content_inspector.is_text/short/40](pkgs/content_inspector) | 0.45 |
| [permutation.sort/1024](pkgs/permutation) | 0.47 |
| [permutation.words/1024](pkgs/permutation) | 0.47 |
| [permutation.compose/512](pkgs/permutation) | 0.53 |
| [content_inspector.is_text/long/1500](pkgs/content_inspector) | 0.54 |
| [tiny_keccak.keccak_256/64](pkgs/tiny_keccak) | 0.62 |
| [base16ct.encode_lower/32](pkgs/base16ct) | 0.63 |
| [integer_encoding.read_signed_var/128](pkgs/integer_encoding) | 0.64 |
| [tiny_keccak.shake128/64](pkgs/tiny_keccak) | 0.65 |
| [unit_prefix.parse/6](pkgs/unit_prefix) | 0.65 |
| [xxhash.xxh32/64](pkgs/xxhash) | 0.65 |
| [jumphash.slot/10](pkgs/jumphash) | 0.66 |
| [permutation.apply/scatter/1024](pkgs/permutation) | 0.67 |
| [qoi.encode/rgba/4096](pkgs/qoi) | 0.67 |
| [jumphash.slot/65536](pkgs/jumphash) | 0.68 |
| [integer_encoding.read_var/128](pkgs/integer_encoding) | 0.69 |
| [fast_glob.glob_match/stars/1](pkgs/fast_glob) | 0.70 |
| [permutation.apply/gather/1024](pkgs/permutation) | 0.70 |
| [color_quant.colours/16/1024](pkgs/color_quant) | 0.71 |
| [jumphash.slot_of/1000](pkgs/jumphash) | 0.71 |
| [isbn2.hyphenate/1](pkgs/isbn2) | 0.72 |
| [qoi.encode/rgb/4096](pkgs/qoi) | 0.72 |
| [rc4.applied/64](pkgs/rc4) | 0.72 |
| [snap.compress/echoes/16384](pkgs/snap) | 0.72 |
| [unit_prefix.parse/8](pkgs/unit_prefix) | 0.72 |
| [tiny_keccak.sha3_256/4096](pkgs/tiny_keccak) | 0.74 |
| [rustc_hash.hash/8](pkgs/rustc_hash) | 0.75 |
| [fastrand.reshuffle/256](pkgs/fastrand) | 0.76 |
| [fast_glob.glob_match/braces/1](pkgs/fast_glob) | 0.77 |
<!-- /slow -->

[kagura_core](pkgs/kagura_core) is no port of a crate. It has random numbers, pathfinding, geometry and 2D physics for games, from the MoonBit engine [kagura](https://github.com/mizchi/kagura), which compares the answers. `just check` and `just bench` leave it out.

[wite](pkgs/wite) is a program. It puts WebAssembly modules and components of different compilers together and makes them smaller. It is from MoonBit too, as is its library [wac](pkgs/wac). `just components` joins guests in Rust, C, MoonBit and Lyren and runs them, where the others are compared with a crate.

[oracle](pkgs/oracle/oracle.lyr) is the library that compares. It follows roracle of [idealis](https://github.com/mizchi/idealis).

## Use

You need cargo and [just](https://github.com/casey/just), and `just components` needs wasm-tools and wasmtime. `mise install` gets all but cargo. Run everything from the root.

```sh
just boot    # once: fetch the pinned Lyren and build its compiler
just check   # equal answers
just bench   # equal answers, then times
just speeds  # bench, and write the times into the READMEs
just wite    # build the program for WebAssembly components
just ci      # layout, types, tests, components, check and soundness, as on GitHub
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

`compare` starts two programs, [reference](reference/src/main.rs) with the crates and the one of the package in [compare](compare), such as [cobs](compare/cobs.lyr), and sends both the same cases. The program of the package makes the cases too. Each repeats a case as often as asked and reports the time it took, so starting a program is not part of a time.

- An error, an unknown or an invalid answer never counts as a match, not even if both sides give the same one.
- Times are taken only after all cases matched. Every timed round is compared again, and one difference withdraws all times.
- The side that goes first changes with each sample. The speed is the median time of the crate over that of the port, so above 1 the port is faster.

## Is the checker right?

The dependent types of Lyren let a program state what a term means and prove it. [proofs](proofs) does so for the terms of an SMT solver: a term carries its sort and its variables in its type, and `eval` gives its value. `negate` moves a "not" into a term, as the [solver](pkgs/smt) does, and [negate_law](proofs/smt_negation_law.lyr) proves for all terms that this turns the value around. These laws are about other steps of a solver:

- [fold_law](proofs/smt_folding_law.lyr): computing what is known without the variables keeps the value of a term.
- [smt_clauses_law](proofs/smt_clauses_law.lyr): the clauses that Tseitin's method makes for a formula can hold together with its literal if and only if the formula can.
- [used_say and used_hold](proofs/smt_used_clauses.lyr): the same with only the clauses for the ways in which a formula is used, as Plaisted and Greenbaum make them. An atom that is used in one way does not bind the numbers if it has the other value.
- [cycle_law](proofs/smt_cycles.lyr): no whole numbers keep to constraints on differences that form a cycle below zero. This is why the solver may answer that they cannot hold together.
- [refuted_law](proofs/sat_refutation_law.lyr): if a [checker](proofs/sat_refutation.lyr) takes the reasons that a SAT solver gives, no values make all clauses hold.
- [core_law](proofs/smt_formula.lyr): a formula with "or", "=>", "xor", "=" and "ite" keeps its value when only "not" and "and" are left.
- [no_solution](proofs/smt_formula_law.lyr): if clauses made of a formula and cycles of its [differences](proofs/smt_refutation_law.lyr) together have a refutation, no values make the formula hold.
- [gathered_law](proofs/smt_sums.lyr): gathering a linear sum into one factor for each variable keeps its value.

But for `refuted_law` and `no_solution`, they are about small models of these steps and not about the code of the port. Only `cycle_law` and `no_solution` have numbers below zero, and none has the 64-bit limit of the solver. `smt_used_clauses` has gates with two parts, and those of the solver can have more. Nothing here says that the solver finds each cycle.

`refuted_law` is about single answers of the [solver](pkgs/sat). `just refute proofs/pigeons.cnf` has it solve a file and turns its reasons into a proof in Lyren that no values fit. A fault in the solver can then only lead to no proof.

`just refute proofs/jobs.smt2` does the same for a formula of SMT-LIB over truth values and differences of whole numbers. It does not record what [smt](pkgs/smt) does: a [reader](reference/src/refute/formula.rs) of its own gives the formula, [another part](reference/src/refute/clauses.rs) makes clauses, and a [third one](reference/src/refute/cycles.rs) looks for cycles below zero until the SAT solver finds no more values. The last theorem is about the formula and not about the clauses: the checker has to take each clause, each cycle and each reason. So a proof also confirms an answer of `smt` without trust in it. What remains to be trusted is that the formula in the proof is that of the file, with sums already gathered and `<` and `=` written with "at most". On 797 random formulas the answers were those of `smt` and of the crate, and all 334 without a solution got a proof.

The meaning of [TLA+](https://lamport.azurewebsites.net/tla/tla.html) can be written in the same way. [tla](proofs/tla.lyr) does not read TLA+ files. It defines the temporal logic of actions in Lyren: a behaviour is a function from `nat` to states, a formula is a proposition about a behaviour, and `[]`, `<>`, `~>`, `[A]_v`, `<<A>>_v`, `ENABLED`, `WF_v` and `SF_v` are functions on formulas and actions. A specification is then a type, and a proof of `Spec => []Inv` is a program of that type. The states can have any type, where TLA+ has sets without types. These rules hold for all specifications:

- [invariant](proofs/tla.lyr): the rule INV1, that what holds at first and is kept by each step always holds.
- [stutters](proofs/tla.lyr): a specification `Init /\ [][Next]_v` still holds if states are repeated.
- [implements](proofs/tla.lyr): a mapping of states that takes steps to steps, or to none, takes behaviours of one specification to behaviours of the other.
- [fair_step](proofs/tla_liveness.lyr): the rule WF1, by which weak fairness makes something happen. It assumes excluded middle, which Lyren does not have, as an input.
- [strong_step](proofs/tla_liveness.lyr): the rule SF1, the same for strong fairness, where a step only has to be possible again and again.
- [certified_law](proofs/tla_checked.lyr): if a model checker takes a list of states, the invariant always holds.

[tla_die_hard](proofs/tla_die_hard.lyr) checks the 16 states of the jugs from the film "Die Hard 3" and has a behaviour that gets to 4 gallons. [tla_examples](proofs/tla_examples.lyr) has a countdown that ends if it is fair, and a clock that implements a simpler one. [tla_strong_fairness](proofs/tla_strong_fairness.lyr) has a door that keeps opening and shutting, which one gets through if that is strongly fair.

[tla_commit](proofs/tla_commit.lyr) is the specification TCommit of a transaction and [tla_two_phase](proofs/tla_two_phase.lyr) is two-phase commit, both for any type of resource managers. [two_phase_implements](proofs/tla_two_phase_law.lyr) proves that the second one implements the first, so no manager aborts while another one commits.

Lyren has a part of this in its own types. The second condition of a [refinement](https://github.com/lyren-lang/lyren/blob/main/lyren/elaborate/transitions.md) says which value may follow another one in the same place, and each write needs a proof of it. [place_law](proofs/tla_places.lyr) proves what such a type means: whatever a program does, the values of the place are a behaviour of `Init /\ [][Next]_x`. [may_rest](proofs/tla_places.lyr) proves what it cannot mean: a program that never writes has every such type, so none of them says that something happens. [tests/two_phase](tests/two_phase.lyr) is two-phase commit for two managers as the type of a place, and [two_phase_keeps](proofs/tla_two_phase_program.lyr) proves that no program with this place breaks TCommit. This is about the conditions in the type. It trusts that Lyren asks for them at each write, and that the table in the test is the one in the proof.

`just soundness` uses them to test Lyren itself. [soundness](reference/src/bin/soundness.rs) draws statements about terms and about what `negate` and `fold` make of them, about clauses, chains of differences, refutations by the solver, temporal formulas over one behaviour and answers of the model checker, and an evaluator of its own in Rust says which ones hold. The checker has to refuse all others. Each wrong statement has a twin that differs only in the fault and that the checker has to accept, unless it is too large, since a refusal for another reason would show nothing. So far no wrong statement got through.

## Use a package

Each directory below `pkgs` is a package that another project can use. Name it in the `.config.lyr` at the root of that project, with the whole name of a commit here:

```lyren
let env.s0.mem.(bytes)
let env.std.build.(git, member, native, profile, workspace)

let xlibs : bytes -> bytes -> git :=
  | name path -> git (
    name       := name,
    repository := "https://github.com/lyren-lang/xlibs",
    path       := path,
    commit     := "0565ee666f90560934e6b8de855ea2a284509bc261f514e71bb16ab2305fc1cc",
  )

let {pub} root := workspace (
  members  := [member (name := "app", path := "app")],
  packages := [xlibs "heck" "pkgs/heck", xlibs "letters" "pkgs/letters"],
  profiles := [profile (name := "dev", backend := native)],
)
```

A target in `app/.config.lyr` lists the library:

```lyren
let env.std.build.(binary, external, package)

let heck      := external (package := "heck", name := "heck")

let {pub} app := package (targets := [binary (name := "main", deps := [heck])],)
```

Its source then has `let env.deps.heck`, as the README of each package shows.

```sh
lyr pkg fetch        # the only step that asks the network
lyr pkg lock         # write the commit and the sources to lyr.lock
lyr build //app:main
```

`git ls-remote https://github.com/lyren-lang/xlibs main` prints the newest commit. This needs a `lyr` that has `lyr pkg fetch`, and [its guide](https://github.com/lyren-lang/lyren/blob/main/lyren/build/packages.md#packages-from-git) has the rules.

Some packages use another one from here. List that one, too, under its own name and with the same commit:

| Package | Needs |
| --- | --- |
| `adler32` | `adler2` |
| `crc16` | `crc` |
| `email_address`, `heck` | `letters` |
| `idealis_semantics` | `rprob` |
| `jumphash` | `siphash` |
| `ralloy`, `smt` | `sat` |
| `wite` | `wac` |

## Add a port

1. Write `pkgs/<name>/<name>.lyr`, its `.config.lyr` and its `README.md`, and copy the licence files of the crate. List the package in `.config.lyr` and `compare/.config.lyr`.
2. Pin the crate with `=` in `reference/Cargo.toml` and answer its operations in `reference/src/main.rs`.
3. Write `compare/<name>.lyr`, which answers the same operations and makes the cases. [harness](pkgs/oracle/harness.lyr) has what these programs share. If the checker runs out of steps, the cases can have a program of their own, as those of `smt` do. If even that is too much for one program, it can answer the requests without harness, as those of [ralloy](compare/ralloy.lyr), [rprob](compare/rprob.lyr) and [idealis_semantics](compare/idealis_semantics.lyr) do. The last one has its answers in a module of their own.
4. Add published values to `tests`.
5. Run `just ci`, then `just speeds <name>`.

The goal is a speed of at least 0.8 in every case. [PERFORMANCE.md](PERFORMANCE.md) says what has helped. A port that stays below it can go in if all answers are equal. Add what you know about the cause there.

## Licence

MIT, see [LICENSE](LICENSE). Each port follows the licence of its crate, in its own directory: `base45`, `base62`, `bech32`, `color_quant`, `crc16`, `fast_glob`, `fast_hilbert`, `fletcher`, `http_range_header`, `idealis_semantics`, `integer_encoding`, `isbn2`, `iso8601`, `luhn`, `metrohash`, `murmurhash32`, `natord`, `oorandom`, `pretty_hex`, `punycode`, `ralloy`, `roman`, `rprob`, `sat`, `seahash`, `smt`, `strsim`, `termtree`, `ulid`, `unescaper`, `unit_prefix`, `unsigned_varint`, `urlencoding`, `version_compare`, `wildmatch` and `y4m` are MIT, `adler2` is 0BSD, MIT or Apache-2.0 at your choice, `adler32` is Zlib, `csv_core` is Unlicense or MIT at your choice, `quoted_printable` is 0BSD, `bytesize`, `json_strip_comments`, `kagura_core`, `wac` and `wite` are Apache-2.0, `proquint`, `sha1_smol` and `snap` are BSD-3-Clause, `tiny_keccak` is CC0-1.0, `xxhash` is BSL-1.0, `jumphash` is ISC, and the others are MIT or Apache-2.0 at your choice.
