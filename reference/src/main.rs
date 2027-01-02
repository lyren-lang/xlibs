//! Answers the requests of `compare` with the original crates.
//!
//! Request:  `op TAB runs TAB hex(input)`
//! Answer:   `elapsed_ns TAB kind TAB hex(payload)`

use std::hash::Hasher;
use std::hint::black_box;
use std::io::{BufWriter, Read, Write};
use std::time::Instant;

use bech32::{Bech32, Bech32m, Hrp};
use heck::*;
use md5::Md5;
use salsa20::Salsa20;
use salsa20::cipher::{KeyIvInit, StreamCipher};
use semver::{Version, VersionReq};
use ripemd::Ripemd160;
use sha2::{Digest, Sha256};
use siphasher::sip;
use ulid::Ulid;
use wildmatch::WildMatch;

struct Reading {
    elapsed: u128,
    seen: Result<String, String>,
}

/// Gives a number back as its own hash.
#[derive(Clone)]
struct Known(u64);

impl std::hash::Hasher for Known {
    fn write(&mut self, _: &[u8]) {}
    fn write_u64(&mut self, n: u64) {
        self.0 = n;
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

/// Bytes that are hashed without their length.
struct Plain<'a>(&'a [u8]);

impl std::hash::Hash for Plain<'_> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        state.write(self.0);
    }
}

/// Reads the clauses that `compare/sat.lyr` writes.
fn formula(data: &[u8]) -> (usize, Vec<Vec<batsat::Lit>>) {
    let words: Vec<usize> = data.chunks_exact(2).map(|w| w[0] as usize | (w[1] as usize) << 8).collect();
    let mut clauses = vec![];
    let mut at = 1;
    while at < words.len() {
        let end = at + 1 + words[at];
        clauses.push(
            words[at + 1..end]
                .iter()
                .map(|&l| batsat::Lit::new(batsat::Var::unsafe_from_idx((l >> 1) as u32), l & 1 == 0))
                .collect(),
        );
        at = end;
    }
    (words[0], clauses)
}

fn solver(variables: usize, clauses: &[Vec<batsat::Lit>]) -> batsat::BasicSolver {
    use batsat::SolverInterface;
    let mut s = batsat::BasicSolver::default();
    for _ in 0..variables {
        s.new_var_default();
    }
    let mut room = vec![];
    for clause in clauses {
        room.clear();
        room.extend_from_slice(clause);
        s.add_clause_reuse(&mut room);
    }
    s
}

/// Times only the calls. The answer of the last one is what gets compared.
fn timed<T>(runs: u32, call: impl Fn() -> T, shown: impl Fn(T) -> String) -> Reading {
    let start = Instant::now();
    for _ in 1..runs {
        black_box(call());
    }
    let last = black_box(call());
    let elapsed = start.elapsed().as_nanos();
    Reading { elapsed, seen: Ok(shown(last)) }
}

fn maybe_text(text: Option<String>) -> String {
    text.map_or("malformed".into(), |t| format!(":{t}"))
}

fn hex(data: impl AsRef<[u8]>) -> String {
    data.as_ref().iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(text: &str) -> Result<Vec<u8>, String> {
    if text.len() % 2 != 0 {
        return Err("odd number of digits".into());
    }
    (0..text.len())
        .step_by(2)
        .map(|i| {
            text.get(i..i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .ok_or_else(|| format!("no hexadecimal digits at {i}"))
        })
        .collect()
}

fn bits(x: f64) -> String {
    format!("{:016x}", x.to_bits())
}

fn bech32_text<C: bech32::Checksum>(prefix: &str, data: &[u8]) -> Option<String> {
    let prefix = Hrp::parse(black_box(prefix)).ok()?;
    bech32::encode::<C>(prefix, black_box(data)).ok()
}

/// The numbers in groups of eight bytes, the lowest byte first. The last may be shorter.
fn u64s(data: &[u8]) -> Vec<u64> {
    data.chunks(8).map(|row| row.iter().rev().fold(0, |n, &b| n << 8 | u64::from(b))).collect()
}

/// What does not fit in 64 bits is a failure like the others.
fn short(n: Result<u128, base62::DecodeError>) -> u64 {
    n.ok().and_then(|n| n.try_into().ok()).unwrap_or(7)
}

fn ranges(
    header: &str,
    size: u64,
) -> Result<Vec<std::ops::RangeInclusive<u64>>, &'static str> {
    use http_range_header::RangeUnsatisfiableError::{Invalid, Rejected};
    http_range_header::parse_range_header(header)
        .and_then(|all| all.validate(size))
        .map_err(|why| match why {
            Invalid(_) => "malformed",
            Rejected(_) => "rejected",
            _ => "unsatisfiable",
        })
}

/// The steps are those of `made` in `compare/rlp.lyr`.
fn rlp_made(steps: &[u8]) -> Vec<u8> {
    let mut out = rlp::RlpStream::new();
    let mut open = 0;
    let mut at = 0;
    while at < steps.len() {
        let step = steps[at];
        at += 1;
        match step {
            255 => {
                out.begin_unbounded_list();
                open += 1;
            }
            254 if open > 0 => {
                out.finalize_unbounded_list();
                open -= 1;
            }
            254 => {}
            size => {
                let end = steps.len().min(at + usize::from(size));
                out.append(&&steps[at..end]);
                at = end;
            }
        }
    }
    for _ in 0..open {
        out.finalize_unbounded_list();
    }
    out.out().to_vec()
}

/// The iterator of the crate stops at a broken item, so the sizes have to add up.
fn rlp_flat(item: &rlp::Rlp, out: &mut Vec<u8>) -> Result<(), rlp::DecoderError> {
    if item.is_list() {
        let mut left = item.payload_info()?.value_len;
        out.push(b'[');
        for one in item.iter() {
            left -= one.as_raw().len();
            rlp_flat(&one, out)?;
        }
        if left > 0 {
            return Err(rlp::DecoderError::RlpIsTooShort);
        }
        out.push(b']');
    } else {
        out.push(b'"');
        item.decoder().decode_value(|_| Ok(()))?;
        out.extend_from_slice(item.data()?);
        out.push(b'"');
    }
    Ok(())
}

fn des_run<C>(op: &str, runs: u32, key: &[u8], data: &[u8]) -> Reading
where
    C: des::cipher::KeyInit
        + des::cipher::BlockCipherEncrypt
        + des::cipher::BlockCipherDecrypt
        + des::cipher::BlockSizeUser<BlockSize = des::cipher::consts::U8>,
{
    use des::cipher::Array;
    let made = |key| C::new_from_slice(key).expect("the size fits");
    if op == "des.keyed" {
        let first = || {
            let mut block = Array::from([0u8; 8]);
            made(black_box(key)).encrypt_block(&mut block);
            u64::from_be_bytes(block.into())
        };
        return timed(runs, first, |n| n.to_string());
    }
    let cipher = made(key);
    let changed = || {
        let mut out = black_box(data).to_vec();
        let (blocks, _) = Array::slice_as_chunks_mut(&mut out);
        if op == "des.encrypt" {
            cipher.encrypt_blocks(blocks);
        } else {
            cipher.decrypt_blocks(blocks);
        }
        out
    };
    timed(runs, changed, hex)
}

/// The depth of a node is its first letter, and a star behind it makes its lines count.
fn tree(nodes: &mut std::iter::Peekable<std::str::Split<'_, char>>) -> termtree::Tree<String> {
    let node = nodes.next().unwrap();
    let depth = node.as_bytes()[0];
    let (root, lines) = match node[1..].strip_prefix('*') {
        Some(root) => (root, true),
        None => (&node[1..], false),
    };
    let mut made = termtree::Tree::new(root.to_string()).with_multiline(lines);
    while nodes.peek().is_some_and(|next| next.as_bytes().first() > Some(&depth)) {
        made.push(tree(nodes));
    }
    made
}

fn y4m_open(data: &[u8]) -> Result<y4m::Decoder<&[u8]>, &'static str> {
    y4m::decode(data).map_err(|why| match why {
        y4m::Error::EOF => "ends too early",
        y4m::Error::ParseError(y4m::ParseError::InvalidY4M) => "is not in the format YUV4MPEG2",
        y4m::Error::ParseError(y4m::ParseError::General) => "has wrong parameters",
        y4m::Error::ParseError(_) => "has a number that is none",
        y4m::Error::UnknownColorspace => "has an unknown colour space",
        y4m::Error::OutOfMemory => "has frames of more than a gibibyte",
        _ => "other",
    })
}

fn ends_of(data: &[u8]) -> u64 {
    match data {
        [] => 0,
        [first, ..] => {
            (u64::from(*first) << 8) + u64::from(data[data.len() - 1]) + ((data.len() as u64) << 16)
        }
    }
}

