//! Proves in Lyren that the clauses of a file cannot all hold.
//!
//! `refute LYR SAT FILE` takes a file in the format of DIMACS. The solver of `pkgs/sat` finds
//! the reasons, and the dependent checker has to take each of them. They go into many files,
//! since each file has one budget. The last declaration, `answer`, says that no values of
//! the variables make all clauses hold. Neither the solver nor this program is trusted, but
//! that the clauses in `given0.lyr` and so on are those of the file.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;
use std::process::{Command, exit};

#[path = "../soundness/certificate.rs"]
mod certificate;
use certificate::{Clause, certificate, refuted, show_clause, show_literal};

const PROOFS: [&str; 5] = ["smt_terms", "smt_folding", "smt_clauses", "sat_refutation", "sat_refutation_law"];

fn fail(why: &str) -> ! {
    eprintln!("{why}");
    exit(1);
}

fn read(text: &str) -> Option<(usize, Vec<Clause>)> {
    let mut lines = text.lines().filter(|l| !l.starts_with('c'));
    let n = lines.next()?.strip_prefix("p cnf ")?.split_whitespace().next()?.parse().ok()?;
    let mut all: Vec<Clause> = vec![];
    let mut clause: Clause = vec![];
    for word in lines.take_while(|l| !l.starts_with('%')).flat_map(str::split_whitespace) {
        let l: i64 = word.parse().ok()?;
        let v = usize::try_from(l.unsigned_abs()).ok()?;
        match v {
            0 => all.push(std::mem::take(&mut clause)),
            _ if v > n => return None,
            _ => {
                let l = (v - 1) * 2 + usize::from(l < 0);
                if !clause.contains(&l) {
                    clause.push(l);
                }
            }
        }
    }
    clause.is_empty().then_some((n, all))
}

/// The name of the given clauses from one number to another.
fn node(from: usize, to: usize) -> String {
    format!("g{from}_{to}")
}

fn tree(all: &mut Declarations, given: &[Clause], from: usize, to: usize) {
    let value = if to - from == 1 {
        all.define(format!("c{from}"), "clause", show_clause(&given[from]));
        format!("single c{from}")
    } else {
        let half = usize::midpoint(from, to);
        tree(all, given, from, half);
        tree(all, given, half, to);
        format!("both ({}, {})", node(from, half), node(half, to))
    };
    all.define(node(from, to), "all_of", value);
}

/// That each of the clauses holds if all do.
fn facts(all: &mut Declarations, root: &str, from: usize, to: usize) {
    let here = node(from, to);
    if to - from == 1 {
        return all.add(format!("e{from}"), format!("entails {root} c{from}"), format!("one_of {root} c{from} w{here}"));
    }
    let half = usize::midpoint(from, to);
    let (a, b) = (node(from, half), node(half, to));
    for (law, part) in [("left_of", &a), ("right_of", &b)] {
        all.add(format!("w{part}"), format!("within {root} {part}"), format!("{law} {root} {a} {b} w{here}"));
    }
    facts(all, root, from, half);
    facts(all, root, half, to);
}

/// Declarations one after the other, of which each may use those before it.
#[derive(Default)]
struct Declarations(Vec<(String, String)>);

impl Declarations {
    fn define(&mut self, name: String, of: &str, value: String) {
        self.0.push((name.clone(), format!("let {{pub}} {name} : {of} := {value}\n")));
    }

    fn add(&mut self, name: String, says: String, value: String) {
        self.0.push((name.clone(), format!("let {{pub}} {name} : {says} :=\n  opaque {value}\n")));
    }

