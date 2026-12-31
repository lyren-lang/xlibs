//! Statements in the temporal logic of `proofs/tla.lyr`, and answers of its model checker.

use super::solver::{IMPORTS, either, table};
use super::{Case, Dice, definitions};

const TLA: &str = include_str!("../../../proofs/tla.lyr");
const CHECKED: &str = include_str!("../../../proofs/tla_checked.lyr");
const JUGS: &str = include_str!("../../../proofs/tla_die_hard_states.lyr");
const TERMS: &str = include_str!("../../../proofs/smt_terms.lyr");
const CLAUSES: &str = include_str!("../../../proofs/smt_clauses.lyr");

/// Over states 0, 1 and 2.
#[derive(Clone)]
enum Formula {
    Now([bool; 3]),
    Step([[bool; 3]; 3]),
    /// The step, or one that changes nothing.
    Square([[bool; 3]; 3]),
    Always(Box<Formula>),
    Eventually(Box<Formula>),
    LeadsTo([bool; 3], Box<Formula>),
    Both(Box<Formula>, Box<Formula>),
    Either(Box<Formula>, Box<Formula>),
}
use Formula::*;

/// The state at a time. The last one stays for ever.
fn at(states: &[usize], time: usize) -> usize {
    states[time.min(states.len() - 1)]
}

impl Formula {
    fn draw(d: &mut Dice, depth: u32) -> Self {
        let sub = |d: &mut Dice| Box::new(Self::draw(d, depth - 1));
        let row = |d: &mut Dice| [0; 3].map(|_| d.below(3) != 0);
        match if depth == 0 { d.below(3) } else { 3 + d.below(6) } {
            0 => Now(row(d)),
            1 => Step([0; 3].map(|_| row(d))),
            2 => Square([0; 3].map(|_| row(d))),
            3 | 4 => Always(sub(d)),
            5 => Eventually(sub(d)),
            6 => LeadsTo(row(d), sub(d)),
            7 => Both(sub(d), sub(d)),
            _ => Either(sub(d), sub(d)),
        }
    }

    fn holds(&self, s: &[usize], time: usize) -> bool {
        // Later times look like the last one.
        let mut later = time..=time.max(s.len() - 1);
        let (x, y) = (at(s, time), at(s, time + 1));
        match self {
            Now(p) => p[x],
            Step(a) => a[x][y],
            Square(a) => a[x][y] || x == y,
            Always(f) => later.all(|t| f.holds(s, t)),
            Eventually(f) => later.any(|t| f.holds(s, t)),
            LeadsTo(p, f) => later.all(|t| !p[at(s, t)] || (t..=t.max(s.len() - 1)).any(|t| f.holds(s, t))),
            Both(f, g) => f.holds(s, time) && g.holds(s, time),
            Either(f, g) => f.holds(s, time) || g.holds(s, time),
        }
    }

    /// Turns one entry of one table around.
    fn flip(&mut self, d: &mut Dice) {
        match self {
            Now(p) => flip(p, d),
            Step(a) | Square(a) => flip(&mut a[d.below(3) as usize], d),
            LeadsTo(p, _) if d.below(2) == 0 => flip(p, d),
            Always(f) | Eventually(f) | LeadsTo(_, f) => f.flip(d),
            Both(f, g) | Either(f, g) => {
                if d.below(2) == 0 {
                    f.flip(d)
                } else {
                    g.flip(d)
                }
            }
        }
    }