fn answer(op: &str, runs: u32, input: &str) -> Result<Reading, String> {
    let pair = || input.split_once('\n').ok_or("expected two lines".to_string());
    Ok(match op {
        "murmur3.hash32" => {
            let data = unhex(input)?;
            timed(runs, || murmur3::murmur3_32(&mut black_box(&data[..]), 0).unwrap(), |h| h.to_string())
        }
        "murmur3.hash128" => {
            let data = unhex(input)?;
            timed(
                runs,
                || murmur3::murmur3_x64_128(&mut black_box(&data[..]), 0).unwrap(),
                |h| format!("{} {}", h as u64, (h >> 64) as u64),
            )
        }
        "cobs.encode" => {
            let data = unhex(input)?;
            timed(runs, || cobs::encode_vec(black_box(&data)), hex)
        }
        "cobs.decode" => {
            let data = unhex(input)?;
            timed(runs, || cobs::decode_vec(black_box(&data)), |out| out.map_or("malformed".into(), hex))
        }
        "bs58.encode" => {
            let data = unhex(input)?;
            timed(runs, || bs58::encode(black_box(&data)).into_string(), |s| s)
        }
        "bs58.decode" => timed(
            runs,
            || bs58::decode(black_box(input)).into_vec(),
            |out| out.map_or("malformed".into(), hex),
        ),
        "strsim.hamming" => {
            let (a, b) = pair()?;
            timed(runs, || strsim::hamming(black_box(a), black_box(b)), |d| {
                d.map_or("none".into(), |d| d.to_string())
            })
        }
        "strsim.levenshtein" => {
            let (a, b) = pair()?;
            timed(runs, || strsim::levenshtein(black_box(a), black_box(b)), |d| d.to_string())
        }
        "strsim.normalized_levenshtein" => {
            let (a, b) = pair()?;
            timed(runs, || strsim::normalized_levenshtein(black_box(a), black_box(b)), bits)
        }
        "strsim.jaro" => {
            let (a, b) = pair()?;
            timed(runs, || strsim::jaro(black_box(a), black_box(b)), bits)
        }
        "strsim.jaro_winkler" => {
            let (a, b) = pair()?;
            timed(runs, || strsim::jaro_winkler(black_box(a), black_box(b)), bits)
        }
        "heck.snake" => timed(runs, || black_box(input).to_snake_case(), |s| s),
        "heck.shouty_snake" => timed(runs, || black_box(input).to_shouty_snake_case(), |s| s),
        "heck.kebab" => timed(runs, || black_box(input).to_kebab_case(), |s| s),
        "heck.shouty_kebab" => timed(runs, || black_box(input).to_shouty_kebab_case(), |s| s),
        "heck.lower_camel" => timed(runs, || black_box(input).to_lower_camel_case(), |s| s),
        "heck.upper_camel" => timed(runs, || black_box(input).to_upper_camel_case(), |s| s),
        "heck.title" => timed(runs, || black_box(input).to_title_case(), |s| s),
        "heck.train" => timed(runs, || black_box(input).to_train_case(), |s| s),
        "xxhash.xxh32" | "xxhash.xxh64" => {
            let data = unhex(input)?;
            let (seed, rest) = data.split_first_chunk().ok_or("expected a seed of 8 bytes")?;
            let seed = u64::from_le_bytes(*seed);
            if op == "xxhash.xxh32" {
                timed(runs, || xxhash_rust::xxh32::xxh32(black_box(rest), seed as u32), |h| h.to_string())
            } else {
                timed(runs, || xxhash_rust::xxh64::xxh64(black_box(rest), seed), |h| h.to_string())
            }
        }
        "siphash.sip13" | "siphash.sip24" => {
            let data = unhex(input)?;
            let (key, rest) = data.split_first_chunk().ok_or("expected keys of 16 bytes")?;
            if op == "siphash.sip13" {
                let made = || sip::SipHasher13::new_with_key(black_box(key));
                timed(runs, || made().hash(black_box(rest)), |h| h.to_string())
            } else {
                let made = || sip::SipHasher24::new_with_key(black_box(key));
                timed(runs, || made().hash(black_box(rest)), |h| h.to_string())
            }
        }
        "shlex.split" => timed(
            runs,
            || shlex::split(black_box(input)),
            |words| match words {
                Some(words) => words.iter().map(|word| hex(word) + ",").collect(),
                None => "unclosed".into(),
            },
        ),
        "shlex.quote" => timed(
            runs,
            || shlex::try_quote(black_box(input)).map(|s| s.into_owned()),
            |text| text.map_or("nul".into(), |s| format!(":{s}")),
        ),
        "shlex.join" => {
            let words: Vec<&str> = input.split('\n').collect();
            timed(
                runs,
                || shlex::try_join(black_box(&words).iter().copied()),
                |text| text.map_or("nul".into(), |s| format!(":{s}")),
            )
        }
        "semver.version" => {
            let shown = || Version::parse(black_box(input)).map_or("malformed".into(), |v| v.to_string());
            timed(runs, shown, |s| s)
        }
        "semver.requirement" => {
            let shown = || VersionReq::parse(black_box(input)).map_or("malformed".into(), |r| r.to_string());
            timed(runs, shown, |s| s)
        }
        "semver.order" => {
            let (a, b) = pair()?;
            let order = || match (Version::parse(black_box(a)), Version::parse(black_box(b))) {
                (Ok(a), Ok(b)) => a.cmp(&b) as i8 + 2,
                _ => 0,
            };
            timed(runs, order, |n| n.to_string())
        }
        "semver.matches" => {
            let (req, version) = pair()?;
            let matched = || match (VersionReq::parse(black_box(req)), Version::parse(black_box(version))) {
                (Ok(req), Ok(version)) => 2 - req.matches(&version) as u8,
                _ => 0,
            };
            timed(runs, matched, |n| n.to_string())
        }
        "sha2.sha256" => {
            let data = unhex(input)?;
            timed(runs, || Sha256::digest(black_box(&data)), hex)
        }
        "ripemd.ripemd160" => {
            let data = unhex(input)?;
            timed(runs, || Ripemd160::digest(black_box(&data)), hex)
        }
        "seahash.hash" => {
            let data = unhex(input)?;
            timed(runs, || seahash::hash(black_box(&data)), |h| h.to_string())
        }
        "fnv.fnv1a" => {
            let data = unhex(input)?;
            let hash = || {
                let mut hasher = fnv::FnvHasher::default();
                hasher.write(black_box(&data));
                hasher.finish()
            };
            timed(runs, hash, |h| h.to_string())
        }
        "adler2.adler32" => {
            let data = unhex(input)?;
            timed(runs, || adler2::adler32_slice(black_box(&data)), |h| h.to_string())
        }
        "wildmatch.matches" => {
            let (pattern, text) = pair()?;
            let pattern = WildMatch::new(pattern);
            timed(runs, || black_box(&pattern).matches(black_box(text)), |m| {
                if m { "1" } else { "2" }.to_string()
            })
        }
        "z85.encode" => {
            let data = unhex(input)?;
            timed(runs, || z85::encode(black_box(&data)), |s| s)
        }
        "z85.decode" => {
            timed(runs, || z85::decode(black_box(input)), |out| out.map_or("malformed".into(), hex))
        }
        "natord.order" => {
            let (a, b) = pair()?;
            timed(runs, || natord::compare(black_box(a), black_box(b)), |o| {
                (o as i8 + 2).to_string()
            })
        }
        "cesu8.encode" => {
            timed(runs, || cesu8::to_cesu8(black_box(input)).into_owned(), hex)
        }
        "cesu8.encode_java" => {
            timed(runs, || cesu8::to_java_cesu8(black_box(input)).into_owned(), hex)
        }
        "cesu8.decode" | "cesu8.decode_java" => {
            let data = unhex(input)?;
            let shown = |text: Option<String>| text.map_or("malformed".into(), |t| format!(":{t}"));
            if op == "cesu8.decode" {
                let decoded = || cesu8::from_cesu8(black_box(&data)).ok().map(|t| t.into_owned());
                timed(runs, decoded, shown)
            } else {
                let decoded =
                    || cesu8::from_java_cesu8(black_box(&data)).ok().map(|t| t.into_owned());
                timed(runs, decoded, shown)
            }
        }
        "salsa20.apply" => {
            let all = unhex(input)?;
            let (key, rest) = all.split_first_chunk::<32>().ok_or("expected a key")?;
            let (nonce, data) = rest.split_first_chunk::<8>().ok_or("expected a nonce")?;
            let applied = || {
                let mut out = black_box(data).to_vec();
                Salsa20::new(black_box(key).into(), black_box(nonce).into())
                    .apply_keystream(&mut out);
                out
            };
            timed(runs, applied, hex)
        }
        "bech32.encode" | "bech32.encode_m" => {
            let (prefix, digits) = pair()?;
            let data = unhex(digits)?;
            let shown = |text: Option<String>| text.map_or("malformed".into(), |t| format!(":{t}"));
            if op == "bech32.encode" {
                timed(runs, || bech32_text::<Bech32>(prefix, &data), shown)
            } else {
                timed(runs, || bech32_text::<Bech32m>(prefix, &data), shown)
            }
        }
        "bech32.decode" => timed(runs, || bech32::decode(black_box(input)), |all| {
            all.map_or("malformed".into(), |(prefix, data)| format!(":{prefix} {}", hex(data)))
        }),
        "bech32.decode_only" => timed(runs, || bech32::decode(black_box(input)), |all| {
            all.map_or(1000000, |(_, data)| data.len()).to_string()
        }),
        "md5.md5" => {
            let data = unhex(input)?;
            timed(runs, || Md5::digest(black_box(&data)), hex)
        }
        "snap.compress" => {
            let data = unhex(input)?;
            let made = || snap::raw::Encoder::new().compress_vec(black_box(&data));
            timed(runs, made, |out| out.map_or("malformed".into(), hex))
        }
        "snap.decompress" => {
            let data = unhex(input)?;
            let made = || snap::raw::Decoder::new().decompress_vec(black_box(&data));
            timed(runs, made, |out| out.map_or("malformed".into(), hex))
        }
        "ulid.encode" => {
            let data = unhex(input)?;
            let (high, rest) = data.split_first_chunk().ok_or("expected 16 bytes")?;
            let low = rest.try_into().map_err(|_| "expected 16 bytes")?;
            let id = Ulid(u128::from(u64::from_le_bytes(*high)) << 64 | u128::from(u64::from_le_bytes(low)));
            timed(runs, || black_box(id).to_string(), |s| s)
        }
        "ulid.decode" => timed(
            runs,
            || Ulid::from_string(black_box(input)),
            |id| id.map_or("malformed".into(), |id| format!("{} {}", (id.0 >> 64) as u64, id.0 as u64)),
        ),
        op if op.starts_with("crc.") => {
            use crc::Table;
            let data = unhex(input)?;
            macro_rules! sum {
                ($size:ty, $name:ident) => {{
                    let kind = crc::Crc::<$size, Table<16>>::new(&crc::$name);
                    timed(runs, || black_box(&kind).checksum(black_box(&data)), |sum| sum.to_string())
                }};
            }
            match &op[4..] {
                "smbus_8" => sum!(u8, CRC_8_SMBUS),
                "maxim_dow_8" => sum!(u8, CRC_8_MAXIM_DOW),
                "umts_12" => sum!(u16, CRC_12_UMTS),
                "arc_16" => sum!(u16, CRC_16_ARC),
                "modbus_16" => sum!(u16, CRC_16_MODBUS),
                "ibm_sdlc_16" => sum!(u16, CRC_16_IBM_SDLC),
                "xmodem_16" => sum!(u16, CRC_16_XMODEM),
                "openpgp_24" => sum!(u32, CRC_24_OPENPGP),
                "iscsi_32" => sum!(u32, CRC_32_ISCSI),
                "bzip2_32" => sum!(u32, CRC_32_BZIP2),
                "iso_hdlc_32" => sum!(u32, CRC_32_ISO_HDLC),
                _ => return Err(format!("unknown operation {op}")),
            }
        }
        "unescaper.unescape" => {
            timed(runs, || unescaper::unescape(black_box(input)).ok(), |text| {
                text.map_or("malformed".into(), |t| format!(":{t}"))
            })
        }
        "unsigned_varint.encode" => {
            let numbers = u64s(&unhex(input)?);
            let encoded = || {
                let mut out = Vec::new();
                let mut buffer = unsigned_varint::encode::u64_buffer();
                for &n in black_box(&numbers) {
                    out.extend_from_slice(unsigned_varint::encode::u64(n, &mut buffer));
                }
                out
            };
            timed(runs, encoded, hex)
        }
        "unsigned_varint.decode_u32" => {
            let data = unhex(input)?;
            timed(runs, || unsigned_varint::decode::u32(black_box(&data)).ok(), |all| {
                all.map_or(0, |(n, rest)| u64::from(n) * 16 + (data.len() - rest.len()) as u64)
                    .to_string()
            })
        }
        "unsigned_varint.decode_u64" => {
            let data = unhex(input)?;
            timed(runs, || unsigned_varint::decode::u64(black_box(&data)).ok(), |all| {
                all.map_or(0, |(n, rest)| n.rotate_left(4) ^ (data.len() - rest.len()) as u64)
                    .to_string()
            })
        }
        "unsigned_varint.decode_all" => {
            let data = unhex(input)?;
            let summed = || {
                let mut rest = black_box(&data[..]);
                let mut sum = 0u64;
                while !rest.is_empty() {
                    let Ok((n, more)) = unsigned_varint::decode::u64(rest) else { return 0 };
                    sum = sum.rotate_left(5) ^ n;
                    rest = more;
                }
                sum
            };
            timed(runs, summed, |sum| sum.to_string())
        }
        "quoted_printable.encode" => {
            let data = unhex(input)?;
            timed(runs, || quoted_printable::encode(black_box(&data)), hex)
        }
        "quoted_printable.encode_binary" => {
            let data = unhex(input)?;
            timed(runs, || quoted_printable::encode_binary(black_box(&data)), hex)
        }
        "quoted_printable.decode" | "quoted_printable.decode_strict" => {
            use quoted_printable::ParseMode;
            let data = unhex(input)?;
            let strict = op.ends_with("strict");
            let decoded = || {
                let mode = if strict { ParseMode::Strict } else { ParseMode::Robust };
                quoted_printable::decode(black_box(&data), mode)
            };
            timed(runs, decoded, |out| out.map_or("malformed".into(), hex))
        }
        "json_strip_comments.strip" | "json_strip_comments.strip_in_place" => {
            let stripped = || {
                let mut text = black_box(input).to_owned();
                json_strip_comments::strip(&mut text).map(|()| text)
            };
            let in_place = op.ends_with("in_place");
            timed(runs, stripped, |text| match text {
                Ok(text) if in_place => hex(text),
                Ok(text) => format!(":{text}"),
                Err(_) => "malformed".into(),
            })
        }
        "humantime.parse" => {
            timed(runs, || humantime::parse_duration(black_box(input)), |all| {
                all.map_or("malformed".into(), |d| format!(":{} {}", d.as_secs(), d.subsec_nanos()))
            })
        }
        "humantime.parse_only" => {
            let sum_of = || {
                humantime::parse_duration(black_box(input)).map_or(1, |d| {
                    d.as_secs().wrapping_mul(1000).wrapping_add(u64::from(d.subsec_nanos()))
                })
            };
            timed(runs, sum_of, |sum| sum.to_string())
        }
        "humantime.format" => {
            let numbers = u64s(&unhex(input)?);
            let all = std::time::Duration::new(numbers[0], numbers[1] as u32);
            timed(runs, || humantime::format_duration(black_box(all)).to_string(), |text| text)
        }
        op if op.starts_with("rand_xoshiro.") => {
            use rand_xoshiro::rand_core::{Rng, SeedableRng};
            use rand_xoshiro::{Xoshiro256Plus, Xoshiro256PlusPlus, Xoshiro256StarStar};
            let data = unhex(input)?;
            macro_rules! mixed {
                ($kind:ident) => {{
                    let start = match <[u8; 32]>::try_from(&data[..]) {
                        Ok(state) => $kind::from_seed(state),
                        Err(_) => $kind::seed_from_u64(u64s(&data)[0]),
                    };
                    let sum = || {
                        let mut rng = black_box(&start).clone();
                        (0..1000).fold(0u64, |sum, _| sum.rotate_left(1) ^ rng.next_u64())
                    };
                    timed(runs, sum, |sum| sum.to_string())
                }};
            }
            match &op[13..] {
                "plus_plus" => mixed!(Xoshiro256PlusPlus),
                "star_star" => mixed!(Xoshiro256StarStar),
                "plus" => mixed!(Xoshiro256Plus),
                _ => {
                    let seed = u64s(&data)[0];
                    let jumped = || {
                        let mut rng = Xoshiro256PlusPlus::seed_from_u64(black_box(seed));
                        rng.jump();
                        rng.long_jump();
                        rng.next_u64()
                    };
                    timed(runs, jumped, |n| n.to_string())
                }
            }
        }
        "http_range_header.parse" => {
            let (size, header) = pair()?;
            let size = u64s(&unhex(size)?)[0];
            timed(runs, || ranges(black_box(header), size), |all| match all {
                Ok(all) => all.iter().map(|r| format!("{}-{} ", r.start(), r.end())).collect(),
                Err(why) => why.to_string(),
            })
        }
        "http_range_header.parse_only" => {
            let sum_of = || match ranges(black_box(input), 100000) {
                Ok(all) => all.iter().fold(0u64, |sum, r| {
                    sum.wrapping_mul(3).wrapping_add(r.start().wrapping_mul(2)).wrapping_add(*r.end())
                }),
                Err("malformed") => 1,
                Err("rejected") => 3,
                Err(_) => 2,
            };
            timed(runs, sum_of, |sum| sum.to_string())
        }
        "rand_xorshift.next" => {
            use rand_xorshift::XorShiftRng;
            use rand_xoshiro::rand_core::{Rng, SeedableRng};
            let seed = unhex(input)?.try_into().map_err(|_| "expected 16 bytes")?;
            let start = XorShiftRng::from_seed(seed);
            let sum = || {
                let mut rng = black_box(&start).clone();
                let sum = (0..1000).fold(0u64, |s, _| s.rotate_left(1) ^ u64::from(rng.next_u32()));
                sum.rotate_left(1) ^ rng.next_u64()
            };
            timed(runs, sum, |sum| sum.to_string())
        }
        "rand_pcg.next" => {
            use rand_pcg::{Pcg32, rand_core::{Rng, SeedableRng}};
            let seed = unhex(input)?.try_into().map_err(|_| "expected 16 bytes")?;
            let start = Pcg32::from_seed(seed);
            let sum = || {
                let mut rng = black_box(&start).clone();
                (0..1000).fold(0u64, |s, _| s.rotate_left(1) ^ u64::from(rng.next_u32()))
            };
            timed(runs, sum, |sum| sum.to_string())
        }
        "rand_pcg.advance" => {
            use rand_pcg::{Pcg32, rand_core::Rng};
            let seed = u64s(&unhex(input)?);
            let moved = || {
                let mut rng = Pcg32::new(black_box(seed[0]), black_box(seed[1]));
                rng.advance(black_box(seed[1]));
                rng.next_u64()
            };
            timed(runs, moved, |n| n.to_string())
        }
        "blowfish.keyed" | "blowfish.encrypt" | "blowfish.decrypt" => {
            use blowfish::{Blowfish, cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit}};
            let all = unhex(input)?;
            let (&size, rest) = all.split_first().ok_or("expected a key")?;
            let (key, data) = rest.split_at(usize::from(size));
            let Ok(cipher) = <Blowfish>::new_from_slice(key) else {
                return Ok(timed(runs, || (), |()| "1".into()));
            };
            if op == "blowfish.keyed" {
                let first = || {
                    let cipher = <Blowfish>::new_from_slice(black_box(key)).unwrap();
                    let mut block = Array::from([0u8; 8]);
                    cipher.encrypt_block(&mut block);
                    u64::from_be_bytes(block.into())
                };
                timed(runs, first, |n| n.to_string())
            } else {
                let forward = op == "blowfish.encrypt";
                let changed = || {
                    let mut out = black_box(data).to_vec();
                    let (blocks, _) = Array::slice_as_chunks_mut(&mut out);
                    if forward {
                        cipher.encrypt_blocks(blocks);
                    } else {
                        cipher.decrypt_blocks(blocks);
                    }
                    out
                };
                timed(runs, changed, hex)
            }
        }
        "des.is_weak" => {
            let key = unhex(input)?;
            if !matches!(key.len(), 8 | 16 | 24) {
                return Ok(timed(runs, || (), |()| "2".into()));
            }
            timed(runs, || des::weak_key_test(black_box(&key)).is_err(), |weak| u8::from(weak).to_string())
        }
        "des.keyed" | "des.encrypt" | "des.decrypt" => {
            let all = unhex(input)?;
            let [mode, size, rest @ ..] = &all[..] else { return Err("expected a key".into()) };
            let (key, data) = rest.split_at(usize::from(*size));
            match (mode, size) {
                (0, 8) => des_run::<des::Des>(op, runs, key, data),
                (1, 16) => des_run::<des::TdesEde2>(op, runs, key, data),
                (1, 24) => des_run::<des::TdesEde3>(op, runs, key, data),
                (2, 16) => des_run::<des::TdesEee2>(op, runs, key, data),
                (2, 24) => des_run::<des::TdesEee3>(op, runs, key, data),
                _ => timed(runs, || (), |()| "1".into()),
            }
        }
        "twofish.keyed" | "twofish.encrypt" | "twofish.decrypt" => {
            use twofish::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
            let all = unhex(input)?;
            let [size, rest @ ..] = &all[..] else { return Err("expected a key".into()) };
            let (key, data) = rest.split_at(usize::from(*size));
            let Ok(cipher) = twofish::Twofish::new_from_slice(key) else {
                return Ok(timed(runs, || (), |()| "1".into()));
            };
            if op == "twofish.keyed" {
                let made = || twofish::Twofish::new_from_slice(black_box(key)).unwrap();
                return Ok(timed(runs, made, |_| "0".into()));
            }
            let changed = || {
                let mut out = black_box(data).to_vec();
                let (blocks, _) = Array::slice_as_chunks_mut(&mut out);
                if op == "twofish.encrypt" {
                    cipher.encrypt_blocks(blocks);
                } else {
                    cipher.decrypt_blocks(blocks);
                }
                out
            };
            timed(runs, changed, hex)
        }
        "iso8601.date" => timed(runs, || iso8601::date(black_box(input)).ok().map(|d| d.to_string()), maybe_text),
        "iso8601.time" => timed(runs, || iso8601::time(black_box(input)).ok().map(|d| d.to_string()), maybe_text),
        "iso8601.both" => timed(runs, || iso8601::datetime(black_box(input)).ok().map(|d| d.to_string()), maybe_text),
        "iso8601.span" => timed(runs, || iso8601::duration(black_box(input)).ok().map(|d| d.to_string()), maybe_text),
        "iso8601.parse" => {
            let sum = || {
                let Ok(d) = iso8601::datetime(black_box(input)) else { return 0 };
                let days = match d.date {
                    iso8601::Date::YMD { month, day, .. } => month * 31 + day,
                    iso8601::Date::Week { ww, d, .. } => ww * 7 + d,
                    iso8601::Date::Ordinal { ddd, .. } => ddd,
                };
                days * 86400 + d.time.hour * 3600 + d.time.minute * 60 + d.time.second
            };
            timed(runs, sum, |n| n.to_string())
        }
        "iso8601.parse_span" => {
            let sum = || {
                let Ok(d) = iso8601::duration(black_box(input)) else { return 0 };
                let d = std::time::Duration::from(d);
                d.as_secs() * 1000 + u64::from(d.subsec_nanos())
            };
            timed(runs, sum, |n| n.to_string())
        }
        "vlq.write" => {
            let data = unhex(input)?;
            let ns: Vec<_> = data
                .chunks_exact(8)
                .map(|eight| i64::from_le_bytes(eight.try_into().unwrap()))
                .collect();
            let written = || {
                let mut out = vec![];
                for n in black_box(&ns) {
                    vlq::encode(*n, &mut out).unwrap();
                }
                out
            };
            timed(runs, written, hex)
        }
        "vlq.read" => {
            let sum = || {
                let mut rest = black_box(input).bytes();
                let mut sum = 0u64;
                while rest.len() > 0 {
                    match vlq::decode(&mut rest) {
                        Ok(n) => sum = sum.wrapping_mul(31).wrapping_add((n & i64::MAX) as u64),
                        Err(why) => {
                            let kind = match why {
                                vlq::Error::UnexpectedEof => 1000,
                                vlq::Error::InvalidBase64(byte) => u64::from(byte),
                                vlq::Error::Overflow => 1001,
                            };
                            return sum.wrapping_mul(31).wrapping_add(kind);
                        }
                    }
                }
                sum
            };
            timed(runs, sum, |n| n.to_string())
        }
        "unindent.text" => timed(runs, || Some(unindent::unindent(black_box(input))), maybe_text),
        "punycode.encode" => timed(runs, || punycode::encode(black_box(input)).ok(), maybe_text),
        "punycode.decode" => timed(runs, || punycode::decode(black_box(input)).ok(), maybe_text),
        "roff.render" | "roff.to_roff" => {
            let lines: Vec<Vec<&str>> =
                input.split('\u{1}').map(|line| line.split('\t').collect()).collect();
            let made = || {
                let mut page = roff::Roff::new();
                for line in black_box(&lines) {
                    match line[..] {
                        ["", ref pieces @ ..] if !pieces.is_empty() => {
                            page.text(
                                pieces
                                    .iter()
                                    .map(|piece| match piece.as_bytes()[0] {
                                        b'i' => roff::italic(&piece[1..]),
                                        b'b' => roff::bold(&piece[1..]),
                                        b'r' => roff::roman(&piece[1..]),
                                        _ => roff::line_break(),
                                    })
                                    .collect::<Vec<_>>(),
                            );
                        }
                        _ => {
                            page.control(line[0], line[1..].iter().copied());
                        }
                    }
                }
                if op == "roff.render" { page.render() } else { page.to_roff() }
            };
            timed(runs, made, |text| text)
        }
        "termtree.render" => {
            let made = tree(&mut input.split('\u{1}').peekable());
            timed(runs, || black_box(&made).to_string(), |text| text)
        }
        "termtree.with_odd" => {
            let made = tree(&mut input.split('\u{1}').peekable()).with_glyphs(termtree::GlyphPalette {
                middle_item: "[mid]",
                last_item: "[end]",
                item_indent: "(é)",
                middle_skip: "|",
                last_skip: "",
                skip_indent: "...",
            });
            timed(runs, || black_box(&made).to_string(), |text| text)
        }
        "y4m.open" => timed(
            runs,
            || y4m_open(black_box(input.as_bytes())),
            |made| match made {
                Err(why) => why.to_string(),
                Ok(v) => format!(
                    "{} {} {} {} {} {} {}",
                    v.get_width(),
                    v.get_height(),
                    v.get_framerate(),
                    v.get_pixel_aspect(),
                    &format!("{:?}", v.get_colorspace())[1..],
                    v.get_bit_depth(),
                    v.get_raw_params().len()
                ),
            },
        ),
        "y4m.frames" => {
            let sum = || {
                let Ok(mut video) = y4m_open(black_box(input.as_bytes())) else { return 1 };
                let mut sum = 0u64;
                while let Ok(frame) = video.read_frame() {
                    for part in [
                        ends_of(frame.get_y_plane()),
                        ends_of(frame.get_u_plane()),
                        ends_of(frame.get_v_plane()),
                        frame.get_raw_params().map_or(7, ends_of),
                    ] {
                        sum = sum.wrapping_mul(31).wrapping_add(part);
                    }
                }
                sum
            };
            timed(runs, sum, |n| n.to_string())
        }
        "y4m.write" => {
            if y4m_open(input.as_bytes()).is_err() {
                return Ok(timed(runs, || (), |()| "0".into()));
            }
            let written = || {
                let mut video = y4m_open(black_box(input.as_bytes())).unwrap();
                let mut out = vec![];
                let more = |text: &str| y4m::VendorExtensionString::new(text.into()).unwrap();
                let mut to = y4m::encode(video.get_width(), video.get_height(), video.get_framerate())
                    .with_pixel_aspect(video.get_pixel_aspect())
                    .with_colorspace(video.get_colorspace())
                    .append_vendor_extension(more("abc"))
                    .append_vendor_extension(more("D=1"))
                    .write_header(&mut out)
                    .unwrap();
                while let Ok(frame) = video.read_frame() {
                    to.write_frame(&frame).unwrap();
                }
                drop(to);
                out
            };
            timed(runs, written, hex)
        }
        "email_address.is_valid" => timed(
            runs,
            || u64::from(email_address::EmailAddress::is_valid(black_box(input))),
            |n| n.to_string(),
        ),
        "email_address.to_uri" => {
            let address = email_address::EmailAddress::new_unchecked(input);
            timed(runs, || black_box(&address).to_uri(), |text| text)
        }
        "email_address.parse" => {
            use email_address::{EmailAddress, Options};
            let how = Options::default();
            let how = match input.as_bytes().first() {
                Some(b'A') => how,
                Some(b'B') => how.with_minimum_sub_domains(2).without_domain_literal().without_display_text(),
                Some(b'C') => how.with_minimum_sub_domains(3).without_display_text().with_long_local_parts(),
                _ => how.without_domain_literal().with_long_local_parts(),
            };
            let text = &input[1..];
            let parts = || match EmailAddress::parse_with_options(black_box(text), how) {
                Ok(made) => format!("{}\n{}\n{}", made.local_part(), made.domain(), made.display_part()),
                Err(why) => format!("{why:?}"),
            };
            timed(runs, parts, |text| text)
        }
        "wyhash.hash" | "wyhash.hash_with" => {
            let data = unhex(input)?;
            let (seed, data) = data.split_first_chunk().ok_or("expected a seed")?;
            let seed = u64::from_le_bytes(*seed);
            let secret = if op == "wyhash.hash" {
                [0xa0761d6478bd642f, 0xe7037ed1a0b428db, 0x8ebc6af09c88c6e3, 0x589965cc75374cc3]
            } else {
                wyhash::final3::make_secret(seed)
            };
            let hash = || wyhash::final3::wyhash(black_box(data), seed, secret);
            timed(runs, hash, |n| n.to_string())
        }
        "wyhash.make_secret" => {
            let data = unhex(input)?;
            let seed = u64::from_le_bytes(data.try_into().map_err(|_| "expected a seed")?);
            timed(
                runs,
                || wyhash::final3::make_secret(black_box(seed)),
                |[a, b, c, d]| format!("{a} {b} {c} {d}"),
            )
        }
        "wyhash.next" => {
            let data = unhex(input)?;
            let seed = u64::from_le_bytes(data.try_into().map_err(|_| "expected a seed")?);
            let last = || {
                let mut state = black_box(seed);
                (0..1000).fold(0u64, |sum, _| sum.wrapping_add(wyhash::final3::wyrng(&mut state)))
            };
            timed(runs, last, |n| n.to_string())
        }
        "base32.encode" | "base32.decode" | "base32.fault" => {
            let (kind, text) = input.split_at_checked(1).ok_or("expected the kind")?;
            let how = match kind {
                "0" => base32::RFC4648,
                "1" => base32::RFC4648_NOPAD,
                "2" => base32::RFC4648_LOWER,
                "3" => base32::RFC4648_LOWER_NOPAD,
                "4" => base32::RFC4648_HEX,
                "5" => base32::RFC4648_HEX_NOPAD,
                "6" => base32::RFC4648_HEX_LOWER,
                "7" => base32::RFC4648_HEX_LOWER_NOPAD,
                "8" => base32::CROCKFORD,
                "9" => base32::Z,
                _ => base32::NIX,
            };
            if op == "base32.encode" {
                let data = unhex(text)?;
                timed(runs, || how.encode(black_box(&data)), |text| text)
            } else {
                use base32::Error;
                timed(runs, || how.decode(black_box(text)), |made| match made {
                    Ok(data) if op == "base32.decode" => hex(data),
                    Ok(_) => "none".into(),
                    Err(_) if op == "base32.decode" => "malformed".into(),
                    Err(Error::InvalidSymbol { .. }) => "symbol".into(),
                    Err(Error::Noncanonical { .. }) => "noncanonical".into(),
                    Err(Error::InvalidLength) => "length".into(),
                    Err(Error::InvalidPadding) => "padding".into(),
                    Err(Error::BufferTooSmall { .. }) => "small".into(),
                })
            }
        }
        "leb128.write_unsigned" | "leb128.write_signed" => {
            let numbers = u64s(&unhex(input)?);
            let signed = op == "leb128.write_signed";
            let written = || {
                let mut out = Vec::new();
                for &n in black_box(&numbers) {
                    if signed {
                        leb128::write::signed(&mut out, n as i64).unwrap();
                    } else {
                        leb128::write::unsigned(&mut out, n).unwrap();
                    }
                }
                out
            };
            timed(runs, written, hex)
        }
        "leb128.sizes" => {
            let numbers = u64s(&unhex(input)?);
            let sizes = || {
                black_box(&numbers).iter().fold(0u64, |sum, &n| {
                    let unsigned = leb128::write::unsigned_len(n) as u64;
                    sum * 121 + unsigned * 11 + leb128::write::signed_len(n as i64) as u64
                })
            };
            timed(runs, sizes, |sum| sum.to_string())
        }
        "leb128.read_unsigned" | "leb128.read_signed" => {
            let data = unhex(input)?;
            let signed = op == "leb128.read_signed";
            let summed = || {
                let mut rest = black_box(&data[..]);
                let mut sum = 0u64;
                while !rest.is_empty() {
                    let read = if signed {
                        leb128::read::signed(&mut rest).map(|n| n as u64)
                    } else {
                        leb128::read::unsigned(&mut rest)
                    };
                    match read {
                        Ok(n) => sum = sum.rotate_left(5) ^ n,
                        Err(leb128::read::Error::Overflow) => return 1,
                        Err(leb128::read::Error::IoError(_)) => return 2,
                    }
                }
                sum
            };
            timed(runs, summed, |sum| sum.to_string())
        }
        "rustc_hash.hash" => {
            use std::hash::Hasher;
            let data = unhex(input)?;
            let (seed, data) = data.split_first_chunk().ok_or("expected a seed")?;
            let seed = u64::from_le_bytes(*seed) as usize;
            let hash = || {
                let mut state = rustc_hash::FxHasher::with_seed(seed);
                state.write(black_box(data));
                state.finish()
            };
            timed(runs, hash, |n| n.to_string())
        }
        "rustc_hash.keys" => {
            use std::hash::Hasher;
            let data = unhex(input)?;
            let hash = || {
                let mut state = rustc_hash::FxHasher::default();
                for key in black_box(&data[..]).chunks_exact(8) {
                    state.write(key);
                }
                state.finish()
            };
            timed(runs, hash, |n| n.to_string())
        }
        "rustc_hash.numbers" => {
            use std::hash::Hasher;
            let numbers = u64s(&unhex(input)?);
            let hash = || {
                let mut state = rustc_hash::FxHasher::default();
                for &n in black_box(&numbers) {
                    state.write_u64(n);
                }
                state.finish()
            };
            timed(runs, hash, |n| n.to_string())
        }
        "base45.encode" => {
            let data = unhex(input)?;
            timed(runs, || base45::encode(black_box(&data)), |text| text)
        }
        "base45.decode" => timed(runs, || base45::decode(black_box(input)).ok(), |made| {
            made.map_or("malformed".into(), hex)
        }),
        "metrohash.hash64" | "metrohash.hash128" => {
            let data = unhex(input)?;
            let (seed, data) = data.split_first_chunk().ok_or("expected a seed")?;
            let seed = u64::from_le_bytes(*seed);
            if op == "metrohash.hash64" {
                let hash = || {
                    let mut h = metrohash::MetroHash64::with_seed(black_box(seed));
                    h.write(black_box(data));
                    h.finish()
                };
                timed(runs, hash, |n| n.to_string())
            } else {
                let hash = || {
                    let mut h = metrohash::MetroHash128::with_seed(black_box(seed));
                    h.write(black_box(data));
                    h.finish128()
                };
                timed(runs, hash, |(a, b)| format!("{a} {b}"))
            }
        }
        "ascii85.encode" => {
            let data = unhex(input)?;
            timed(runs, || ascii85::encode(black_box(&data)), |text| text)
        }
        "ascii85.decode" => timed(runs, || ascii85::decode(black_box(input)).ok(), |made| {
            made.map_or("malformed".into(), hex)
        }),
        "geohash.encode" => {
            let data = unhex(input)?;
            let ns = u64s(&data);
            let &[size, x, y] = &ns[..] else { return Err("expected three numbers".into()) };
            let share = |n: u64| f64::from_bits(n >> 12 | 0x3ff0000000000000) - 1.5;
            let at = geohash::Coord { x: share(x) * 362.0, y: share(y) * 181.0 };
            let size = (size & 255) as usize;
            let spell = || geohash::encode(black_box(at), black_box(size)).ok();
            timed(runs, spell, |made| made.map_or("malformed".into(), |text| format!(":{text}")))
        }
        "geohash.bounds" => {
            let made = || {
                geohash::decode_bbox(black_box(input)).ok().map(|r| {
                    [r.min().x, r.min().y, r.max().x, r.max().y].map(|n| n.to_bits().to_string()).join(" ")
                })
            };
            timed(runs, made, |made| made.map_or("malformed".into(), |text| format!(":{text}")))
        }
        "geohash.decode" => {
            let made = || match geohash::decode(black_box(input)) {
                Ok((at, w, h)) => at.x.to_bits() ^ at.y.to_bits() ^ w.to_bits() ^ h.to_bits(),
                Err(_) => 7,
            };
            timed(runs, made, |n| n.to_string())
        }
        "geohash.neighbors" => {
            let made = || {
                geohash::neighbors(black_box(input)).ok().map(|a| {
                    format!("{} {} {} {} {} {} {} {}", a.sw, a.s, a.se, a.w, a.e, a.nw, a.n, a.ne)
                })
            };
            timed(runs, made, |made| made.map_or("malformed".into(), |text| format!(":{text}")))
        }
        "fletcher.fletcher16" => {
            let data = unhex(input)?;
            timed(runs, || fletcher::calc_fletcher16(black_box(&data)), |n| n.to_string())
        }
        "fletcher.fletcher32" => {
            let mut data = unhex(input)?;
            data.resize(data.len().next_multiple_of(2), 0);
            let data: Vec<u16> =
                data.chunks_exact(2).map(|w| u16::from_le_bytes([w[0], w[1]])).collect();
            timed(runs, || fletcher::calc_fletcher32(black_box(&data)), |n| n.to_string())
        }
        "fletcher.fletcher64" => {
            let mut data = unhex(input)?;
            data.resize(data.len().next_multiple_of(4), 0);
            let data: Vec<u32> =
                data.chunks_exact(4).map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]])).collect();
            timed(runs, || fletcher::calc_fletcher64(black_box(&data)), |n| n.to_string())
        }
        "luhn.valid" => {
            timed(runs, || luhn::valid(black_box(input)), |fine| u8::from(fine).to_string())
        }
        "luhn.checksum" => {
            timed(runs, || luhn::checksum(black_box(input.as_bytes())), |n| n.to_string())
        }
        "roman.write" | "roman.write_lower" => {
            let n: i32 = input.parse().map_err(|_| "expected a number")?;
            let write = if op == "roman.write" { roman::to } else { roman::to_lower };
            timed(runs, || write(black_box(n)), |made| {
                made.map_or("malformed".into(), |text| format!(":{text}"))
            })
        }
        "roman.read" => {
            timed(runs, || roman::from(black_box(input)), |n| n.unwrap_or(0).to_string())
        }
        "roman.read_lower" => {
            timed(runs, || roman::from_lower(black_box(input)), |n| n.unwrap_or(0).to_string())
        }
        "bytesize.shown" => {
            let data = unhex(input)?;
            let ns = u64s(&data);
            let &[head, size] = &ns[..] else { return Err("expected two numbers".into()) };
            let precision = (head >> 8 & 15) as usize;
            let size = bytesize::ByteSize(size >> (head >> 16 & 63));
            let shown = || {
                let size = black_box(size).display();
                let size = match head & 7 {
                    0 => size.iec(),
                    1 => size.iec_short(),
                    2 => size.si(),
                    3 => size.si_short(),
                    4 => size.iec_bits(),
                    _ => size.si_bits(),
                };
                format!("{size:.precision$}")
            };
            timed(runs, shown, |text| text)
        }
        "bytesize.parse" => {
            let read = || black_box(input).parse::<bytesize::ByteSize>().map_or(7, |n| n.0);
            timed(runs, read, |n| n.to_string())
        }
        "polyline.encode" | "polyline.encode_near" => {
            let data = unhex(input)?;
            let ns = u64s(&data);
            let share = |n: u64| f64::from_bits(n >> 12 | 0x3ff0000000000000) - 1.5;
            let (precision, wide, x, y) = match op {
                "polyline.encode" => (ns[0] as u32 & 7, 362.0, 0.0, 0.0),
                _ => (5, 0.05, 139.7, 35.6),
            };
            let places: Vec<geohash::Coord> = ns[1..]
                .chunks_exact(2)
                .map(|n| geohash::Coord {
                    x: share(n[0]) * wide + x,
                    y: share(n[1]) * wide * 0.5 + y,
                })
                .collect();
            let made = || polyline::encode_coordinates(black_box(&places).iter().copied(), precision);
            timed(runs, made, |made| made.map_or("malformed".into(), |text| format!(":{text}")))
        }
        "polyline.decode" | "polyline.decode6" => {
            use polyline::errors::PolylineError::*;
            let precision = if op == "polyline.decode" { 5 } else { 6 };
            let sum = || match polyline::decode_polyline(black_box(input), precision) {
                Ok(line) => line.0.iter().fold(7u64, |sum, at| {
                    let sum = sum.wrapping_mul(31).wrapping_add(at.x.to_bits());
                    sum.wrapping_mul(31).wrapping_add(at.y.to_bits())
                }),
                Err(LongitudeCoordError { idx, .. }) => idx as u64 * 8 + 1,
                Err(LatitudeCoordError { idx, .. }) => idx as u64 * 8 + 2,
                Err(NoLongError { idx }) => idx as u64 * 8 + 3,
                Err(DecodeError { idx }) => idx as u64 * 8 + 4,
                Err(_) => 5,
            };
            timed(runs, sum, |n| n.to_string())
        }
        "shell_words.split" => timed(runs, || shell_words::split(black_box(input)), |words| {
            words.map_or("unclosed".into(), |words| {
                words.iter().map(|word| hex(word) + ",").collect()
            })
        }),
        "shell_words.quote" => {
            timed(runs, || shell_words::quote(black_box(input)).into_owned(), |text| text)
        }
        "shell_words.join" => {
            let words: Vec<&str> = input.split('\n').collect();
            timed(runs, || shell_words::join(black_box(&words)), |text| text)
        }
        "hamming.weight" => {
            let data = unhex(input)?;
            timed(runs, || hamming::weight(black_box(&data)), |n| n.to_string())
        }
        "hamming.distance" => {
            let data = unhex(input)?;
            // Two vecs of their own, which the crate wants to be aligned alike.
            let (a, b) = data.split_at(data.len() / 2);
            let (a, b) = (a.to_vec(), b.to_vec());
            timed(runs, || hamming::distance(black_box(&a), black_box(&b)), |n| n.to_string())
        }
        op if op.starts_with("proquint.write") => {
            use proquint::Quintable;
            let data = unhex(input)?;
            let n = u64s(&data)[0];
            match op {
                "proquint.write16" => timed(runs, || (black_box(n) as u16).to_quint(), |text| text),
                "proquint.write32" => timed(runs, || (black_box(n) as u32).to_quint(), |text| text),
                _ => timed(runs, || black_box(n).to_quint(), |text| text),
            }
        }
        op if op.starts_with("proquint.read") => {
            use proquint::{QuintError, Quintable};
            let told = |e| if matches!(e, QuintError::InputTooSmall) { 7 } else { 8 };
            let read = || match op {
                "proquint.read16" => u16::from_quint(black_box(input)).map_or_else(told, u64::from),
                "proquint.read32" => u32::from_quint(black_box(input)).map_or_else(told, u64::from),
                _ => u64::from_quint(black_box(input)).unwrap_or_else(told),
            };
            timed(runs, read, |n| n.to_string())
        }
        "pathdiff.diff" => {
            let (path, base) = pair()?;
            let made = || pathdiff::diff_paths(black_box(path), black_box(base));
            timed(runs, made, |made| {
                made.map_or("malformed".into(), |path| format!(":{}", path.display()))
            })
        }
        "color_quant.colours" | "color_quant.indexes" => {
            let all = unhex(input)?;
            let [factor, last, pixels @ ..] = &all[..] else { return Err("expected sizes".into()) };
            let made = || {
                color_quant::NeuQuant::new(i32::from(*factor), usize::from(*last) + 1, black_box(pixels))
            };
            if op == "color_quant.colours" {
                return Ok(timed(runs, || made().color_map_rgba(), hex));
            }
            let palette = made();
            let sum = || {
                black_box(pixels)
                    .chunks_exact(4)
                    .fold(0u64, |sum, p| sum.wrapping_mul(31).wrapping_add(palette.index_of(p) as u64))
            };
            timed(runs, sum, |n| n.to_string())
        }
        "permutation.sort" | "permutation.words" | "permutation.apply" | "permutation.compose" => {
            use permutation::Permutation;
            let all = unhex(input)?;
            let (ways, items) = (all[0], &all[1..]);
            let told = |p: &Permutation, scatters: bool| {
                (0..p.len()).fold(0u64, |sum, i| {
                    let place = if scatters { p.apply_idx(i) } else { p.apply_inv_idx(i) };
                    sum.wrapping_mul(31).wrapping_add(place as u64)
                })
            };
            let written = |ways: u8, p: Permutation| if ways & 1 == 0 { p } else { p.normalize(false) };
            let number = |n: u64| n.to_string();
            match op {
                "permutation.sort" => {
                    timed(runs, || told(&permutation::sort(black_box(items)), false), number)
                }
                "permutation.words" => {
                    let words: Vec<_> = items
                        .chunks_exact(4)
                        .map(|four| u32::from_be_bytes(four.try_into().unwrap()))
                        .collect();
                    timed(runs, || told(&permutation::sort(black_box(&words)), false), number)
                }
                "permutation.apply" => {
                    let p = written(ways, permutation::sort(items));
                    let sum = || {
                        let (mut p, mut out) = (black_box(&p).clone(), items.to_vec());
                        if ways & 2 == 0 {
                            p.apply_slice_in_place(&mut out);
                        } else {
                            p.apply_inv_slice_in_place(&mut out);
                        }
                        out.iter().fold(0u64, |sum, b| sum.wrapping_mul(31).wrapping_add(u64::from(*b)))
                    };
                    timed(runs, sum, number)
                }
                _ => {
                    let half = items.len() / 2;
                    let p = written(ways, permutation::sort(&items[..half]));
                    let q = written(ways >> 1, permutation::sort(&items[half..half + half]));
                    let scatters = ways & 3 == 3;
                    let sum = || {
                        let (p, q) = (black_box(&p), black_box(&q));
                        let same = u64::from(p == q);
                        told(&(p * q), scatters).wrapping_mul(2).wrapping_add(same)
                    };
                    timed(runs, sum, number)
                }
            }
        }
        "jumphash.slot" | "jumphash.slot_of" => {
            let data = unhex(input)?;
            let (head, rest) = data.split_first_chunk::<16>().ok_or("expected two numbers")?;
            let ns = u64s(head);
            let count = ns[0] as u32;
            if op == "jumphash.slot" {
                let slot = || {
                    jumphash::CustomJumpHasher::new(Known(0)).slot(&black_box(ns[1]), black_box(count))
                };
                timed(runs, slot, |n| n.to_string())
            } else {
                let (key, rest) = rest.split_first_chunk().ok_or("expected a key")?;
                let hasher = jumphash::JumpHasher::new_with_keys(ns[1], u64::from_le_bytes(*key));
                timed(runs, || hasher.slot(&Plain(black_box(rest)), black_box(count)), |n| n.to_string())
            }
        }
        "base16ct.encode_lower" => {
            let data = unhex(input)?;
            timed(runs, || base16ct::lower::encode_string(black_box(&data)), |text| text)
        }
        "base16ct.encode_upper" => {
            let data = unhex(input)?;
            timed(runs, || base16ct::upper::encode_string(black_box(&data)), |text| text)
        }
        "base16ct.decode_lower" => timed(runs, || base16ct::lower::decode_vec(black_box(input)), |made| {
            made.map_or("malformed".into(), hex)
        }),
        "base16ct.decode_upper" => timed(runs, || base16ct::upper::decode_vec(black_box(input)), |made| {
            made.map_or("malformed".into(), hex)
        }),
        "base16ct.decode_mixed" => timed(runs, || base16ct::mixed::decode_vec(black_box(input)), |made| {
            made.map_or("malformed".into(), hex)
        }),
        op if op.starts_with("unit_prefix.") => {
            use unit_prefix::NumberPrefix::{self, *};
            let folded = |n: NumberPrefix<f64>| match n {
                Standalone(n) => n.to_bits(),
                Prefixed(p, n) => {
                    let name = p.symbol().as_bytes();
                    n.to_bits() ^ (name.len() as u64 * 256 + name[0] as u64)
                }
            };
            if op == "unit_prefix.parse" {
                let read = || black_box(input).parse::<NumberPrefix<f64>>().map_or(7, folded);
                return Ok(timed(runs, read, |n| n.to_string()));
            }
            let data = unhex(input)?;
            let n = f64::from_bits(u64s(&data)[0]);
            match op {
                "unit_prefix.decimal" => {
                    timed(runs, || folded(NumberPrefix::decimal(black_box(n))), |n| n.to_string())
                }
                "unit_prefix.binary" => {
                    timed(runs, || folded(NumberPrefix::binary(black_box(n))), |n| n.to_string())
                }
                _ => {
                    let names = || match (NumberPrefix::decimal(n), NumberPrefix::binary(n)) {
                        (Prefixed(a, _), Prefixed(b, _)) => [a, b]
                            .map(|p| format!("{} {} {} {}", p.symbol(), p.lower(), p.caps(), p.upper()))
                            .join(" "),
                        _ => "none".into(),
                    };
                    timed(runs, names, |text| text)
                }
            }
        }
        op if op.starts_with("crc16.") => {
            use crc16::*;
            let data = unhex(input)?;
            macro_rules! sum {
                ($name:ident) => {
                    timed(runs, || State::<$name>::calculate(black_box(&data)), |n| n.to_string())
                };
            }
            match &op[6..] {
                "arc" => sum!(ARC),
                "aug_ccitt" => sum!(AUG_CCITT),
                "buypass" => sum!(BUYPASS),
                "ccitt_false" => sum!(CCITT_FALSE),
                "cdma2000" => sum!(CDMA2000),
                "dds_110" => sum!(DDS_110),
                "dect_r" => sum!(DECT_R),
                "dect_x" => sum!(DECT_X),
                "dnp" => sum!(DNP),
                "en_13757" => sum!(EN_13757),
                "genibus" => sum!(GENIBUS),
                "maxim" => sum!(MAXIM),
                "mcrf4xx" => sum!(MCRF4XX),
                "riello" => sum!(RIELLO),
                "t10_dif" => sum!(T10_DIF),
                "teledisk" => sum!(TELEDISK),
                "tms37157" => sum!(TMS37157),
                "usb" => sum!(USB),
                "crc_a" => sum!(CRC_A),
                "kermit" => sum!(KERMIT),
                "modbus" => sum!(MODBUS),
                "x_25" => sum!(X_25),
                "xmodem" => sum!(XMODEM),
                _ => return Err("unknown kind".into()),
            }
        }
        op if op.starts_with("murmurhash32.") => {
            use murmurhash32::*;
            let data = unhex(input)?;
            let sum = || match op {
                "murmurhash32.murmurhash2" => murmurhash2(black_box(&data)),
                "murmurhash32.murmurhash3" => murmurhash3(black_box(&data)),
                "murmurhash32.seeded2" => murmurhash2_with_seed::<77>(black_box(&data)),
                _ => murmurhash3_with_seed::<77>(black_box(&data)),
            };
            timed(runs, sum, |n| n.to_string())
        }
        op if op.starts_with("oorandom.") => {
            use oorandom::{Rand32, Rand64};
            let ns = u64s(&unhex(input)?);
            let &[a, b, c] = &ns[..] else { return Err("expected three numbers".into()) };
            let wide = u128::from(b) << 64 | u128::from(a);
            let low = c & 0xffff;
            macro_rules! sum {
                ($made:expr, $g:ident => $n:expr) => {
                    || {
                        let mut $g = $made;
                        (0..64).fold(0u64, |sum, _| sum.wrapping_mul(31).wrapping_add($n))
                    }
                };
            }
            let shown = |n: u64| n.to_string();
            let small = || Rand32::new_inc(black_box(a), black_box(b));
            match op {
                "oorandom.next32" => timed(runs, sum!(small(), g => g.rand_u32().into()), shown),
                "oorandom.next64" => {
                    timed(runs, sum!(Rand64::new(black_box(wide)), g => g.rand_u64()), shown)
                }
                "oorandom.float32" => {
                    timed(runs, sum!(small(), g => f64::from(g.rand_float()).to_bits()), shown)
                }
                "oorandom.float64" => timed(
                    runs,
                    sum!(Rand64::new_inc(7, black_box(wide)), g => g.rand_float().to_bits()),
                    shown,
                ),
                "oorandom.range32" => {
                    let (low, high) = black_box((low as u32, low as u32 + 1 + (c >> 33) as u32));
                    timed(runs, sum!(small(), g => g.rand_range(low..high).into()), shown)
                }
                _ => {
                    let (low, high) = black_box((low, low + 1 + (c >> 1)));
                    let made = || Rand64::new_inc(black_box(wide), 9);
                    timed(runs, sum!(made(), g => g.rand_range(low..high)), shown)
                }
            }
        }
        op if op.starts_with("adler32.") => {
            use adler32::RollingAdler32;
            let data = unhex(input)?;
            let sum = || {
                let data = black_box(&data[..]);
                match op {
                    "adler32.of_bytes" => RollingAdler32::from_buffer(data).hash().into(),
                    "adler32.append" => {
                        let (a, b) = data.split_at(data.len() / 2);
                        let mut sum = RollingAdler32::from_buffer(a);
                        sum.update_buffer(b);
                        sum.hash().into()
                    }
                    _ if data.len() < 32 => RollingAdler32::from_buffer(data).hash().into(),
                    _ => {
                        let mut roll = RollingAdler32::from_buffer(&data[..32]);
                        (32..data.len()).fold(7u64, |sum, at| {
                            roll.remove(32, data[at - 32]);
                            roll.update(data[at]);
                            sum.wrapping_mul(31).wrapping_add(roll.hash().into())
                        })
                    }
                }
            };
            timed(runs, sum, |n| n.to_string())
        }
        op if op.starts_with("gcd.") => {
            use gcd::Gcd;
            let ns = u64s(&unhex(input)?);
            let &[a, b] = &ns[..] else { return Err("expected two numbers".into()) };
            let shown = |n: u64| n.to_string();
            match op {
                "gcd.gcd" => timed(runs, || black_box(a).gcd(black_box(b)), shown),
                _ => timed(runs, || black_box(a as u32).gcd(black_box(b as u32)).into(), shown),
            }
        }
        op if op.starts_with("integer_encoding.") => {
            use integer_encoding::*;
            let data = unhex(input)?;
            let numbers = u64s(&data);
            let shown = |n: u64| n.to_string();
            fn all<T: VarInt>(data: &[u8], word: impl Fn(T) -> u64) -> u64 {
                let (mut at, mut sum) = (0, 0u64);
                while at < data.len() {
                    let Some((n, size)) = T::decode_var(&data[at..]) else {
                        return sum.wrapping_mul(2) + 1;
                    };
                    sum = sum.wrapping_mul(31).wrapping_add(word(n));
                    at += size;
                }
                sum.wrapping_mul(2)
            }
            fn written<T: VarInt>(numbers: impl Iterator<Item = T>) -> Vec<u8> {
                let mut out = Vec::new();
                let mut row = [0; 10];
                for n in numbers {
                    let size = n.encode_var(&mut row);
                    out.extend_from_slice(&row[..size]);
                }
                out
            }
            let bytes = |out: Vec<u8>| hex(out);
            match op {
                "integer_encoding.write_var" => {
                    timed(runs, || written(black_box(&numbers).iter().copied()), bytes)
                }
                "integer_encoding.write_signed_var" => {
                    timed(runs, || written(black_box(&numbers).iter().map(|&n| n as i64)), bytes)
                }
                "integer_encoding.read_var" => {
                    timed(runs, || all::<u64>(black_box(&data), |n| n), shown)
                }
                "integer_encoding.read_signed_var" => {
                    timed(runs, || all::<i64>(black_box(&data), |n| n as u64), shown)
                }
                "integer_encoding.read_small" => {
                    let read = || {
                        u16::decode_var(black_box(&data)).map_or(0, |(n, size)| u64::from(n) * 16 + size as u64)
                    };
                    timed(runs, read, shown)
                }
                "integer_encoding.sizes" => {
                    let sum = || {
                        numbers.iter().fold(0u64, |sum, n| {
                            sum.wrapping_mul(11).wrapping_add(n.required_space() as u64)
                        })
                    };
                    timed(runs, sum, shown)
                }
                _ => {
                    let made = || match (u32::decode_fixed(&data), u64::decode_fixed(&data)) {
                        (Some(n), _) => Some(n.wrapping_add(1).encode_fixed_vec()),
                        (_, Some(n)) => Some(n.wrapping_add(1).encode_fixed_vec()),
                        _ => None,
                    };
                    timed(runs, made, |out| out.map_or("malformed".into(), hex))
                }
            }
        }
        "path_clean.clean" => {
            timed(runs, || path_clean::clean(black_box(input)), |path| path.display().to_string())
        }
        "shell_escape.unix" => {
            timed(runs, || shell_escape::unix::escape(black_box(input).into()).into_owned(), |text| text)
        }
        "shell_escape.windows" => {
            timed(runs, || shell_escape::windows::escape(black_box(input).into()).into_owned(), |text| text)
        }
        "md2.md2" => {
            let data = unhex(input)?;
            timed(runs, || md2::Md2::digest(black_box(&data)), hex)
        }
        "md4.md4" => {
            let data = unhex(input)?;
            timed(runs, || md4::Md4::digest(black_box(&data)), hex)
        }
        "rc4.applied" => {
            use rc4::{KeyInit, Rc4, StreamCipher};
            let all = unhex(input)?;
            let (&size, rest) = all.split_first().ok_or("expected a key")?;
            let (key, data) = rest.split_at(usize::from(size));
            let made = || {
                let mut cipher = Rc4::new_from_slice(black_box(key)).ok()?;
                let mut out = black_box(data).to_vec();
                cipher.apply_keystream(&mut out);
                Some(out)
            };
            timed(runs, made, |out| out.map_or("malformed".into(), hex))
        }
        "xtea.encrypt" | "xtea.decrypt" | "idea.encrypt" | "idea.decrypt" => {
            let all = unhex(input)?;
            let (key, data) = all.split_at_checked(16).ok_or("expected a key")?;
            macro_rules! changed {
                ($name:ident :: $kind:ident) => {{
                    use $name::cipher::{Array, BlockCipherDecrypt, BlockCipherEncrypt, KeyInit};
                    let cipher = $name::$kind::new_from_slice(key).unwrap();
                    let forward = op.ends_with("encrypt");
                    let changed = || {
                        let mut out = black_box(data).to_vec();
                        let (blocks, _) = Array::slice_as_chunks_mut(&mut out);
                        if forward {
                            cipher.encrypt_blocks(blocks);
                        } else {
                            cipher.decrypt_blocks(blocks);
                        }
                        out
                    };
                    timed(runs, changed, hex)
                }};
            }
            if op.starts_with("xtea") { changed!(xtea::Xtea) } else { changed!(idea::Idea) }
        }
        "sha1_smol.sha1" => {
            let data = unhex(input)?;
            timed(runs, || sha1_smol::Sha1::from(black_box(&data)).digest().bytes(), |out| hex(out))
        }
        "sm3.sm3" => {
            let data = unhex(input)?;
            timed(runs, || sm3::Sm3::digest(black_box(&data)), hex)
        }
        op if op.starts_with("tiny_keccak.") => {
            use tiny_keccak::{Hasher, Keccak, Sha3, Shake};
            let data = unhex(input)?;
            fn filled(mut kind: impl Hasher, size: usize, data: &[u8]) -> Vec<u8> {
                let mut out = vec![0; size];
                kind.update(data);
                kind.finalize(&mut out);
                out
            }
            let made = || {
                let data = black_box(&data[..]);
                match &op[12..] {
                    "sha3_224" => filled(Sha3::v224(), 28, data),
                    "sha3_256" => filled(Sha3::v256(), 32, data),
                    "sha3_384" => filled(Sha3::v384(), 48, data),
                    "sha3_512" => filled(Sha3::v512(), 64, data),
                    "keccak_224" => filled(Keccak::v224(), 28, data),
                    "keccak_256" => filled(Keccak::v256(), 32, data),
                    "keccak_384" => filled(Keccak::v384(), 48, data),
                    "keccak_512" => filled(Keccak::v512(), 64, data),
                    "shake128" => filled(Shake::v128(), 400, data),
                    _ => filled(Shake::v256(), 400, data),
                }
            };
            timed(runs, made, hex)
        }
        "urlencoding.encode" => timed(runs, || urlencoding::encode(black_box(input)).into_owned(), |text| text),
        "urlencoding.decode" => timed(runs, || urlencoding::decode(black_box(input)).map(|text| text.into_owned()), |text| {
            text.map_or("malformed".into(), |text| format!(":{text}"))
        }),
        "urlencoding.encode_binary" => {
            let data = unhex(input)?;
            timed(runs, || urlencoding::encode_binary(black_box(&data)).into_owned(), |text| text)
        }
        "urlencoding.decode_binary" => {
            let data = unhex(input)?;
            timed(runs, || urlencoding::decode_binary(black_box(&data)).into_owned(), hex)
        }
        op if op.starts_with("gray_codes.") => {
            use gray_codes::{GrayCode8, GrayCode64, InclusionExclusion, SetMutation};
            let data = unhex(input)?;
            if op == "gray_codes.changes" {
                let size = usize::from(data[0]);
                let changes = || {
                    let all: Vec<_> = InclusionExclusion::of_len(black_box(size)).collect();
                    all.iter().fold(7u64, |sum, change| {
                        sum.wrapping_mul(31).wrapping_add(match *change {
                            SetMutation::Insert(n) => n as u64 * 2,
                            SetMutation::Remove(n) => n as u64 * 2 + 1,
                        })
                    })
                };
                return Ok(timed(runs, changes, |sum| sum.to_string()));
            }
            fn sum(data: &[u8], one: impl Fn(u64) -> u64) -> u64 {
                data.chunks_exact(8).fold(0, |sum, word| {
                    sum.wrapping_mul(3).wrapping_add(one(u64::from_le_bytes(word.try_into().unwrap())))
                })
            }
            let shown = |sum: u64| sum.to_string();
            match op {
                "gray_codes.of_index" => timed(runs, || sum(black_box(&data), GrayCode64::from_index), shown),
                "gray_codes.to_index" => timed(runs, || sum(black_box(&data), GrayCode64::to_index), shown),
                "gray_codes.next_8" => timed(runs, || sum(black_box(&data), |n| {
                    GrayCode8::next_code(n as u8).map_or(77, u64::from)
                }), shown),
                _ => timed(runs, || sum(black_box(&data), |n| GrayCode64::next_code(n).unwrap_or(77)), shown),
            }
        }
        op if op.starts_with("zorder.") || op.starts_with("fast_hilbert.") => {
            use fast_hilbert::{h2xy, xy2h};
            use zorder::{coord_of, index_of};
            let data = unhex(input)?;
            fn sum(data: &[u8], one: impl Fn(u64) -> u64) -> u64 {
                data.chunks_exact(8).fold(0, |sum, word| {
                    sum.wrapping_mul(3).wrapping_add(one(u64::from_le_bytes(word.try_into().unwrap())))
                })
            }
            fn mixed<T: Into<u64>, const N: usize>(point: [T; N]) -> u64 {
                point.into_iter().zip([1u64, 5, 7, 11]).map(|(n, by)| n.into() * by).sum()
            }
            let shown = |sum: u64| sum.to_string();
            let part = |n: u64, i: u32| (n >> (16 * i)) as u16;
            let low = |n: u64| n as u32;
            let high = |n: u64| (n >> 32) as u32;
            match op {
                "zorder.index2" => timed(runs, || sum(black_box(&data), |n| index_of([low(n), high(n)])), shown),
                "zorder.index3" => {
                    timed(runs, || sum(black_box(&data), |n| index_of([part(n, 0), part(n, 1), part(n, 2)])), shown)
                }
                "zorder.index4" => {
                    let one = |n| index_of([part(n, 0), part(n, 1), part(n, 2), part(n, 3)]);
                    timed(runs, || sum(black_box(&data), one), shown)
                }
                "zorder.coordinates2" => timed(runs, || sum(black_box(&data), |n| mixed(coord_of::<u64, 2>(n))), shown),
                "zorder.coordinates3" => timed(runs, || sum(black_box(&data), |n| mixed(coord_of::<u64, 3>(n))), shown),
                "zorder.coordinates4" => timed(runs, || sum(black_box(&data), |n| mixed(coord_of::<u64, 4>(n))), shown),
                "fast_hilbert.xy2h" => timed(runs, || sum(black_box(&data), |n| xy2h(low(n), high(n), 32)), shown),
                "fast_hilbert.xy2h_odd" => {
                    timed(runs, || sum(black_box(&data), |n| xy2h(low(n) & 8191, high(n) & 8191, 13)), shown)
                }
                "fast_hilbert.h2xy" => {
                    timed(runs, || sum(black_box(&data), |n| mixed(<[u32; 2]>::from(h2xy::<u32>(n, 32)))), shown)
                }
                _ => timed(runs, || sum(black_box(&data), |n| {
                    mixed(<[u32; 2]>::from(h2xy::<u32>(n & 0x3ffffff, 13)))
                }), shown),
            }
        }
        "rle_decode_fast.rle_decode" => {
            let data = unhex(input)?;
            let [a, b, c, d, start @ ..] = &data[..] else { return Err("expected two sizes".into()) };
            let distance = usize::from(u16::from_le_bytes([*a, *b]));
            let count = usize::from(u16::from_le_bytes([*c, *d]));
            if distance == 0 || distance > start.len() {
                return Ok(timed(runs, || (), |()| "malformed".into()));
            }
            let repeated = || {
                let mut out = black_box(start).to_vec();
                rle_decode_fast::rle_decode(&mut out, distance, count);
                out
            };
            timed(runs, repeated, hex)
        }
        "httpdate.format" => {
            let data = unhex(input)?;
            let time = u64::from_le_bytes(data[..].try_into().map_err(|_| "expected eight bytes")?);
            if time >= 253402300800 {
                return Ok(timed(runs, || (), |()| "malformed".into()));
            }
            let format = || {
                httpdate::fmt_http_date(std::time::UNIX_EPOCH + std::time::Duration::from_secs(black_box(time)))
            };
            timed(runs, format, |text| format!(":{text}"))
        }
        "httpdate.parse" | "httpdate.parse_only" => {
            let parse = || {
                let time = httpdate::parse_http_date(black_box(input)).ok()?;
                Some(time.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs())
            };
            if op == "httpdate.parse" {
                timed(runs, parse, |time| time.map_or("malformed".into(), |time| format!(":{time}")))
            } else {
                timed(runs, parse, |time| time.unwrap_or(1).to_string())
            }
        }
        op if op.starts_with("humansize.") => {
            use humansize::{BaseUnit, BINARY, DECIMAL, FixedAt, FormatSizeOptions, Kilo, WINDOWS, format_size, format_size_i};
            let data = unhex(input)?;
            let word = |at: usize| u64::from_le_bytes(data[at..at + 8].try_into().unwrap());
            let shown = |text: String| text;
            let usual = match op {
                "humansize.decimal" => Some(DECIMAL),
                "humansize.binary" => Some(BINARY),
                "humansize.windows" => Some(WINDOWS),
                _ => None,
            };
            if let Some(options) = usual {
                let size = word(0);
                return Ok(timed(runs, || format_size(black_box(size), options), shown));
            }
            let (set, size) = (word(0), word(6));
            let kilo = |bit: u64| if bit == 0 { Kilo::Decimal } else { Kilo::Binary };
            use FixedAt::*;
            let options = FormatSizeOptions::from(DECIMAL)
                .base_unit(if set & 1 == 0 { BaseUnit::Byte } else { BaseUnit::Bit })
                .kilo(kilo(set >> 1 & 1))
                .units(kilo(set >> 2 & 1))
                .decimal_places((set >> 8 & 7) as usize)
                .decimal_zeroes((set >> 16 & 3) as usize)
                .fixed_at([Base, Kilo, Mega, Giga, Tera, Peta, Exa, Zetta, Yotta].get((set >> 24 & 15) as usize).copied())
                .long_units(set & 8 != 0)
                .space_after_value(set & 16 != 0)
                .suffix(if set & 32 == 0 { "" } else { "/s" });
            if op == "humansize.signed" {
                timed(runs, || format_size_i(black_box(size as i64), options), shown)
            } else {
                timed(runs, || format_size(black_box(size), options), shown)
            }
        }
        "diff.chars" | "diff.lines" => {
            let (left, right) = input.split_once('|').ok_or("expected two texts")?;
            fn drawn<T>(steps: Vec<diff::Result<T>>) -> (String, u64) {
                let (mut i, mut j, mut sum) = (0u64, 0u64, 7u64);
                let mut signs = String::with_capacity(steps.len());
                for step in steps {
                    let (sign, n) = match step {
                        diff::Result::Left(_) => { i += 1; ('-', i - 1) }
                        diff::Result::Right(_) => { j += 1; ('+', j - 1) }
                        diff::Result::Both(..) => { i += 1; j += 1; ('=', (i - 1) * 1000 + j - 1) }
                    };
                    signs.push(sign);
                    sum = sum.wrapping_mul(31).wrapping_add(n);
                }
                (signs, sum)
            }
            let shown = |(signs, sum): (String, u64)| format!("{signs} {sum}");
            if op == "diff.chars" {
                timed(runs, || drawn(diff::chars(black_box(left), black_box(right))), shown)
            } else {
                timed(runs, || drawn(diff::lines(black_box(left), black_box(right))), shown)
            }
        }
        "qoi.encode" => {
            let data = unhex(input)?;
            let [a, b, c, d, pixels @ ..] = &data[..] else { return Err("expected two sizes".into()) };
            let (width, height) = (u16::from_le_bytes([*a, *b]), u16::from_le_bytes([*c, *d]));
            let encode = || qoi::encode_to_vec(black_box(pixels), width.into(), height.into()).ok();
            timed(runs, encode, |out| out.map_or("malformed".into(), hex))
        }
        "qoi.decode" => {
            let data = unhex(input)?;
            timed(runs, || qoi::decode_to_vec(black_box(&data)).ok().map(|(_, out)| out), |out| {
                out.map_or("malformed".into(), hex)
            })
        }
        "fast_glob.glob_match" => {
            let (glob, path) = input.split_once('|').ok_or("expected a pattern and a path")?;
            timed(runs, || fast_glob::glob_match(black_box(glob), black_box(path)), |yes| u8::from(yes).to_string())
        }
        "fast_glob.valid" => {
            timed(runs, || fast_glob::validate(black_box(input)).is_ok(), |yes| u8::from(yes).to_string())
        }
        op if op.starts_with("isbn2.") => {
            use isbn2::{Isbn, Isbn10, Isbn13};
            let parse = || black_box(input).parse::<Isbn>().ok();
            let shown = |text: Option<String>| text.map_or("malformed".into(), |text| format!(":{text}"));
            match op {
                "isbn2.hyphenate" => timed(runs, || Some(parse()?.hyphenate().ok()?.to_string()), shown),
                "isbn2.group" => timed(runs, || Some(parse()?.registration_group().ok()?.to_string()), shown),
                "isbn2.text" => timed(runs, || Some(parse()?.to_string()), shown),
                "isbn2.to_isbn13" => {
                    let newer = || Some(match parse()? {
                        Isbn::_10(n) => Isbn13::from(n).to_string(),
                        Isbn::_13(n) => n.to_string(),
                    });
                    timed(runs, newer, shown)
                }
                _ => {
                    let older = || Some(match parse()? {
                        Isbn::_10(n) => n.to_string(),
                        Isbn::_13(n) => Isbn10::try_from(n).ok()?.to_string(),
                    });
                    timed(runs, older, shown)
                }
            }
        }
        op if op.starts_with("iban_validate.") => {
            use iban::{BaseIban, Iban, IbanLike};
            let shown = |text: Option<String>| text.map_or("malformed".into(), |text| format!(":{text}"));
            match op {
                "iban_validate.parse" => {
                    let parse = || Some(black_box(input).parse::<Iban>().ok()?.electronic_str().to_string());
                    timed(runs, parse, shown)
                }
                "iban_validate.parse_base" => {
                    let parse = || Some(black_box(input).parse::<BaseIban>().ok()?.electronic_str().to_string());
                    timed(runs, parse, shown)
                }
                _ => {
                    let parts = || {
                        let iban = black_box(input).parse::<Iban>().ok()?;
                        let bank = iban.bank_identifier().unwrap_or("-");
                        let branch = iban.branch_identifier().unwrap_or("-");
                        Some(format!("{iban} {bank} {branch}"))
                    };
                    timed(runs, parts, shown)
                }
            }
        }
        op if op.starts_with("csv_core.") => {
            use csv_core::{QuoteStyle, ReadRecordResult, Reader, ReaderBuilder, Terminator, WriterBuilder};
            let data = unhex(input)?;
            fn read(reader: &mut Reader, mut input: &[u8]) -> (Vec<u8>, Vec<usize>, Vec<usize>) {
                let (mut text, mut ends, mut records) = (vec![0; input.len() + 1], vec![0; input.len() + 2], vec![]);
                let (mut size, mut start, mut fields) = (0, 0, 0);
                loop {
                    let (result, nin, nout, nend) = reader.read_record(input, &mut text[size..], &mut ends[fields..]);
                    input = &input[nin..];
                    ends[fields..fields + nend].iter_mut().for_each(|end| *end += start);
                    size += nout;
                    fields += nend;
                    match result {
                        ReadRecordResult::Record => {
                            records.push(fields);
                            start = size;
                        }
                        ReadRecordResult::End => break,
                        ReadRecordResult::InputEmpty => {}
                        _ => unreachable!(),
                    }
                }
                text.truncate(size);
                ends.truncate(fields);
                (text, ends, records)
            }
            if op == "csv_core.read_only" {
                let sum = || {
                    let (text, ends, records) = read(&mut Reader::new(), black_box(&data));
                    text.len() + ends.len() * 1000 + records.len() * 1000000
                };
                return Ok(timed(runs, sum, |sum| sum.to_string()));
            }
            let [low, high, text @ ..] = &data[..] else { return Err("expected a dialect".into()) };
            let set = u16::from_le_bytes([*low, *high]);
            let delimiter = if set & 1 == 0 { b',' } else { b';' };
            let terminator = match set & 6 {
                0 => Terminator::Any(b'\n'),
                2 => Terminator::Any(b'|'),
                _ => Terminator::CRLF,
            };
            let quote = if set & 64 == 0 { b'"' } else { b'\'' };
            let comment = (set & 512 != 0).then_some(b'#');
            if op == "csv_core.read" {
                let all = || {
                    let mut reader = ReaderBuilder::new()
                        .delimiter(delimiter)
                        .terminator(terminator)
                        .quoting(set & 56 != 0)
                        .quote(quote)
                        .double_quote(set & 128 != 0)
                        .escape((set & 256 != 0).then_some(b'\\'))
                        .comment(comment)
                        .build();
                    let (mut out, ends, records) = read(&mut reader, black_box(text));
                    out.extend(ends.iter().chain(&records).flat_map(|n| (*n as u16).to_le_bytes()));
                    out
                };
                return Ok(timed(runs, all, hex));
            }
            let style = match set >> 10 & 3 {
                0 => QuoteStyle::Always,
                1 => QuoteStyle::Never,
                _ => QuoteStyle::Necessary,
            };
            let all = || {
                let (text, ends, records) = read(&mut Reader::new(), black_box(text));
                let mut writer = WriterBuilder::new()
                    .delimiter(delimiter)
                    .terminator(terminator)
                    .quote(quote)
                    .double_quote(set & 128 != 0)
                    .escape(b'\\')
                    .comment(comment)
                    .quote_style(style)
                    .build();
                let mut out = vec![0; text.len() * 2 + ends.len() * 4 + records.len() * 4 + 8];
                let (mut size, mut from, mut field) = (0, 0, 0);
                for &record in &records {
                    let first = field;
                    while field < record {
                        if field > first {
                            size += writer.delimiter(&mut out[size..]).1;
                        }
                        size += writer.field(&text[from..ends[field]], &mut out[size..]).2;
                        from = ends[field];
                        field += 1;
                    }
                    size += writer.terminator(&mut out[size..]).1;
                }
                out.truncate(size);
                out
            };
            timed(runs, all, hex)
        }
        "sat.solve" | "sat.refute" => {
            use batsat::SolverInterface;
            let (n, clauses) = formula(&unhex(input)?);
            timed(
                runs,
                || solver(black_box(n), black_box(&clauses)).solve_limited(&[]) == batsat::lbool::TRUE,
                |yes| if yes { "sat" } else { "unsat" }.to_string(),
            )
        }
        "sat.count" => {
            use batsat::SolverInterface;
            let (n, clauses) = formula(&unhex(input)?);
            timed(
                runs,
                || {
                    let mut s = solver(n, &clauses);
                    let mut count = 0;
                    while s.solve_limited(&[]) == batsat::lbool::TRUE {
                        count += 1;
                        let mut other: Vec<_> = (0..n)
                            .map(|v| {
                                let v = batsat::Var::unsafe_from_idx(v as u32);
                                batsat::Lit::new(v, s.value_var(v) != batsat::lbool::TRUE)
                            })
                            .collect();
                        if !s.add_clause_reuse(&mut other) {
                            break;
                        }
                    }
                    count
                },
                |count: u32| count.to_string(),
            )
        }
        "smt.solve" | "smt.model" => {
            let limits = rusmt::Limits { linear: true, ..rusmt::Limits::default() };
            timed(
                runs,
                || {
                    rusmt::Problem::parse_with_limits(black_box(input), &limits)
                        .map(|problem| problem.solve_cdcl(u32::MAX).status)
                },
                |answer| answer.unwrap_or_else(|error| error.to_string()),
            )
        }
        "rprob.always_reachable" => {
            let (asked, source) = input.split_once('\n').ok_or("no budget")?;
            let (most, names) = asked.split_once(' ').ok_or("no question")?;
            let (question, config) = names.split_once(' ').unwrap_or((names, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || rprob_model(black_box(source), config).and_then(|model| rprob::always_reachable(&model, question, most).ok()),
                |answer| answer.map_or("refused\n".into(), rprob_report),
            )
        }
        "idealis_semantics.analyze" => {
            let (asked, source) = input.split_once('\n').ok_or("no budget")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    Some(idealis_semantics::reference::analyze(&model, most))
                },
                |answer| answer.map_or("refused\n".into(), semantics_report),
            )
        }
        "idealis_semantics.limits" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (limits, source) = rest.split_once('\n').ok_or("no limits")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let (arguments, steps) = limits.split_once(' ').ok_or("no limit for steps")?;
            let states = most.parse().map_err(|_| "a wrong budget")?;
            let arguments = arguments.parse().map_err(|_| "a wrong budget")?;
            let steps = steps.parse().map_err(|_| "a wrong limit for steps")?;
            let budget = idealis_semantics::reference::SearchBudget { states, arguments };
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    Some(idealis_semantics::reference::analyze_actions_within(&model, budget, steps))
                },
                |answer| answer.map_or("refused\n".into(), semantics_report),
            )
        }
        "idealis_semantics.data" => {
            let (asked, source) = input.split_once('\n').ok_or("no budget")?;
            timed(
                runs,
                || semantics_model(black_box(source), asked).map(|model| semantics_bounds(&model)),
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.examples" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (name, rest) = rest.split_once('\n').ok_or("no property")?;
            let (text, source) = semantics_halves(rest).ok_or("no example")?;
            timed(
                runs,
                || {
                    let model = semantics_model(black_box(source), asked)?;
                    Some(semantics_example(&model, name, text).unwrap_or("no answer\n".into()))
                },
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.needs" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (name, source) = rest.split_once('\n').ok_or("no property")?;
            timed(
                runs,
                || {
                    let model = semantics_model(black_box(source), asked)?;
                    Some(semantics_needs(&model, name).unwrap_or("no answer\n".into()))
                },
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.observe" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (question, source) = rest.split_once('\n').ok_or("no question")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    let [point, same, apart] = semantics_parts(question)?;
                    let found = idealis_semantics::reference::observation_pair(
                        &model,
                        point,
                        &semantics_names(same),
                        &semantics_names(apart),
                        most,
                    );
                    Some((model, found.ok()?))
                },
                |answer| answer.map_or("refused\n".into(), |(model, found)| semantics_pair(&model, found)),
            )
        }
        "idealis_semantics.histories" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (question, rest) = rest.split_once('\n').ok_or("no question")?;
            let (events, source) = semantics_halves(rest).ok_or("no events")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    let [point, same, apart, silent] = semantics_parts(question)?;
                    let events: Vec<_> = events
                        .lines()
                        .map(|line| {
                            let mut parts = line.splitn(3, " | ");
                            let action = parts.next().unwrap_or_default();
                            let event = parts.next().unwrap_or_default();
                            idealis_semantics::reference::ObservationEvent { action, event, when: parts.next() }
                        })
                        .collect();
                    let found = idealis_semantics::reference::observation_history_pair(
                        &model,
                        point,
                        &semantics_names(same),
                        &semantics_names(apart),
                        &semantics_names(silent),
                        &events,
                        most,
                    );
                    Some((model, found.ok()?))
                },
                |answer| answer.map_or("refused\n".into(), |(model, found)| semantics_pair(&model, found)),
            )
        }
        "idealis_semantics.branches" => {
            let (asked, source) = input.split_once('\n').ok_or("no budget")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || semantics_branches(black_box(source), config, most),
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.calls" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (limits, source) = rest.split_once('\n').ok_or("no limit")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let (limit, name) = limits.split_once(' ').unwrap_or((limits, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            let limit = limit.parse().map_err(|_| "a wrong limit")?;
            timed(
                runs,
                || semantics_calls(&rprob_model(black_box(source), config)?, name, most, limit),
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.values" | "idealis_semantics.trapped" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (question, rest) = rest.split_once('\n').ok_or("no question")?;
            let (steps, source) = semantics_halves(rest).unwrap_or(("", ""));
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            let ends = if op.ends_with("values") { semantics_values_at_end } else { semantics_trapped };
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    ends(&model, steps, question, most).ok()
                },
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.witness" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (question, source) = rest.split_once('\n').ok_or("no question")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    let found = semantics_witness(&model, question, most).ok()?;
                    Some((model, found))
                },
                |answer| answer.map_or("refused\n".into(), |(model, found)| semantics_path(&model, found)),
            )
        }
        "idealis_semantics.starts" => {
            let (asked, source) = input.split_once('\n').ok_or("no budget")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || semantics_starts(&rprob_model(black_box(source), config)?, most).ok(),
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.replay" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (steps, source) = semantics_halves(rest).unwrap_or(("", ""));
            let config = asked.split_once(' ').map_or("", |(_, config)| config);
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    semantics_replay(&model, steps).ok()
                },
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "idealis_semantics.judge" => {
            let (asked, rest) = input.split_once('\n').ok_or("no budget")?;
            let (question, rest) = rest.split_once('\n').ok_or("no question")?;
            let (steps, source) = semantics_halves(rest).unwrap_or(("", ""));
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || {
                    let model = rprob_model(black_box(source), config)?;
                    semantics_judge(&model, steps, question, most).ok()
                },
                |answer| answer.unwrap_or("refused\n".into()),
            )
        }
        "rprob.analyze" => {
            let (asked, source) = input.split_once('\n').ok_or("no budget")?;
            let (most, config) = asked.split_once(' ').unwrap_or((asked, ""));
            let most = most.parse().map_err(|_| "a wrong budget")?;
            timed(
                runs,
                || match rprob_model(black_box(source), config) {
                    Some(model) if model.temporal.is_empty() => rprob::analyze_safety(&model, most).ok().map(|found| found.report),
                    _ => None,
                },
                |answer| answer.map_or("refused\n".into(), rprob_report),
            )
        }
        "ralloy.commands" => timed(
            runs,
            || ralloy::Model::parse(black_box(input)).map(|model| model.commands().to_vec()),
            |answer| match answer {
                Ok(commands) => commands.iter().map(ralloy_command).collect(),
                Err(error) => error.to_string(),
            },
        ),
        "ralloy.instance" => {
            let found = ralloy_found(input)?;
            timed(runs, || ralloy_checked(black_box(input), &found), |answer| {
                answer.unwrap_or_else(|error| error)
            })
        }
        "ralloy.analyze" => timed(
            runs,
            || {
                ralloy::Model::parse(black_box(input)).and_then(|model| {
                    (0..model.commands().len())
                        .map(|command| model.analyze(command, u64::MAX / 4))
                        .collect::<Result<Vec<_>, _>>()
                })
            },
            |answer| match answer {
                Ok(found) => found
                    .iter()
                    .map(|one| format!("{}: {}\n", one.command.label, ralloy_status(one.status)))
                    .collect(),
                Err(error) => error.to_string(),
            },
        ),
        "content_inspector.inspect" => {
            let data = unhex(input)?;
            timed(runs, || content_inspector::inspect(black_box(&data)).to_string(), |name| name)
        }
        "content_inspector.is_text" => {
            let data = unhex(input)?;
            timed(runs, || content_inspector::inspect(black_box(&data)).is_text(), |yes| u8::from(yes).to_string())
        }
        op if op.starts_with("fastrand.") => {
            let data = unhex(input)?;
            let ns = u64s(&data[..data.len().min(16)]);
            let &[seed, limit] = &ns[..] else { return Err("expected two numbers".into()) };
            let rng = || fastrand::Rng::with_seed(black_box(seed));
            fn many(rng: &mut fastrand::Rng, mut one: impl FnMut(&mut fastrand::Rng) -> u64) -> u64 {
                (0..1000).fold(0u64, |sum, _| sum.rotate_left(1) ^ one(rng))
            }
            let shown = |n: u64| n.to_string();
            match op {
                "fastrand.next" => timed(runs, || many(&mut rng(), |r| r.u64(..)), shown),
                "fastrand.below_u32" => {
                    let limit = (limit as u32).max(1);
                    timed(runs, || many(&mut rng(), |r| r.u32(..black_box(limit)).into()), shown)
                }
                "fastrand.below_u64" => {
                    let limit = limit.max(1);
                    timed(runs, || many(&mut rng(), |r| r.u64(..black_box(limit))), shown)
                }
                "fastrand.f64" => timed(runs, || many(&mut rng(), |r| r.f64().to_bits()), shown),
                "fastrand.alphanumeric" => {
                    timed(runs, || many(&mut rng(), |r| r.alphanumeric() as u64), shown)
                }
                "fastrand.fill" => {
                    let size = (limit % 5000) as usize;
                    let filled = || {
                        let mut out = vec![0; size];
                        rng().fill(&mut out);
                        out
                    };
                    timed(runs, filled, hex)
                }
                "fastrand.shuffle" => {
                    let size = (limit % 300) as u32;
                    let shuffled = || {
                        let mut items: Vec<u32> = (0..size).collect();
                        rng().shuffle(&mut items);
                        items.iter().fold(0u64, |sum, &n| sum.rotate_left(5) ^ u64::from(n))
                    };
                    timed(runs, shuffled, shown)
                }
                "fastrand.refill" => {
                    let size = (limit % 5000) as usize;
                    let refilled = || {
                        let mut out = vec![0; size];
                        let mut rng = rng();
                        for _ in 0..100 {
                            rng.fill(black_box(&mut out));
                        }
                        rng.get_seed()
                    };
                    timed(runs, refilled, shown)
                }
                "fastrand.reshuffle" => {
                    let size = (limit % 300) as u32;
                    let reshuffled = || {
                        let mut items: Vec<u32> = (0..size).collect();
                        let mut rng = rng();
                        for _ in 0..100 {
                            rng.shuffle(black_box(&mut items));
                        }
                        items.iter().fold(rng.get_seed(), |sum, &n| sum.rotate_left(5) ^ u64::from(n))
                    };
                    timed(runs, reshuffled, shown)
                }
                _ => return Err(format!("unknown operation {op}")),
            }
        }
        "data_url.mime_type" => timed(
            runs,
            || match data_url::DataUrl::process(black_box(input)) {
                Ok(url) => url.mime_type().to_string(),
                Err(data_url::DataUrlError::NotADataUrl) => "not a data URL".into(),
                Err(data_url::DataUrlError::NoComma) => "no comma".into(),
            },
            |text| text,
        ),
        "data_url.fragment" => timed(
            runs,
            || {
                let url = data_url::DataUrl::process(black_box(input)).ok()?;
                let (_, fragment) = url.decode_to_vec().ok()?;
                Some(fragment.map_or("none".into(), |f| format!("some {}", f.to_percent_encoded())))
            },
            |found| found.unwrap_or("malformed".into()),
        ),
        "data_url.decode" => timed(
            runs,
            || {
                let url = data_url::DataUrl::process(black_box(input)).ok()?;
                url.decode_to_vec().ok()
            },
            |found| found.map_or("malformed".into(), |(body, _)| hex(body)),
        ),
        "primal_check.miller_rabin" | "primal_check.as_perfect_power" | "primal_check.as_prime_power" => {
            let data = unhex(input)?;
            let n = u64::from_le_bytes(data.try_into().map_err(|_| "expected a number")?);
            let joined = |(y, k): (u64, u8)| y.wrapping_mul(64).wrapping_add(u64::from(k));
            let shown = |n: u64| n.to_string();
            match op {
                "primal_check.miller_rabin" => {
                    timed(runs, || u64::from(primal_check::miller_rabin(black_box(n))), shown)
                }
                "primal_check.as_perfect_power" => {
                    timed(runs, || joined(primal_check::as_perfect_power(black_box(n))), shown)
                }
                _ => timed(runs, || primal_check::as_prime_power(black_box(n)).map_or(0, joined), shown),
            }
        }
        "cityhash.hash_102" | "cityhash.hash_103" | "cityhash.hash_110" => {
            let data = unhex(input)?;
            let hash = match op {
                "cityhash.hash_102" => cityhash_rs::cityhash_102_128,
                "cityhash.hash_103" => cityhash_rs::cityhash_103_128,
                _ => cityhash_rs::cityhash_110_128,
            };
            timed(runs, || hash(black_box(&data)), |h| format!("{} {}", h >> 64, h as u64))
        }
        "num_format.unsigned" | "num_format.signed" => {
            use num_format::{CustomFormat, Grouping, ToFormattedString};
            let data = unhex(input)?;
            let (&number, rest) = data.split_first_chunk().ok_or("expected a number")?;
            let &[groups, between] = rest else { return Err("expected two bytes".into()) };
            let (between, minus) = match between {
                0 => (",", "-"),
                1 => (".", "-"),
                2 => ("\u{202f}", "\u{2212}"),
                3 => ("", "-"),
                4 => ("12345678", "minus - "),
                _ => ("123456789", "-"),
            };
            let groups = [Grouping::Standard, Grouping::Indian, Grouping::Posix][usize::from(groups)];
            let format = CustomFormat::builder()
                .grouping(groups)
                .separator(between)
                .minus_sign(minus)
                .build();
            let Ok(format) = format else {
                return Ok(timed(runs, || (), |()| "too long".into()));
            };
            if op == "num_format.signed" {
                let n = i64::from_le_bytes(number);
                timed(runs, || black_box(n).to_formatted_string(&format), |text| text)
            } else {
                let n = u64::from_le_bytes(number);
                timed(runs, || black_box(n).to_formatted_string(&format), |text| text)
            }
        }
        "base62.encode" | "base62.encode_alternative" => {
            let n = u64s(&unhex(input)?)[0];
            let make = if op == "base62.encode" {
                base62::encode::<u64>
            } else {
                base62::encode_alternative::<u64>
            };
            timed(runs, || make(black_box(n)), |text| text)
        }
        "base62.decode" => {
            timed(runs, || short(base62::decode(black_box(input))), |n| n.to_string())
        }
        "base62.decode_alternative" => {
            timed(runs, || short(base62::decode_alternative(black_box(input))), |n| n.to_string())
        }
        "base62.decode_shown" => timed(runs, || base62::decode(black_box(input)), |n| {
            let letters = input.bytes().all(|b| b.is_ascii_alphanumeric()) && !input.is_empty();
            match n.map(u64::try_from) {
                Ok(Ok(n)) => n.to_string(),
                _ if letters => "too large".into(),
                _ => "malformed".into(),
            }
        }),
        "version_compare.order" => {
            let (a, b) = pair()?;
            let number = || match version_compare::compare(black_box(a), black_box(b)) {
                Ok(order) => order.factor() + 2,
                Err(()) => 0,
            };
            timed(runs, number, |n| n.to_string())
        }
        "pretty_hex.pretty" | "pretty_hex.simple" => {
            let data = unhex(input)?;
            let show = if op == "pretty_hex.pretty" {
                pretty_hex::pretty_hex::<Vec<u8>>
            } else {
                pretty_hex::simple_hex::<Vec<u8>>
            };
            timed(runs, || show(black_box(&data)), |text| text)
        }
        "pretty_hex.styled" => {
            let data = unhex(input)?;
            let mut style = pretty_hex::HexConfig::default();
            style.title = data[0] & 1 == 0;
            style.ascii = data[0] & 2 == 0;
            style.autoskip = data[0] & 4 == 0;
            style.width = data[1].into();
            style.group = data[2].into();
            style.chunk = data[3].into();
            style.max_bytes = data[4].into();
            style.display_offset = u64s(&data[5..13])[0] as usize;
            let rest = &data[13..];
            timed(runs, || pretty_hex::config_hex(&rest, style), |text| text)
        }
        "rlp.encode" => {
            let steps = unhex(input)?;
            timed(runs, || rlp_made(black_box(&steps)), hex)
        }
        "rlp.encode_number" => {
            let n = *u64s(&unhex(input)?).first().unwrap_or(&0);
            timed(runs, || rlp::encode(&black_box(n)), hex)
        }
        "rlp.decode" => {
            let data = unhex(input)?;
            let flat = || {
                let mut out = Vec::new();
                let data = black_box(&data[..]);
                // The iterator of the crate runs into the bytes behind a list.
                let size = rlp::PayloadInfo::from(data)?.total();
                let item = data.get(..size).ok_or(rlp::DecoderError::RlpIsTooShort)?;
                rlp_flat(&rlp::Rlp::new(item), &mut out).map(|()| out)
            };
            timed(runs, flat, |out| out.map_or("malformed".into(), hex))
        }
        "rlp.decode_number" => {
            let data = unhex(input)?;
            timed(runs, || rlp::Rlp::new(black_box(&data)).as_val::<u64>(), |n| {
                n.unwrap_or(1000000).to_string()
            })
        }
        _ => return Err(format!("unknown operation {op}")),
    })
}

