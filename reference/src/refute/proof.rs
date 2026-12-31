//! Declarations of a proof in Lyren, and the files that they go into.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;
use std::process::Command;

use super::certificate::{Clause, Step, show_literal};

const PROOFS: [&str; 9] = [
    "smt_terms",
    "smt_folding",
    "smt_clauses",
    "smt_cycles",
    "sat_refutation",
    "sat_refutation_law",
    "smt_refutation_law",
    "smt_formula",
    "smt_formula_law",
];

pub fn name(l: usize) -> String {
    format!("{}{}", if l & 1 == 0 { 'a' } else { 'n' }, l >> 1)
}

pub fn clause_of(c: &[usize]) -> String {
    c.iter().rev().fold("empty".into(), |all, l| format!("(with_ ({}, {all}))", name(*l)))
}

/// The name of the given clauses from one number to another.
pub fn node(from: usize, to: usize) -> String {
    format!("g{from}_{to}")
}

pub fn tree(all: &mut Declarations, given: &[Clause], from: usize, to: usize) {
    let value = if to - from == 1 {
        all.define(format!("c{from}"), "clause", clause_of(&given[from]));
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
        return all.add(
            format!("e{from}"),
            format!("entails {root} c{from}"),
            format!("one_of {root} c{from} w{here}"),
        );
    }
    let half = usize::midpoint(from, to);
    let (a, b) = (node(from, half), node(half, to));
    for (law, part, from, to) in [("left_of", &a, from, half), ("right_of", &b, half, to)] {
        all.add(format!("w{part}"), format!("within {root} {part}"), format!("{law} {root} {a} {b} w{here}"));
        facts(all, root, from, to);
    }
}

/// The literals that all of this uses.
pub fn literals(said: &mut Declarations, given: &[Clause], steps: &[Step]) {
    let used: BTreeSet<usize> =
        given.iter().flatten().copied().chain(steps.iter().flat_map(|s| s.1.iter().filter_map(|r| r.1))).collect();
    // A step denies what a clause leaves.
    for l in used.iter().flat_map(|l| [*l, l ^ 1]).collect::<BTreeSet<_>>() {
        said.define(name(l), "literal", show_literal(l));
    }
}

/// That each of the given clauses holds if all do, and then each clause of the steps.
pub fn refutation(said: &mut Declarations, given: &[Clause], steps: &[Step]) {
    let root = &node(0, given.len());
    said.add(format!("w{root}"), format!("within {root} {root}"), format!("all_given {root}"));
    facts(said, root, 0, given.len());
    for (k, (clause, why)) in steps.iter().enumerate() {
        // The newest clause is number 0, and the given ones come last.
        let fact = |at: usize| match at.checked_sub(k) {
            None => format!("p{}", k - 1 - at),
            Some(i) => format!("e{i}"),
        };
        let says = |at: usize| match at.checked_sub(k) {
            None => format!("f{}_0", k - 1 - at),
            Some(i) => format!("c{i}"),
        };
        let size_of = |at: usize| at.checked_sub(k).map_or_else(|| steps[k - 1 - at].0.len(), |i| given[i].len());
        const COST: usize = 40;
        // One budget has no room for a long row.
        const ROW: usize = 8;
        let (conflict, rows) = why.split_last().expect("a conflict");
        let denied = |part: usize| format!("f{k}_{part}");
        let shown = |part: usize| {
            if part == 0 { format!("p{k}") } else { format!("p{k}_{part}") }
        };
        said.define(denied(0), "clause", clause_of(clause));
        let parts: Vec<_> = rows.chunks(ROW).collect();
        for (i, part) in parts.iter().enumerate() {
            let more = part
                .iter()
                .fold(denied(i), |all, (_, l)| format!("(with_ ({}, {all}))", name(l.expect("a literal") ^ 1)));
            said.define(denied(i + 1), "clause", more);
        }
        let last = parts.len();
        said.add(
            shown(last),
            format!("entails {root} {}", denied(last)),
            format!("by_conflict {root} {} {} {} refl", denied(last), says(conflict.0), fact(conflict.0)),
        );
        for (i, part) in parts.iter().enumerate().rev() {
            let row = part.iter().rev().fold(format!("(no_row {root})"), |all, (at, l)| {
                format!("(row {} {} {all})", name(l.expect("a literal")), fact(*at))
            });
            let (from, to) = (denied(i), denied(i + 1));
            said.weigh(
                shown(i),
                format!("entails {root} {from}"),
                format!("by_row {from} {to} {row} refl refl {}", shown(i + 1)),
                1 + part
                    .iter()
                    .map(|(at, _)| (size_of(*at) + 2) * (clause.len() + i * ROW + part.len()))
                    .sum::<usize>()
                    / COST,
            );
        }
    }
}

