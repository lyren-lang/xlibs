//! Refutations as the solver of Lyren gives them and as `proofs/sat_refutation.lyr` reads them.

use std::io::Write;
use std::process::{Command, Stdio};

pub type Clause = Vec<usize>;
/// A clause, and the clauses from which it follows with the literals that they leave.
pub type Step = (Clause, Vec<(usize, Option<usize>)>);

/// What `refuted` in proofs says, written from its description and not from its code.
pub fn refuted(given: &[Clause], steps: &[Step]) -> bool {
    let mut at_hand = given.to_vec();
    for (new, reasons) in steps {
        let mut denied = new.clone();
        for &(i, left) in reasons {
            // Where there is no clause, the first variable or its opposite holds.
            let covered = match at_hand.get(i) {
                Some(c) => c.iter().all(|l| Some(*l) == left || denied.contains(l)),
                None => [0, 1].iter().all(|l| Some(*l) == left || denied.contains(l)),
            };
            if !covered {
                return false;
            }
            denied.extend(left.map(|l| l ^ 1));
        }
        at_hand.insert(0, new.clone());
    }
    at_hand.first().is_some_and(Vec::is_empty)
}

/// Asks the solver of Lyren for a certificate.
pub fn certificate(solver: &str, n: usize, given: &[Clause]) -> Vec<Step> {
    let mut words = vec![n];
    for c in given {
        words.push(c.len());
        words.extend(c);
    }
    let digits: String = words.iter().map(|w| format!("{:02x}{:02x}", w & 255, w >> 8)).collect();
    let input: String = digits.bytes().map(|b| format!("{b:02x}")).collect();
    let mut run = Command::new(solver)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("the solver, which just build sat makes");
    run.stdin.take().unwrap().write_all(format!("sat.certificate\t1\t{input}\n").as_bytes()).unwrap();
    let out = run.wait_with_output().expect("an answer");
    let line = String::from_utf8(out.stdout).expect("text");
    let payload = line.trim_end_matches('\n').rsplit('\t').next().unwrap_or("");
    let bytes: Vec<u8> =
        (0..payload.len() / 2).map(|i| u8::from_str_radix(&payload[i * 2..i * 2 + 2], 16).expect("hex")).collect();
    let text = String::from_utf8(bytes).expect("text");
    let mut words = text.split_whitespace().map(|w| w.parse::<usize>().expect("a number"));
    let mut steps = vec![];
    while let Some(size) = words.next() {
        let clause = words.by_ref().take(size).collect();
        let count = words.next().expect("a count");
        let mut pair = || (words.next().expect("a clause"), words.next().filter(|l| *l != 0xffff_ffff));
        let reasons = (0..count).map(|_| pair()).collect();
        steps.push((clause, reasons));
    }
    steps
}

/// The digits of the number plus 1 without the first one, so that each name has a number.
pub fn show_literal(l: usize) -> String {
    let digits = format!("{:b}", (l >> 1) + 1);
    let name = digits[1..].chars().fold("last".to_string(), |all, b| {
        format!("({} {all})", if b == '1' { "odd" } else { "even" })
    });
    format!("({name}, {})", l & 1 == 0)
}

pub fn show_clause(c: &[usize]) -> String {
    c.iter().rev().fold("empty".into(), |all, l| format!("(with_ ({}, {all}))", show_literal(*l)))
}