fn respond(line: &str) -> Reading {
    let mut fields = line.split('\t');
    let parsed = (|| {
        let op = fields.next().ok_or("no operation")?;
        let runs = fields.next().and_then(|n| n.parse().ok()).filter(|n| *n > 0).ok_or("no count of runs")?;
        let input = unhex(fields.next().ok_or("no input")?)?;
        let input = String::from_utf8(input).map_err(|e| e.to_string())?;
        answer(op, runs, &input)
    })();
    parsed.unwrap_or_else(|why| Reading { elapsed: 0, seen: Err(why) })
}

fn main() -> std::io::Result<()> {
    let mut requests = String::new();
    std::io::stdin().read_to_string(&mut requests)?;
    let mut out = BufWriter::new(std::io::stdout().lock());
    for line in requests.lines() {
        let Reading { elapsed, seen } = respond(line);
        let (kind, payload) = match seen {
            Ok(value) => ("value", value),
            Err(why) => ("error", why),
        };
        writeln!(out, "{elapsed}\t{kind}\t{}", hex(payload))?;
    }
    out.flush()
}

/// A model in the configuration of a name, or as it is for none.
fn rprob_model(source: &str, config: &str) -> Option<idealis_syntax::Model> {
    let model = idealis_syntax::parse(source).ok()?;
    if config.is_empty() { Some(model) } else { model.configured(config) }
}

