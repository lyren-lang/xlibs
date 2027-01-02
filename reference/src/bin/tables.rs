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
    std::fs::write("pkgs/letters/kinds.lyr", out).unwrap();
    write_pairs();
    write_pi();
    write_folds();
    write_des();
    write_twofish();
    write_words();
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

/// The boxes of DES as the crate des 0.9.0 orders them, with the permutation behind them
/// already done, so that a round is eight looks and no moves of single bits.
fn write_des() {
    const BOXES: [&str; 8] = [
        "e04fd7142ef2bd813aa66ccb599503784f1ce882d46921b7f5cb937e3aa0560d",
        "f31d84e76fb2384e9c7021dac6095ba50de87ab1a34fd4125b86c76c90352ef9",
        "ad0790e96334f65a12d8c57ebc4b2f81d16a4d9086f93807b41f2ec35ba5e27c",
        "7dd8eb35066f90a31427825cb1ca4ef9a36f9006cab17dd8f91435eb5c27824e",
        "2ecb421c74a7bd6185503ffad309e8964b281cb7a1de728df69fc0596a3405e3",
        "ca1fa4f2972c698506d13d4ee07b53b894e3f25c2985cf3a7b0e41a716d0b86d",
        "4db02be7f40981da3ec3957c52af6816164bbdd8c1347ae7a9f5608f0e52932c",
        "d12f8d486af3b714ac9536eb500ec97272b14e1794cae82d0f6ca9d0f335568b",
    ];
    // For each bit of the answer, from the highest on, the bit it comes from.
    const MOVED: [u32; 32] = [
        16, 7, 20, 21, 29, 12, 28, 17, 1, 15, 23, 26, 5, 18, 31, 10, //
        2, 8, 24, 14, 32, 27, 3, 9, 19, 13, 30, 6, 22, 11, 4, 25,
    ];
    let mut out = String::from(
        "// The boxes of DES with the permutation behind them, written by\n\
         // reference/src/bin/tables.rs.\n\
         let env.core.(array.(array), num.(u32))\n\n\
         // 64 numbers for each of the eight boxes.\n\
         let {pub} boxes : array u32 512 := [\n",
    );
    for (i, row) in BOXES.iter().enumerate() {
        for digit in row.chars() {
            let four = digit.to_digit(16).unwrap() << (28 - 4 * i);
            let moved = MOVED.iter().fold(0, |n, from| n << 1 | four >> (32 - from) & 1);
            write!(out, "{moved:#010x}, ").unwrap();
        }
    }
    out.push_str("\n]\n");
    std::fs::write("pkgs/des/tables.lyr", out).unwrap();
}

/// The two permutations of Twofish, spread to the bytes that need them, and the columns of
/// its product with the permutation that comes last already done.
fn write_twofish() {
    const Q: [[&str; 4]; 2] = [
        ["817d6f320b59eca4", "ecb81235f4a6709d", "ba5e6d90c8f32471", "d7f4126e9b3085ca"],
        ["28bdf76e31940ac5", "1e2b4c376da5f908", "4c75169a0ed82b3f", "b951c3de647f208a"],
    ];
    // For each byte of a number, which permutation each of the five steps takes.
    const ORDER: [[usize; 5]; 4] = [[1, 1, 0, 0, 1], [0, 1, 1, 0, 0], [0, 0, 0, 1, 1], [1, 0, 1, 1, 0]];
    // 1 stands for the byte itself, and 2 and 3 for its products with 5b and ef.
    const COLUMNS: [[usize; 4]; 4] = [[1, 2, 3, 3], [3, 3, 2, 1], [2, 3, 1, 3], [2, 1, 3, 2]];
    let q = |which: usize, x: u32| {
        let look = |i: usize, at: u32| {
            char::to_digit(Q[which][i].as_bytes()[at as usize].into(), 16).unwrap()
        };
        let turn = |a: u32, b: u32| (a ^ b, (a ^ (b << 3 | b >> 1) ^ (a << 3)) & 15);
        let (a, b) = turn(x >> 4, x & 15);
        let (a, b) = turn(look(0, a), look(1, b));
        look(3, b) << 4 | look(2, a)
    };
    let times = |a: u32, b: u32| {
        let all = (0..8).filter(|i| a >> i & 1 == 1).fold(0, |sum, i| sum ^ b << i);
        (8..16).rev().fold(all, |n, i| if n >> i & 1 == 1 { n ^ 0x169 << (i - 8) } else { n })
    };
    let steps = (0..4).flat_map(|step| {
        (0..256).map(move |x| (0..4).fold(0, |sum, i| sum | q(ORDER[i][step], x) << (8 * i)))
    });
    let columns = (0..4).flat_map(|i| {
        (0..256).map(move |x| {
            let y = q(ORDER[i][4], x);
            let made = [0, y, times(0x5b, y), times(0xef, y)];
            (0..4).fold(0, |sum, row| sum | made[COLUMNS[i][row]] << (8 * row))
        })
    });
    let mut out = String::from(
        "// The tables of Twofish, written by reference/src/bin/tables.rs.\n\
         let env.core.(array.(array), num.(u32))\n",
    );
    let mut row = |about: &str, name: &str, numbers: Vec<u32>| {
        write!(out, "\n// {about}\nlet {{pub}} {name} : array u32 1024 := [\n").unwrap();
        for n in numbers {
            write!(out, "{n:#010x}, ").unwrap();
        }
        out.push_str("\n]\n");
    };
    row(
        "For each of the first four steps 256 numbers, whose bytes are for different places.",
        "steps",
        steps.collect(),
    );
    row("For each byte 256 columns of the product, behind the last step.", "columns", columns.collect());
    std::fs::write("pkgs/twofish/tables.lyr", out).unwrap();
}