    /// Declares the formula and its parts. A name says where a part stands: `fab` is the second
    /// part of the first part of `f`.
    fn declare(&self, name: &str, out: &mut String) {
        let row = |p: &[bool; 3]| table("bool", p.map(|b| b.to_string()));
        let two = |a: &[[bool; 3]; 3]| table("nat -> bool", a.map(|p| format!("({})", row(&p))));
        let step = format!("| (x y : nat) -> t{name} x y = true");
        for (part, f) in self.parts() {
            f.declare(&format!("{name}{part}"), out);
        }
        *out += &match self {
            Now(p) | LeadsTo(p, _) => format!("let t{name} : nat -> bool :=\n  {}\n\n", row(p)),
            Step(a) | Square(a) => format!("let t{name} : nat -> nat -> bool :=\n  {}\n\n", two(a)),
            _ => String::new(),
        };
        let now = format!("(now {{s := nat}} (| (x : nat) -> t{name} x = true))");
        let body = match self {
            Now(_) => now,
            Step(_) => format!("step {{s := nat}} ({step})"),
            Square(_) => {
                format!("step {{s := nat}} (square {{s := nat}} {{t := nat}} ({step}) (| (x : nat) -> x))")
            }
            Always(_) => format!("always {{s := nat}} {name}a"),
            Eventually(_) => format!("eventually {{s := nat}} {name}a"),
            LeadsTo(..) => format!("leads_to {{s := nat}} {now} {name}a"),
            Both(..) => format!("| (b : behaviour nat) -> (one : {name}a b, two : {name}b b)"),
            Either(..) => format!("| (b : behaviour nat) -> either ({name}a b) ({name}b b)"),
        };
        *out += &format!("let {name} : formula nat :=\n  {body}\n\n");
    }

    fn parts(&self) -> Vec<(char, &Formula)> {
        match self {
            Now(_) | Step(_) | Square(_) => vec![],
            Always(f) | Eventually(f) | LeadsTo(_, f) => vec![('a', f)],
            Both(f, g) | Either(f, g) => vec![('a', f), ('b', g)],
        }
    }

    /// A proof that the formula holds for b, which is what is left of the states at a time.
    fn proof(&self, s: &[usize], name: &str, b: &str, time: usize, names: &mut u32) -> String {
        let after = |n: &str| format!("(after {{s := nat}} ({n}) {b})");
        let found = |f: &Formula, b: &str, time: usize, names: &mut u32| {
            let more = (0..s.len()).find(|n| f.holds(s, time + n)).expect("a time at which it holds");
            let there = format!("(after {{s := nat}} {more} {b})");
            format!("(steps := {more}, holds := {})", f.proof(s, &format!("{name}a"), &there, time + more, names))
        };
        match self {
            Now(_) | Step(_) => "refl".into(),
            Square(a) => {
                let (x, y) = (at(s, time), at(s, time + 1));
                let sides = format!("{{a := t{name} ({b} 0) ({b} 1) = true}} {{b := {b} 1 = {b} 0}}");
                format!("({} {sides} refl)", if a[x][y] { "left" } else { "right" })
            }
            Eventually(f) => found(f, b, time, names),
            Both(f, g) => {
                let one = f.proof(s, &format!("{name}a"), b, time, names);
                format!("(one := {one}, two := {})", g.proof(s, &format!("{name}b"), b, time, names))
            }
            Either(f, g) => {
                let sides = format!("{{a := {name}a {b}}} {{b := {name}b {b}}}");
                if f.holds(s, time) {
                    format!("(left {sides} {})", f.proof(s, &format!("{name}a"), b, time, names))
                } else {
                    format!("(right {sides} {})", g.proof(s, &format!("{name}b"), b, time, names))
                }
            }
            Always(_) | LeadsTo(..) => {
                // What has to hold after n steps, and a proof for the time that this is.
                let says = |n: &str| match self {
                    LeadsTo(..) => {
                        format!("t{name} ({b} ({n})) = true -> eventually {{s := nat}} {name}a {}", after(n))
                    }
                    _ => format!("{name}a {}", after(n)),
                };
                let one = |n: &str, time: usize, names: &mut u32| match self {
                    LeadsTo(p, f) => {
                        *names += 1;
                        let h = format!("h{names}");
                        let shown = if p[at(s, time)] {
                            found(f, &after(n), time, names)
                        } else {
                            format!("absurd (eventually {{s := nat}} {name}a {}) {h}", after(n))
                        };
                        format!("(| ({h} : t{name} ({b} ({n})) = true) -> {shown})")
                    }
                    Always(f) => f.proof(s, &format!("{name}a"), &after(n), time, names),
                    _ => unreachable!("only these two speak of all times"),
                };
                // Each time up to the last state by itself, and then all others at once.
                let left = (s.len() - 1).saturating_sub(time);
                *names += 1;
                let n = format!("n{names}");
                let mut out = one(&format!("{n} + {left}"), time + left, names);
                for k in (0..left).rev() {
                    let first = one(&k.to_string(), time + k, names);
                    out = format!(
                        "(elim (| (m : nat) -> {}) {first} (| ({n} : nat) (r : {}) -> {out}) {n})",
                        says(&format!("m + {k}")),
                        says(&format!("{n} + {k}")),
                    );
                }
                format!("(| ({n} : nat) -> {out})")
            }
        }
    }
}

