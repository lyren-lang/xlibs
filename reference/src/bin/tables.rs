//! Writes the large tables of the ports, some from Rust's own Unicode data. Run `just tables`.
use std::collections::HashMap;
use std::fmt::Write;

/// Each different block of `size` items once, and for each block of the input which one.
fn blocks(items: &[u8], size: usize) -> (Vec<u8>, Vec<u8>) {
    let (mut seen, mut index, mut data) = (HashMap::new(), vec![], vec![]);
    for block in items.chunks(size) {
        let next = u8::try_from(seen.len()).expect("too many blocks for a byte");
        index.push(*seen.entry(block).or_insert_with(|| {
            data.extend_from_slice(block);
            next
        }));
    }
    (index, data)
}

/// A text whose characters stand for 6 bits each, from `0` on. A text is data of the
/// program, while an array of this size is made anew at each use.
fn text(out: &mut String, about: &str, name: &str, digits: impl Iterator<Item = u8>) {
    let digits: String = digits.map(|d| char::from(b'0' + d)).collect();
    let digits = digits.replace('\\', "\\\\");
    writeln!(out, "\n// {about}\nlet {{pub}} {name} : str := \"{digits}\"").unwrap();
}

/// 0 for a gap, 1 for a small letter, 2 for a capital and 3 for any other letter or digit.
fn kind(code: u32) -> u8 {
    match char::from_u32(code) {
        Some(c) if c.is_lowercase() => 1,
        Some(c) if c.is_uppercase() => 2,
        Some(c) if c.is_alphanumeric() => 3,
        _ => 0,
    }
}

fn main() {
    let packed: Vec<u8> = (0..0x110000 / 4)
        .map(|i| (0..4).map(|k| kind(i * 4 + k) << (2 * k)).sum())
        .collect();
    let (index, rows) = blocks(&packed, 32);
    let (pages, index) = blocks(&index, 32);
    let mut out = String::from(
        "// Which scalars are letters or digits, written by reference/src/bin/tables.rs.\n\
         let env.core.text.(str)\n",
    );
    text(&mut out, "For each 4096 scalars a block of 32 in rows_of.", "pages", pages.into_iter());
    let halves = index.iter().flat_map(|i| [i >> 6, i & 63]);
    text(&mut out, "For each 128 scalars a block of 64 in kinds, as two digits.", "rows_of", halves);
    let halves = rows.iter().flat_map(|four| [four & 15, four >> 4]);
    text(&mut out, "Two bits for each scalar, two scalars to a digit.", "kinds", halves);
    std::fs::write("pkgs/heck/kinds.lyr", out).unwrap();
    write_pairs();
}

/// All pairs of z85 letters, so that one look finds two of them.
fn write_pairs() {
    let letters =
        "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ.-:+=^!/*?&<>()[]{}@%$#";
    let pairs: String =
        letters.chars().flat_map(|a| letters.chars().map(move |b| format!("{a}{b}"))).collect();
    // Lyren reads the two characters ${ as the start of a hole.
    let pairs = pairs.replace("${", "\\u{24}{");
    let out = format!(
        "// All pairs of two letters in the order of the numbers from 0 to 7224, written by\n\
         // reference/src/bin/tables.rs.\n\
         let env.core.text.(str)\n\nlet {{pub}} pairs : str :=\n  \"{pairs}\"\n"
    );
    std::fs::write("pkgs/z85/pairs.lyr", out).unwrap();
}
