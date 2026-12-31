//! Answers the requests of `compare` with the original crates.
//!
//! Request:  `op TAB runs TAB hex(input)`
//! Answer:   `elapsed_ns TAB kind TAB hex(payload)`

use std::hint::black_box;
use std::io::{BufWriter, Read, Write};
use std::time::Instant;

use heck::*;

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