fn flip(row: &mut [bool; 3], d: &mut Dice) {
    let i = d.below(3) as usize;
    row[i] = !row[i];
}

fn row_of(states: &[usize]) -> String {
    states.iter().rev().fold("end".into(), |rest, s| format!("(more ({s}, {rest}))"))
}

/// A formula about one behaviour. Where it does not hold, the proof is one for a formula that
/// has other entries in its tables and does.
pub fn formula(d: &mut Dice) -> Option<Case> {
    let states: Vec<usize> = (0..1 + d.below(4)).map(|_| d.below(3) as usize).collect();
    let depth = 1 + d.below(3) as u32;
    let right = Formula::draw(d, depth);
    if !right.holds(&states, 0) {
        return None;
    }
    let tla = [
        "never",
        "either",
        "behaviour",
        "formula",
        "after",
        "action",
        "now",
        "step",
        "always",
        "eventually",
        "leads_to",
        "square",
    ];
    let head = format!(
        "{IMPORTS}{}{}{}{}let b : behaviour nat := run {{s := nat}} {} {}\n\n",
        definitions(TERMS, &["one"]),
        definitions(CLAUSES, &["absurd"]),
        definitions(TLA, &tla),
        definitions(CHECKED, &["row", "run"]),
        row_of(&states[1..]),
        states[0]
    );
    let proof = right.proof(&states, "f", "b", 0, &mut 0);
    let says = |f: &Formula| {
        let mut out = head.clone();
        f.declare("f", &mut out);
        format!("{out}let r : f b := {proof}\n")
    };
    let source = says(&right);
    if d.below(2) == 0 {
        return Some(Case { kind: "behaviour", wrong: false, base: "", source, twin: None });
    }
    let mut other = right.clone();
    for _ in 0..20 {
        other.flip(d);
        if !other.holds(&states, 0) {
            return Some(Case { kind: "behaviour", wrong: true, base: "", source: says(&other), twin: Some(source) });
        }
    }
    None
}

/// The answer of the model checker for a machine with three states.
pub fn machine(d: &mut Dice) -> Case {
    let some = |d: &mut Dice, all: u64| -> Vec<usize> { (0..d.below(all)).map(|_| d.below(3) as usize).collect() };
    let (inits, follow) = (some(d, 3), [0; 3].map(|_| some(d, 3)));
    let good = [0; 3].map(|_| d.below(5) != 0);
    // Mostly the states that can be reached.
    let mut seen = inits.clone();
    for _ in 0..3 {
        let next: Vec<usize> = seen.iter().flat_map(|&x| follow[x].clone()).collect();
        seen.extend(next);
        seen.sort_unstable();
        seen.dedup();
    }
    if d.below(4) == 0 {
        seen.pop();
    }
    let answer = inits.iter().all(|x| seen.contains(x))
        && seen.iter().all(|&x| good[x] && follow[x].iter().all(|y| seen.contains(y)));
    let head = format!(
        "{IMPORTS}{}{}{}{}let follow : nat -> row nat :=\n  {}\n\nlet good : nat -> bool :=\n  {}\n\n",
        definitions(TERMS, &["when_true"]),
        definitions(CLAUSES, &["and", "or"]),
        definitions(JUGS, &["same_nat"]),
        definitions(CHECKED, &["row", "all", "is_in", "checked"]),
        table("row nat", follow.map(|r| row_of(&r))),
        table("bool", good.map(|b| b.to_string())),
    );
    let says = |answer: bool| {
        let (inits, seen) = (row_of(&inits), row_of(&seen));
        format!("{head}let r : checked {{s := nat}} same_nat {inits} follow good {seen} = {answer} := refl\n")
    };
    either("machine", d, says(answer), says(!answer))
}