/// The words of `rprob` with a meaning. Their numbers are their places here: 1 to 27 on the
/// first two lines, which are never names, and up to 49 those that start a declaration. #_ stands
/// for a # with a space behind it, which cannot begin a name.
const WORDS: &str = r#"
  model record true false enum type sig rel var fact init invariant reachable scope
  set lone one some no all not and or implies iff in none
  entity behavior action transition deadlock derive const description fairness eventually
  leads_to until unless config sequence variant data ordered always unchecked export import
  guard update on expect let if then else select sum map max min keys closure
  reachableFrom withoutKeys union difference before after unchanged bool steps Int Nat
  Bool holds violated unreachable
  => -> != <= >= ++ { } [ ] ( ) : , . + - * / % & # = < > ' | " .. choose
  value where is payload #_ append tail take removeAt removeAll len at elements fold
  match includes when return checks _ step
"#;

/// What `rprob` notes of each word, as `sought` in pkgs/rprob/scanner.lyr would do it, so that a
/// model does not begin with these words.
fn write_words() {
    const PLACES: usize = 512;
    let words = || std::iter::once("").chain(WORDS.split_whitespace());
    let mut names = Vec::new();
    let mut places = vec![0u32; PLACES];
    let mut start = 0;
    for (word, number) in words().zip(1..) {
        let hash = word.bytes().fold(0u32, |hash, c| {
            (hash ^ u32::from(c)).wrapping_mul(0x9e37_79b1).wrapping_add(hash >> 17)
        });
        let hash = hash.wrapping_mul(0x9e37_79b1);
        let hash = hash ^ (hash >> 15);
        let is_name = word.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_');
        names.extend([start, word.len() as u32, 2 * u32::from(is_name), hash]);
        start += word.len() as u32;
        let free = (hash as usize..).map(|place| place % PLACES).find(|&place| places[place] == 0);
        places[free.expect("no place for a word")] = number;
    }
    let letters = words().collect::<String>().replace('"', "\\\"");
    let mut out = format!(
        "// The words with a meaning, written by reference/src/bin/tables.rs, which has their list.\n\
         let env.core.(array.(array), num.(u32), text.(str))\n\n\
         let {{pub}} letters : str := \"{letters}\"\n"
    );
    let about = "For each word where its letters start, how many they are, 2 for a name, and its hash.";
    let hashes = [
        (about, "names", &names),
        ("The number of each word and one more at the place that its hash says.", "places", &places),
    ];
    for (about, name, all) in hashes {
        let count = all.len();
        write!(out, "\n// {about}\nlet {{pub}} {name} : array u32 {count} := [").unwrap();
        for (i, x) in all.iter().enumerate() {
            let space = if i % 12 == 0 { "\n  " } else { " " };
            write!(out, "{space}{x},").unwrap();
        }
        out += "\n]\n";
    }
    std::fs::write("pkgs/rprob/known.lyr", out).unwrap();
}