/// What the program of rprob prints.
fn rprob_report(report: idealis_semantics::reference::Report) -> String {
    let mut text = format!("Scope: {:?}\nDeclarations: {:?}\n", report.scope, report.declarations);
    for verdict in report.verdicts {
        text += &format!("{}: {:?}\n", verdict.check, verdict.outcome);
    }
    for (action, enabled) in report.enabled {
        text += &format!("action {action}: {enabled:?}\n");
    }
    text
}

/// All that the reference semantics finds, as the port of idealis-semantics prints it.
fn semantics_report(report: idealis_semantics::reference::Report) -> String {
    let mut text = report.stop.as_ref().map_or(String::new(), semantics_stop);
    text += &format!("Scope: {:?}\nDeclarations: {:?}\n", report.scope, report.declarations);
    for verdict in &report.verdicts {
        let name = &verdict.check;
        text += &format!("{name}: {:?}\n", verdict.outcome);
        if let Some(message) = report.errors.get(name) {
            text += &format!("  error: {message}\n");
        }
        if report.unjudged.contains(name) {
            text += "  unjudged\n";
        }
        if let Some(trapped) = report.trapped.get(name) {
            text += &format!("  trapped for {} of {}\n", trapped.values, trapped.asked);
            for lacking in &trapped.lacking {
                let args = semantics_arguments(&lacking.args);
                text += &format!("  ({args}): {} from depth {}\n", lacking.states, lacking.depth);
            }
        }
    }
    for (action, enabled) in &report.enabled {
        text += &format!("action {action}: {enabled:?}\n");
    }
    text
}

