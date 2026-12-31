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
