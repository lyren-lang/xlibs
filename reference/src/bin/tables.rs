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
    write_pi();
    write_folds();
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

/// The digits of pi behind the point, which are the tables of Blowfish before it has a key.
fn write_pi() {
    const WORDS: usize = 18 + 4 * 256;
    // One word in front of the point, and some behind for the errors of the divisions.
    let size = 1 + WORDS + 4;
    let divide = |a: &mut [u32], by: u64| {
        let mut rest = 0;
        for word in a.iter_mut() {
            let all = rest << 32 | u64::from(*word);
            *word = (all / by) as u32;
            rest = all % by;
        }
    };
    let add = |sum: &mut [u32], a: &[u32], minus: bool| {
        let mut carry = i64::from(0);
        for (s, &a) in sum.iter_mut().zip(a).rev() {
            let a = i64::from(a);
            carry += i64::from(*s) + if minus { -a } else { a };
            *s = carry as u32;
            carry >>= 32;
        }
    };
    // Machin: pi = 16 atan(1/5) - 4 atan(1/239).
    let mut pi = vec![0u32; size];
    for (factor, x, minus) in [(16, 5u64, false), (4, 239, true)] {
        let mut power = vec![0u32; size];
        power[0] = factor;
        divide(&mut power, x);
        let mut n = 1;
        while power.iter().any(|&word| word != 0) {
            let mut term = power.clone();
            divide(&mut term, n);
            add(&mut pi, &term, minus != (n % 4 == 3));
            divide(&mut power, x * x);
            n += 2;
        }
    }
    let mut out = String::from(
        "// The digits of pi behind the point, written by reference/src/bin/tables.rs.\n\
         let env.core.(array.(array), num.(u32))\n",
    );
    let mut words = pi[1..].iter();
    for (name, count) in [("p", 18), ("s0", 256), ("s1", 256), ("s2", 256), ("s3", 256)] {
        out += &format!("\nlet {{pub}} {name} : array u32 {count} := [\n");
        for word in words.by_ref().take(count) {
            out += &format!("  0x{word:08x},\n");
        }
        out += "]\n";
    }
    std::fs::write("pkgs/blowfish/tables.lyr", out).unwrap();
}

/// Where the bytes of a CRC may be copied to so that the ones in front go away. For the
/// polynomial P of a sum it looks for the smallest D with x^D = the sum of a few lower
/// powers, modulo P. With all exponents times 8 this holds for whole bytes. The copies must
/// be at least 64 bytes away, which leaves room for a vector.
fn write_folds() {
    let mut out = String::from(
        "// How far the copies of folded go for the known polynomials, written by\n\
         // reference/src/bin/tables.rs.\n\
         let env.core.(array.(array), num.(u32))\n\n\
         // A copy that is not there looks 576 bytes ahead, where there are still zeros.\n\
         let ahead : u32 := 0xfffffdc0\n\n\
         let {pub} distances : u32 -> u32 -> array u32 5 :=\n",
    );
    let known = [
        (8, 0x07),
        (8, 0x31),
        (12, 0x80f),
        (16, 0x8005),
        (16, 0x1021),
        (24, 0x864cfb),
        (32, 0x04c11db7),
        (32, 0x1edc6f41),
    ];
    for (width, poly) in known {
        // A polynomial that x + 1 divides has only multiples with an even number of terms.
        let far = [3, 4, 5].into_iter().find_map(|n| sparse(width, poly, n)).expect("no fold");
        let ahead = std::iter::repeat_n("ahead".to_string(), 5 - far.len());
        let row: Vec<_> = ahead.chain(far.iter().map(u32::to_string)).collect();
        writeln!(out, "  | {width} 0x{poly:x} -> [{}]", row.join(", ")).unwrap();
    }
    out += "  | _ _ -> [0, 0, 0, 0, 0]\n";
    std::fs::write("pkgs/crc/folds.lyr", out).unwrap();
}

/// The distances d with 1 = the sum of x^-d, the largest one as small as it can be. The
/// largest stays 4 away from the others, since the sum of the data so far stands there.
fn sparse(width: u32, poly: u64, count: usize) -> Option<Vec<u32>> {
    const NEAR: u32 = 64;
    const FAR: u32 = 576;
    let whole = 1 << width | poly;
    let mut powers = vec![1u64];
    for _ in 0..FAR {
        let last = powers[powers.len() - 1];
        powers.push(if last & 1 == 1 { (last ^ whole) >> 1 } else { last >> 1 });
    }
    let power = |d: u32| powers[d as usize];
    let mut one = HashMap::new();
    let mut two = HashMap::new();
    for top in NEAR + 4..=FAR {
        let next = top - 4;
        for a in NEAR..next {
            two.entry(power(a) ^ power(next)).or_insert([a, next]);
        }
        one.entry(power(next)).or_insert([next]);
        let rest = 1 ^ power(top);
        for a in NEAR..=next {
            let rest = rest ^ power(a);
            let mut found = match count {
                3 => one.get(&rest).map(|b| b.to_vec()),
                4 => two.get(&rest).map(|b| b.to_vec()),
                _ => (a + 1..=next).find_map(|b| {
                    let more = two.get(&(rest ^ power(b)))?;
                    (!more.contains(&b)).then(|| [&more[..], &[b]].concat())
                }),
            };
            if let Some(all) = found.as_mut().filter(|all| !all.contains(&a)) {
                all.extend([a, top]);
                all.sort();
                return Some(all.clone());
            }
        }
        // Five are always there early, and looking for them takes the cube of the distance.
        if count == 5 && top > 260 {
            return None;
        }
    }
    None
}