/// A model in the configuration whose name stands behind a number.
fn semantics_model(source: &str, asked: &str) -> Option<idealis_syntax::Model> {
    let model = idealis_syntax::parse(source).ok()?;
    match asked.split_once(' ') {
        Some((_, config)) if !config.is_empty() => model.configured(config),
        _ => Some(model),
    }
}

fn semantics_bounds(model: &idealis_syntax::Model) -> String {
    let cases = idealis_semantics::reference::data_boundaries(model);
    cases.iter().map(|case| format!("{}: {}\n", semantics_data(&case.input), case.valid)).collect()
}

/// The names of an example are those of `Debug` for all that is no atom and no integer.
fn semantics_example(model: &idealis_syntax::Model, target: &str, text: &str) -> Option<String> {
    use idealis_semantics::reference::{Data, ExampleInput, ExampleStep, ExampleValues, evaluate_example};
    let name = |value: &Data| match value {
        Data::Atom(name) => name.clone(),
        Data::Int(number) => number.to_string(),
        other => format!("{other:?}"),
    };
    let given = |values: SemanticsValues| -> Option<ExampleValues> {
        let mut all = ExampleValues::new();
        for (relation, tuples) in values {
            let tuples = tuples.iter().map(|tuple| tuple.iter().map(name).collect()).collect();
            if all.insert(relation, tuples).is_some() {
                return None;
            }
        }
        Some(all)
    };
    let mut text = SemanticsText(text);
    let before = given(text.values().ok()?)?;
    let mut step = None;
    if !text.0.trim().is_empty() {
        let action = text.name().ok()?;
        text.expect("(").ok()?;
        let args = text.arguments(")").ok()?;
        text.take(":");
        let args = args.iter().map(|(param, value)| (param.clone(), name(value))).collect();
        step = Some((action, args, given(text.values().ok()?)?));
    }
    if !text.0.trim().is_empty() {
        return None;
    }
    let on = step.as_ref().map(|(action, args, after)| ExampleStep { action, args, after });
    let truth = evaluate_example(model, target, &ExampleInput { before: &before, step: on }).ok()?;
    let mut answer = String::new();
    let checks = model.checks.iter().map(|check| &check.name);
    for name in checks.chain(model.transitions.iter().map(|check| &check.name)) {
        if let Some(holds) = truth.truths.get(name) {
            answer += &format!("{name}: {holds}\n");
        } else if truth.unevaluated.contains(name) {
            answer += &format!("{name}: not known\n");
        }
    }
    for (start, said) in [("", "not read"), ("after ", "not read behind the step")] {
        for relation in &model.relations {
            if truth.unread.contains(&format!("{start}{}", relation.name)) {
                answer += &format!("{said}: {}\n", relation.name);
            }
        }
    }
    Some(answer)
}