/// Declarations one after the other, of which each may use those before it.
#[derive(Default)]
pub struct Declarations(Vec<(String, String, usize)>);

impl Declarations {
    pub fn define(&mut self, name: String, of: &str, value: String) {
        self.0.push((name.clone(), format!("let {{pub}} {name} : {of} := {value}\n"), 1));
    }

    pub fn add(&mut self, name: String, says: String, value: String) {
        self.weigh(name, says, value, 1);
    }

    /// One that takes the checker as long as so many others.
    pub fn weigh(&mut self, name: String, says: String, value: String, weight: usize) {
        self.0.push((name.clone(), format!("let {{pub}} {name} : {says} :=\n  opaque {value}\n"), weight));
    }

    /// Puts them into files, each with room for so many, and gives the name of the last one.
    fn save(&self, most: usize, save: &dyn Fn(&str, &str)) -> String {
        let mut parts = vec![vec![]];
        let mut room = most;
        for (name, text, weight) in &self.0 {
            if room < *weight {
                parts.push(vec![]);
                room = most;
            }
            room = room.saturating_sub(*weight);
            parts.last_mut().expect("a part").push((name.as_str(), text));
        }
        let place: BTreeMap<&str, usize> =
            parts.iter().enumerate().flat_map(|(i, p)| p.iter().map(move |(n, _)| (*n, i))).collect();
        let known = [
            ("sat_refutation", "clause empty even last literal name odd with_"),
            (
                "sat_refutation_law",
                "all_given all_of both by_conflict by_row entails fit left_of no_row no_values one_of right_of row single \
                 within",
            ),
            ("smt_cycles", "short whole"),
            (
                "smt_refutation_law",
                "all_limits always first_limits if_false if_true inside limit limits more onward other_limits round says \
                 stand tells walk",
            ),
            (
                "smt_formula",
                "alike also apart at_most choose deny either fact formula implies join no not source sure truth unlike \
                 value yes",
            ),
            (
                "smt_formula_law",
                "backs blank both_copy both_fit both_held copies copy cycles_held first_part fits gate_down gate_up held \
                 last_back limit_fits next_back no_solution node part root_any root_one second_part stands stands_false \
                 stands_true sure_held table whole_part",
            ),
        ];
        let mut file = String::new();
        for (i, part) in parts.iter().enumerate() {
            let body = part.iter().fold(String::new(), |all, (_, d)| all + "\n" + d.as_str());
            let used: BTreeSet<&str> = body.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').collect();
            let mut text =
                "let env.core.(bool.(bool, false, true), num.(nat), proof.(refl), universe.(type))\n".to_string();
            let mut import = |from: &str, names: Vec<&str>| {
                if !names.is_empty() {
                    let _ = writeln!(text, "let env.{from}.({})", names.join(", "));
                }
            };
            for (from, words) in known {
                import(from, words.split(' ').filter(|w| used.contains(w)).collect());
            }
            for from in 0..i {
                let names = used.iter().copied().filter(|n| place.get(n) == Some(&from)).collect();
                import(&format!("part{from}"), names);
            }
            file = format!("part{i}");
            save(&file, &(text + &body));
        }
        file
    }
    /// Has the dependent checker look at all of it.
    pub fn check(&self, lyr: &str) -> Result<(), String> {
        let dir = Path::new(".work/refutation");
        std::fs::create_dir_all(dir).expect("a folder in .work");
        let save =
            |name: &str, text: &str| std::fs::write(dir.join(format!("{name}.lyr")), text).expect("a file in .work");
        for name in PROOFS {
            let text = std::fs::read_to_string(format!("proofs/{name}.lyr")).expect("the proofs");
            // All files together have a limit, so these go without their comments.
            save(name, &text.lines().filter(|l| !l.starts_with("//")).fold(String::new(), |all, l| all + l + "\n"));
        }
        // A large file is past the budget, and many small ones are too much together. Which of
        // the two comes first differs, so this tries some sizes.
        let mut why = String::new();
        let proven = [200, 260, 140, 320, 100].into_iter().any(|room| {
            let last = self.save(room, &save);
            let out = Command::new(lyr)
                .args(["check", "--dependent"])
                .arg(dir.join(format!("{last}.lyr")))
                .output()
                .expect("lyr runs");
            why = String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
            let taken = out.status.success() && why.trim().is_empty();
            if why.trim().is_empty() {
                // Lyren says nothing if a file and its imports are too large together.
                why = "the refutation is too large for the checker".into();
            }
            taken
        });
        if proven { Ok(()) } else { Err(format!("no proof: {}", why.trim())) }
    }
}