    /// Puts them into files, each with room for so many, and gives the name of the last one.
    fn save(&self, save: &dyn Fn(&str, &str)) -> String {
        const ROOM: usize = 128;
        let place: BTreeMap<&str, usize> = self.0.iter().enumerate().map(|(i, (n, _))| (n.as_str(), i / ROOM)).collect();
        let laws = [
            "all_given", "all_of", "both", "by_conflict", "by_reason", "entails", "fit", "left_of", "no_values",
            "one_of", "right_of", "single", "within",
        ];
        let words = ["clause", "empty", "even", "last", "name", "odd", "with_"];
        let mut file = String::new();
        for (i, part) in self.0.chunks(ROOM).enumerate() {
            let body = part.iter().fold(String::new(), |all, (_, d)| all + "\n" + d);
            let used: BTreeSet<&str> = body.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
            let mut text = "let env.core.(bool.(bool, false, true), proof.(refl), universe.(type))\n".to_string();
            let mut import = |from: &str, names: Vec<&str>| {
                if !names.is_empty() {
                    let _ = writeln!(text, "let env.{from}.({})", names.join(", "));
                }
            };
            import("sat_refutation", words.into_iter().filter(|w| used.contains(w)).collect());
            import("sat_refutation_law", laws.into_iter().filter(|w| used.contains(w)).collect());
            for from in 0..i {
                let names = used.iter().copied().filter(|n| place.get(n) == Some(&from)).collect();
                import(&format!("part{from}"), names);
            }
            file = format!("part{i}");
            save(&file, &(text + &body));
        }
        file
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, lyr, sat, file] = &args[..] else { fail("refute LYR SAT FILE") };
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("{file}: {e}")));
    let Some((n, given)) = read(&text) else { fail("this is not a file in the format of DIMACS") };
    if n >= 1 << 15 || given.iter().any(|c| c.len() >= 1 << 16) {
        fail("too many variables");
    }
    let steps = certificate(sat, n, &given);
    if steps.is_empty() {
        fail("the solver has no refutation, so there may be values that fit");
    }
    if !refuted(&given, &steps) {
        fail("the refutation of the solver does not hold");
    }

    let dir = Path::new(".work/refutation");
    std::fs::create_dir_all(dir).expect("a folder in .work");
    let save = |name: &str, text: &str| std::fs::write(dir.join(format!("{name}.lyr")), text).expect("a file in .work");
    for name in PROOFS {
        save(name, &std::fs::read_to_string(format!("proofs/{name}.lyr")).expect("the proofs"));
    }
    let mut all = Declarations::default();
    tree(&mut all, &given, 0, given.len());
    let root = node(0, given.len());
    all.add(format!("w{root}"), format!("within {root} {root}"), format!("all_given {root}"));
    facts(&mut all, &root, 0, given.len());
    for (k, (clause, why)) in steps.iter().enumerate() {
        all.define(format!("f{k}_0"), "clause", show_clause(clause));
        for (j, l) in why.iter().filter_map(|(_, l)| *l).enumerate() {
            all.define(format!("f{k}_{}", j + 1), "clause", format!("with_ ({}, f{k}_{j})", show_literal(l ^ 1)));
        }
        for (j, (at, left)) in why.iter().enumerate().rev() {
            // The newest clause is number 0, and the given ones come last.
            let (c, fact) = match at.checked_sub(k) {
                None => (format!("f{}_0", k - 1 - at), format!("p{}_0", k - 1 - at)),
                Some(i) => (format!("c{i}"), format!("e{i}")),
            };
            let value = match left {
                None => format!("by_conflict {root} f{k}_{j} {c} {fact} refl"),
                Some(l) => {
                    format!("by_reason {root} {} f{k}_{j} {c} {fact} refl p{k}_{}", show_literal(*l), j + 1)
                }
            };
            all.add(format!("p{k}_{j}"), format!("entails {root} f{k}_{j}"), value);
        }
    }
    let k = steps.len();
    all.add(
        "answer".into(),
        format!("∀ (v : name -> bool) (claim : type 0) -> fit v {root} = true -> claim"),
        format!("no_values {root} p{}_0", k - 1),
    );
    let last = all.save(&save);
    let out = Command::new(lyr)
        .args(["check", "--dependent"])
        .arg(dir.join(format!("{last}.lyr")))
        .output()
        .expect("lyr runs");
    let said = String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || !said.trim().is_empty() {
        // Lyren says nothing if a file and its imports are too large together.
        let why = if said.trim().is_empty() { "the refutation is too large for the checker" } else { said.trim() };
        fail(&format!("no proof: {why}"));
    }
    let reasons: usize = steps.iter().map(|s| s.1.len()).sum();
    println!("proven: no values fit {} clauses ({k} steps, {reasons} reasons)", given.len());
}