fn semantics_needs(model: &idealis_syntax::Model, name: &str) -> Option<String> {
    let (before, after) = idealis_semantics::reference::property_reads(model, name)?;
    let listed = |names: &std::collections::BTreeSet<String>| -> String {
        let all = model.relations.iter().filter(|relation| names.contains(&relation.name));
        all.map(|relation| format!(" {}", relation.name)).collect()
    };
    Some(format!("before:{}\nafter:{}\n", listed(&before), listed(&after)))
}

/// The nearest path to each arm of the conditionals in updates, behind a report.
fn semantics_branches(source: &str, config: &str, most: usize) -> Option<String> {
    use idealis_semantics::reference as semantics;
    let located = idealis_syntax::parse_located(source).ok()?;
    let model = if config.is_empty() { located.model } else { located.model.configured(config)? };
    let budget = semantics::SearchBudget::for_states(most);
    let (report, paths) = semantics::update_coverage(&model, &located.update_branches, budget).ok()?;
    let mut text = semantics_report(report);
    for (action, paths) in model.actions.iter().zip(paths) {
        let branches = located.update_branches.get(&action.name).into_iter().flatten();
        for (branch, arms) in branches.zip(paths) {
            let before: String = source.chars().take(branch.offset).collect();
            let line = before.matches('\n').count() + 1;
            let column = before.chars().rev().take_while(|&letter| letter != '\n').count() + 1;
            for (name, witness) in ["then", "else"].into_iter().zip(arms) {
                text += &format!("{} {line}:{column} {name}: ", action.name);
                text += &witness.map_or("none\n".into(), |witness| {
                    format!("{}\n{}", witness.commands.len(), semantics_way(&model, witness))
                });
            }
        }
    }
    Some(text)
}

/// Which calls of a behavior are possible, or of all behaviors with a report.
fn semantics_calls(model: &idealis_syntax::Model, name: &str, most: usize, limit: usize) -> Option<String> {
    use idealis_semantics::reference as semantics;
    let listed = |name: &str, found: Result<Vec<semantics::InstanceReachability>, String>| match found {
        Err(_) => format!("{name}: more choices than asked for\n"),
        Ok(all) => {
            let line = |one: semantics::InstanceReachability| {
                let args = semantics_arguments(&one.call.args);
                format!("{}({args}): {:?}\n", one.call.action, one.enabled)
            };
            all.into_iter().map(line).collect()
        }
    };
    if !name.is_empty() {
        model.actions.iter().find(|action| action.name == name)?;
        let found = semantics::analyze_instances(model, name, most, limit).map(|(_, all)| all);
        return Some(listed(name, found));
    }
    let budget = semantics::SearchBudget::for_states(most);
    let found = semantics::update_coverage_with_instances(model, &Default::default(), budget, limit).ok()?;
    let mut text = semantics_report(found.report);
    for (action, instances) in model.actions.iter().zip(found.instances) {
        text += &listed(&action.name, instances);
    }
    Some(text)
}

/// Why a search ended early.
fn semantics_stop(stop: &idealis_semantics::reference::StopReason) -> String {
    use idealis_semantics::reference::StopReason;
    match stop {
        StopReason::Budget => "Stop: more states than asked for\n".into(),
        StopReason::ArgumentBudget => "Stop: more steps than asked for\n".into(),
        StopReason::Evaluation { message } => format!("Stop: {message}\n"),
        StopReason::ArgumentEnumerationLimit { action, sort } => {
            format!("Stop: {action} has a parameter with too many values of {sort}\n")
        }
        StopReason::ConditionLimit { formula, conditions } => {
            format!("Stop: {formula} tests {conditions} conditions\n")
        }
        StopReason::EnumerationLimit { relation } => {
            format!("Stop: {relation} has too many first values\n")
        }
    }
}

/// A question is `question NAME`, with arguments behind it for one choice of the parameters of an
/// always reachable, `deadlock` or `quiet` with or without the name of a reachable, or `step`, a
/// behavior and a condition.
fn semantics_witness(
    model: &idealis_syntax::Model,
    question: &str,
    most: usize,
) -> Result<idealis_semantics::reference::WitnessResult, String> {
    use idealis_semantics::reference as semantics;
    let (kind, rest) = question.split_once(' ').unwrap_or((question, ""));
    let (name, more) = rest.split_once(' ').unwrap_or((rest, ""));
    let budget = semantics::SearchBudget::for_states(most);
    let unless = (!name.is_empty()).then_some(name);
    match kind {
        "question" if more.is_empty() => semantics::witness(model, name, most),
        "question" => {
            let trapped = semantics::analyze_actions(model, most).trapped.remove(name);
            let all = trapped.map_or(Vec::new(), |trapped| trapped.lacking);
            let one = all.into_iter().find(|one| semantics_arguments(&one.args) == more);
            let args: Vec<_> = one.ok_or("no such choice")?.args.into_iter().map(|(_, value)| value).collect();
            semantics::witness_for_arguments(model, name, &args, budget)
        }
        "deadlock" => semantics::deadlock_witness(model, unless, budget),
        "quiet" => {
            let mode = semantics::DeadlockMode::IgnoreStutter;
            semantics::deadlock_witness_with_mode(model, unless, budget, mode)
        }
        _ => semantics::transition_witness(model, name, more, most),
    }
}

/// The path with all its states. Those between the first and the last one come from a replay.
fn semantics_path(
    model: &idealis_syntax::Model,
    found: idealis_semantics::reference::WitnessResult,
) -> String {
    let mut text = format!(
        "Answer: {:?}\nComplete: {}\nScope: {:?}\nDeclarations: {:?}\n",
        found.outcome, found.complete, found.scope, found.declarations
    );
    if let Some(stop) = &found.stop {
        text += &semantics_stop(stop);
    }
    if !found.args.is_empty() {
        text += &format!("For: {}\n", semantics_arguments(&found.args));
    }
    if let Some(witness) = found.witness {
        text += &semantics_way(model, witness);
    }
    text
}

/// What stands between the bars of a line.
fn semantics_parts<const N: usize>(question: &str) -> Option<[&str; N]> {
    question.split(" | ").collect::<Vec<_>>().try_into().ok()
}

fn semantics_names(names: &str) -> Vec<String> {
    names.split_whitespace().map(String::from).collect()
}

fn semantics_pair(
    model: &idealis_syntax::Model,
    found: idealis_semantics::reference::ObservationPairResult,
) -> String {
    let mut text = format!("Answer: {:?}\nComplete: {}\n", found.outcome, found.complete);
    if let Some(error) = &found.error {
        text += &format!("Stop: {error}\n");
    }
    for mut witness in found.pair.into_iter().flatten() {
        let events = witness.events.take().unwrap_or_default();
        text += &semantics_way(model, witness);
        for event in events {
            text += &format!("Event {}: {}\n{}", event.step, event.event, semantics_values(&event.observation));
        }
    }
    text
}

fn semantics_way(model: &idealis_syntax::Model, witness: idealis_semantics::reference::Witness) -> String {
    use idealis_semantics::reference::{Next, Runtime};
    let mut text = String::new();
    let runtime = Runtime::new(model);
    let find = |data: &[(String, Vec<Vec<idealis_semantics::reference::Data>>)], name: &str| {
        data.iter().find(|(own, _)| own == name).map(|(_, value)| value.clone())
    };
    text += "Given:\n";
    text += &semantics_values(&witness.config);
    text += "Start:\n";
    text += &semantics_values(&witness.initial);
    let config = runtime.read_configuration(|relation| find(&witness.config, &relation.name)).expect("a configuration");
    let mut state = runtime.read_initial(&config, |relation| find(&witness.initial, &relation.name)).expect("a first state");
    for command in &witness.commands {
        text += &format!("{}({}):\n", command.action, semantics_arguments(&command.args));
        let bound = runtime
            .read_command(&command.action, |name, _| {
                command.args.iter().find(|(own, _)| own == name).map(|(_, value)| value.clone())
            })
            .expect("a command");
        state = match runtime.execute(&config, &state, &bound).expect("a step that can be taken") {
            Next::State(next) | Next::Broken(next) | Next::Outside(next) => next,
        };
        text += &semantics_values(&runtime.state_data(&state));
    }
    assert_eq!(runtime.state_data(&state), witness.final_state);
    text
}

/// The first `most` first states, each as the beginning of a path.
fn semantics_starts(model: &idealis_syntax::Model, most: usize) -> Result<String, String> {
    let machine = idealis_semantics::reference::Machine::new(model)?;
    let mut text = String::new();
    let mut found = 0;
    for config in machine.configurations() {
        for state in machine.initial(&config) {
            if found == most {
                return Ok(text + "...\n");
            }
            found += 1;
            text += "Given:\n";
            text += &semantics_values(&machine.configuration_data(&config));
            text += "Start:\n";
            text += &semantics_values(&machine.state_data(&state));
        }
    }
    Ok(text)
}

/// The steps of a run and the model behind the empty line.
fn semantics_halves(rest: &str) -> Option<(&str, &str)> {
    match rest.strip_prefix('\n') {
        Some(source) => Some(("", source)),
        None => rest.split_once("\n\n"),
    }
}

type SemanticsData = idealis_semantics::reference::Data;
type SemanticsValues = Vec<(String, Vec<Vec<SemanticsData>>)>;

/// Reads values as `semantics_data` writes them.
struct SemanticsText<'a>(&'a str);

impl SemanticsText<'_> {
    fn take(&mut self, mark: &str) -> bool {
        let rest = self.0.trim_start().strip_prefix(mark);
        self.0 = rest.unwrap_or(self.0);
        rest.is_some()
    }

    fn expect(&mut self, mark: &str) -> Result<(), String> {
        self.take(mark).then_some(()).ok_or(format!("{mark} is expected"))
    }

    fn name(&mut self) -> Result<String, String> {
        let text = self.0.trim_start();
        let end = text.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(text.len());
        self.0 = &text[end..];
        if end == 0 { Err("a name is expected".into()) } else { Ok(text[..end].into()) }
    }

    fn data(&mut self) -> Result<SemanticsData, String> {
        use idealis_semantics::reference::Data;
        if self.take("[") {
            let mut items = Vec::new();
            while !self.take("]") {
                if !items.is_empty() {
                    self.expect(",")?;
                }
                items.push(self.data()?);
            }
            return Ok(Data::Sequence(items));
        }
        let negative = self.take("-");
        let name = self.name()?;
        if name.starts_with(|c: char| c.is_ascii_digit()) {
            let sign = if negative { "-" } else { "" };
            return format!("{sign}{name}").parse().map(Data::Int).map_err(|_| "a wrong number".into());
        }
        if self.take("{") {
            return Ok(Data::Record(name, self.arguments("}")?));
        }
        if self.take("(") {
            let payload = self.data()?;
            self.expect(")")?;
            return Ok(Data::Variant(name, Some(Box::new(payload))));
        }
        Ok(Data::Atom(name))
    }

    fn arguments(&mut self, end: &str) -> Result<Vec<(String, SemanticsData)>, String> {
        let mut all = Vec::new();
        while !self.take(end) {
            if !all.is_empty() {
                self.expect(",")?;
            }
            let name = self.name()?;
            self.expect(":")?;
            all.push((name, self.data()?));
        }
        Ok(all)
    }

    /// Lines like `  name: {A1 -> 3}`.
    fn values(&mut self) -> Result<SemanticsValues, String> {
        let mut all = Vec::new();
        loop {
            let before = self.0;
            let Ok(name) = self.name() else { break };
            if name == "Start" || !self.take(":") {
                self.0 = before;
                break;
            }
            self.expect("{")?;
            let mut tuples = Vec::new();
            while !self.take("}") {
                if !tuples.is_empty() {
                    self.expect(",")?;
                }
                let mut tuple = vec![self.data()?];
                if self.take("->") {
                    tuple.push(self.data()?);
                }
                tuples.push(tuple);
            }
            all.push((name, tuples));
        }
        Ok(all)
    }
}

/// A case without a payload is read as an atom, which it is only for an enum.
fn semantics_typed(model: &idealis_syntax::Model, sort: &str, value: SemanticsData) -> SemanticsData {
    use idealis_semantics::reference::Data;
    let typed = |sort: &str, value| semantics_typed(model, sort, value);
    match value {
        Data::Atom(tag) if model.variant(sort).is_some() => Data::Variant(tag, None),
        Data::Variant(tag, Some(payload)) => {
            let case = model.variant(sort).and_then(|all| all.cases.iter().find(|case| case.tag == tag));
            let over = case.and_then(|case| case.payload.clone()).unwrap_or_default();
            Data::Variant(tag, Some(Box::new(typed(&over, *payload))))
        }
        Data::Record(name, fields) => {
            let sorts = model.record(sort).map_or(Vec::new(), |record| record.fields.clone());
            let fields = fields.into_iter().enumerate().map(|(i, (name, value))| {
                let over = sorts.get(i).map_or("", |(_, sort)| sort.as_str());
                (name, typed(over, value))
            });
            Data::Record(name, fields.collect())
        }
        Data::Sequence(items) => {
            let over = model.sequence(sort).map_or("", |seq| seq.element.as_str());
            Data::Sequence(items.into_iter().map(|item| typed(over, item)).collect())
        }
        _ => value,
    }
}

fn semantics_given(
    model: &idealis_syntax::Model,
    values: &SemanticsValues,
    relation: &idealis_syntax::Relation,
) -> Option<Vec<Vec<SemanticsData>>> {
    use idealis_syntax::Shape;
    let (_, tuples) = values.iter().find(|(name, _)| name == &relation.name)?;
    let sorts = match &relation.shape {
        Shape::Unary { sig, .. } => vec![sig],
        Shape::Binary { from, to, .. } => vec![from, to],
    };
    let typed = |tuple: &Vec<SemanticsData>| {
        let all = tuple.iter().enumerate();
        all.map(|(i, value)| semantics_typed(model, sorts.get(i).map_or("", |sort| sort.as_str()), value.clone())).collect()
    };
    Some(tuples.iter().map(typed).collect())
}

type SemanticsSnapshot = idealis_semantics::reference::Snapshot;

/// A run that was replayed: its configuration, its states, its steps and how the last one ended.
struct SemanticsRun<'a> {
    runtime: idealis_semantics::reference::Runtime<'a>,
    config: SemanticsSnapshot,
    states: Vec<SemanticsSnapshot>,
    commands: Vec<idealis_semantics::reference::BoundCommand<'a>>,
    right: bool,
}

fn semantics_run<'a>(model: &'a idealis_syntax::Model, steps: &str) -> Result<SemanticsRun<'a>, String> {
    use idealis_semantics::reference::{Next, Runtime};
    let runtime = Runtime::new(model);
    let sound = |runtime: &Runtime| runtime.evaluation_error().map_or(Ok(()), Err);
    let mut text = SemanticsText(steps);
    text.expect("Given:")?;
    let given = text.values()?;
    text.expect("Start:")?;
    let start = text.values()?;
    let config = runtime.read_configuration(|relation| semantics_given(model, &given, relation)).ok_or("a wrong configuration")?;
    let first = runtime.read_initial(&config, |relation| semantics_given(model, &start, relation)).ok_or("a wrong first state")?;
    sound(&runtime)?;
    let (mut states, mut commands, mut right) = (vec![first], Vec::new(), true);
    while !text.0.trim_start().is_empty() {
        if !right {
            return Err("no step follows a state that is not right".into());
        }
        let action = text.name()?;
        text.expect("(")?;
        let args = text.arguments(")")?;
        text.take(":");
        let command = runtime.read_command(&action, |name, sort| {
            let (_, value) = args.iter().find(|(own, _)| own == name)?;
            Some(semantics_typed(model, sort, value.clone()))
        });
        let command = command.ok_or("a wrong command")?;
        let next = runtime.execute(&config, &states[states.len() - 1], &command);
        sound(&runtime)?;
        let next = match next.ok_or("a step that cannot be taken")? {
            Next::State(next) => next,
            Next::Broken(next) | Next::Outside(next) => {
                right = false;
                next
            }
        };
        let now = runtime.state_data(&next);
        for (name, value) in text.values()? {
            let same = |(own, real): &(String, _)| own == &name && semantics_values(&vec![(name.clone(), value.clone())]) == semantics_values(&vec![(own.clone(), Clone::clone(real))]);
            if !now.iter().any(same) {
                return Err(format!("another value of {name}"));
            }
        }
        states.push(next);
        commands.push(command);
    }
    Ok(SemanticsRun { runtime, config, states, commands, right })
}

/// What does not hold along a run, and all steps from its last state.
fn semantics_replay(model: &idealis_syntax::Model, steps: &str) -> Result<String, String> {
    use idealis_semantics::reference::{FaultKind, Machine, Next};
    let SemanticsRun { runtime, config, states, commands, right } = semantics_run(model, steps)?;
    let mut text = String::new();
    let judged = states.len() - usize::from(!right);
    let named = |name: &str, broken: bool| match (runtime.evaluation_error(), broken) {
        (Some(why), _) => format!(" {name} ({why})"),
        (None, true) => format!(" {name}"),
        (None, false) => String::new(),
    };
    for (index, state) in states[..judged].iter().enumerate() {
        text += &format!("State {index}:");
        for check in model.checks.iter().filter(|check| check.kind == idealis_syntax::CheckKind::Invariant) {
            let broken = runtime.violated_invariant_among(&config, state, |name| name == check.name).is_some();
            text += &named(&check.name, broken);
        }
        text += "\n";
        if index + 1 < judged {
            text += &format!("Step {}:", index + 1);
            for check in &model.transitions {
                let after = &states[index + 1];
                let among = |name: &str| name == check.name;
                let broken = runtime.violated_command_transition_among(&config, state, after, &commands[index], among).is_some();
                text += &named(&check.name, broken);
            }
            text += "\n";
        }
    }
    let last = &states[states.len() - 1];
    if !right {
        for fault in runtime.faults(last) {
            text += &match fault.kind {
                FaultKind::OutsideScope => format!("{} leaves the scope\n", fault.var),
                FaultKind::Multiplicity(mult) => format!("{} is not {}\n", fault.var, format!("{mult:?}").to_lowercase()),
                FaultKind::Domain(sort) => format!("{} has a value that is none of {sort}\n", fault.var),
            };
        }
        return Ok(text);
    }
    let machine = Machine::new(model)?;
    for step in machine.steps(&config, last) {
        text += &format!("{}({}):", step.action, semantics_arguments(&step.args));
        let (note, next) = match &step.next {
            None => {
                text += " -\n";
                continue;
            }
            Some(Next::State(next)) => ("", next),
            Some(Next::Broken(next)) => (" breaks a declaration", next),
            Some(Next::Outside(next)) => (" leaves the scope", next),
        };
        text += &format!("{note}\n{}", semantics_values(&machine.state_data(next)));
        if let Some(values) = &step.result {
            let values: Vec<_> = values.iter().map(semantics_data).collect();
            text += &format!("  returns {{{}}}\n", values.join(", "));
        }
    }
    if let Some(why) = machine.evaluation_error() {
        text += &format!("fault: {why}\n");
    }
    Ok(text)
}

/// Whether a run breaks a property of whole runs. The question is its name and the number of the
/// state where the loop starts, or `-`.
fn semantics_judge(model: &idealis_syntax::Model, steps: &str, question: &str, most: u64) -> Result<String, String> {
    use idealis_semantics::reference::LassoError;
    let run = semantics_run(model, steps)?;
    let (name, start) = question.split_once(' ').ok_or("no start of the loop")?;
    let start = if start == "-" { None } else { Some(start.parse().map_err(|_| "a wrong start of the loop")?) };
    Ok(match run.runtime.verify_temporal_lasso(&run.config, &run.states, start, name, most) {
        Ok(()) => "violated\n".into(),
        Err(LassoError::Invalid(why)) => format!("not shown: {why}\n"),
        Err(LassoError::Unverified(why)) => format!("undecided: {why}\n"),
    })
}

/// The values of derives in the last state of a run.
fn semantics_values_at_end(model: &idealis_syntax::Model, steps: &str, names: &str, _: u64) -> Result<String, String> {
    let run = semantics_run(model, steps)?;
    let names: Vec<String> = names.split_whitespace().map(String::from).collect();
    let last = &run.states[run.states.len() - 1];
    let found = run.runtime.derived_data(&run.config, last, &names);
    Ok(match (run.runtime.evaluation_error(), found) {
        (Some(why), _) | (None, Err(why)) => format!("{why}\n"),
        (None, Ok(values)) => semantics_values(&values),
    })
}

/// Whether the last state of a run is a deadlock, or one that an always reachable fails for.
fn semantics_trapped(model: &idealis_syntax::Model, steps: &str, name: &str, most: u64) -> Result<String, String> {
    let run = semantics_run(model, steps)?;
    let last = &run.states[run.states.len() - 1];
    if !run.right {
        return Ok("undecided: the path ends in a state that is not right\n".into());
    }
    let found = if name == "-" {
        run.runtime
            .violated_deadlock(&run.config, last, most)
            .map(|name| name.map_or("no deadlock".into(), |name| format!("deadlock {name}")))
    } else {
        let said = |is_trapped| if is_trapped { "trapped" } else { "not trapped" };
        run.runtime.is_trapped(&run.config, last, name, most).map(|found| said(found).into())
    };
    Ok(match (run.runtime.evaluation_error(), found) {
        (Some(why), _) | (None, Err(why)) => format!("undecided: {why}\n"),
        (None, Ok(found)) => format!("{found}\n"),
    })
}

fn semantics_values(values: &[(String, Vec<Vec<idealis_semantics::reference::Data>>)]) -> String {
    let line = |(name, value): &(String, Vec<Vec<_>>)| {
        let tuple = |tuple: &Vec<_>| tuple.iter().map(semantics_data).collect::<Vec<_>>().join(" -> ");
        format!("  {name}: {{{}}}\n", value.iter().map(tuple).collect::<Vec<_>>().join(", "))
    };
    values.iter().map(line).collect()
}

fn semantics_arguments(args: &[(String, idealis_semantics::reference::Data)]) -> String {
    let all: Vec<_> = args.iter().map(|(name, value)| format!("{name}: {}", semantics_data(value))).collect();
    all.join(", ")
}

fn semantics_data(value: &idealis_semantics::reference::Data) -> String {
    use idealis_semantics::reference::Data;
    match value {
        Data::Atom(name) => name.clone(),
        Data::Int(number) => number.to_string(),
        Data::Record(name, fields) => format!("{name}{{{}}}", semantics_arguments(fields)),
        Data::Sequence(items) => {
            let items: Vec<_> = items.iter().map(|item| semantics_data(item)).collect();
            format!("[{}]", items.join(", "))
        }
        Data::Variant(tag, None) => tag.clone(),
        Data::Variant(tag, Some(payload)) => format!("{tag}({})", semantics_data(payload)),
    }
}

fn ralloy_status(status: ralloy::Status) -> &'static str {
    match status {
        ralloy::Status::Instance => "instance",
        ralloy::Status::Counterexample => "counterexample",
        ralloy::Status::NoInstance => "no instance",
        ralloy::Status::NoCounterexample => "no counterexample",
        ralloy::Status::Unknown => "unknown",
    }
}

/// What the port finds for a model: a line for each command with its label and its status, and
/// behind an instance a line for each signature and each field. Or what is wrong.
fn ralloy_found(source: &str) -> Result<String, String> {
    use std::process::{Command, Stdio};
    let program = ".work/release/compare/ralloy";
    let failed = |error: std::io::Error| format!("{program}: {error}");
    let mut child = Command::new(program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    let request = format!("ralloy.solution\t1\t{}\n", hex(source.as_bytes()));
    let sent = child.stdin.take().ok_or("no input")?.write_all(request.as_bytes());
    let out = child.wait_with_output().map_err(failed)?;
    sent.map_err(failed)?;
    let out = String::from_utf8(out.stdout).map_err(|error| error.to_string())?;
    let found = out.trim_end().split('\t').nth(2).ok_or("the port gives no answer")?;
    String::from_utf8(unhex(found)?).map_err(|error| error.to_string())
}

/// Checks the instances that the port found. Gives the same as an analysis by the crate, with
/// what is wrong in the place of a wrong status.
fn ralloy_checked(source: &str, found: &str) -> Result<String, String> {
    let model = ralloy::Model::parse(source).map_err(|error| error.to_string())?;
    let mut lines = found.lines().peekable();
    let mut text = String::new();
    for (index, command) in model.commands().iter().enumerate() {
        let line = lines.next().ok_or("a command has no line")?;
        let (label, status) = line
            .rsplit_once(": ")
            .ok_or("expected a label and a status")?;
        let wanted = if command.kind == ralloy::Kind::Run {
            "instance"
        } else {
            "counterexample"
        };
        text += label;
        if status != wanted {
            let limit = u64::MAX / 4;
            let real = model
                .analyze(index, limit)
                .map_err(|error| error.to_string())?
                .status;
            text += &format!(": {}\n", ralloy_status(real));
            continue;
        }
        let mut instance = ralloy::Instance::default();
        while let Some(line) =
            lines.next_if(|line| !line.ends_with("instance") && !line.ends_with("counterexample"))
        {
            let (name, values) = line
                .split_once(':')
                .ok_or("expected a name and its values")?;
            let values = values.split_whitespace();
            if command.scope.signatures.iter().any(|one| one.name == name) {
                instance
                    .signatures
                    .insert(name.into(), values.map(String::from).collect());
            } else {
                let tuples = values.map(|one| one.split("->").map(String::from).collect());
                instance.fields.insert(name.into(), tuples.collect());
            }
        }
        let check = model.check_instance(index, &instance, u64::MAX / 4);
        let check = check.map_err(|error| error.to_string())?;
        // A counterexample is an instance in which the assertion does not hold.
        let holds = match command.kind {
            ralloy::Kind::Run => check.status == ralloy::CheckStatus::Matched,
            ralloy::Kind::Check => check.status == ralloy::CheckStatus::Mismatch,
        };
        text += &if holds {
            format!(": {status}\n")
        } else {
            format!(": wrong {status}, {:?} {:?}\n", check.status, check.reason)
        };
    }
    match lines.next() {
        Some(line) => Err(format!("there is no command for {line}")),
        None => Ok(text),
    }
}

/// The label of a command, its kind and the scope that ralloy found for it.
fn ralloy_command(command: &ralloy::Command) -> String {
    let kind = match command.kind {
        ralloy::Kind::Run => "run",
        ralloy::Kind::Check => "check",
    };
    let scope = &command.scope;
    let mut text = format!(
        "{}: {kind} for {} Int",
        command.label, scope.integer_bitwidth
    );
    if let Some(steps) = scope.steps {
        text += &format!(", {steps} steps");
    }
    for one in &scope.signatures {
        let exact = if one.exact { "exactly " } else { "" };
        text += &format!(", {exact}{} {}", one.maximum, one.name);
    }
    if let Some(expect) = command.expect {
        text += &format!(" expect {expect}");
    }
    text + "\n"
}
