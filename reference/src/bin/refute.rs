//! Proves in Lyren that the clauses or the formula of a file cannot hold.
//!
//! `refute LYR SAT FILE` takes a file in the format of DIMACS, or one of SMT-LIB with the name
//! `*.smt2`. The solver of `pkgs/sat` finds the reasons, and the dependent checker has to take
//! each of them. They go into many files, since each file has one budget. The last
//! declaration, `answer`, says that no values of the variables make all clauses hold that the
//! refutation needs, and so none make all clauses hold.
//!
//! For a formula it says that no whole numbers and truth values that fit them do so. The
//! clauses and what their variables say about the numbers come from `refute/formula.rs`.
//!
//! Neither the solver nor the search for cycles is trusted, but that the clauses and limits
//! in the files are those of the problem.

use std::collections::BTreeMap;
use std::process::exit;

#[path = "../soundness/certificate.rs"]
mod certificate;
#[path = "../refute/cycles.rs"]
mod cycles;
#[path = "../refute/formula.rs"]
mod formula;
#[path = "../refute/proof.rs"]
mod proof;
use certificate::{Clause, Step, certificate, refuted};
use cycles::{Cycle, cycles, values};
use formula::{Formula, Limit};
use proof::{Declarations, literals, name, node, refutation, tree};

/// How often to look for a shorter refutation.
const TRIES: usize = 20;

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

fn reasons(steps: &[Step]) -> usize {
    steps.iter().map(|s| s.1.len()).sum()
}

/// A refutation, and the places of the given clauses that it needs.
fn core(sat: &str, n: usize, given: &[Clause]) -> Option<(Vec<usize>, Vec<Step>)> {
    let mut steps = certificate(sat, n, given);
    if steps.is_empty() {
        return None;
    }
    let mut needed = BTreeMap::new();
    for (k, (_, why)) in steps.iter().enumerate() {
        needed.extend(why.iter().filter_map(|(at, _)| at.checked_sub(k)).map(|i| (i, 0)));
    }
    for (new, place) in needed.values_mut().enumerate() {
        *place = new;
    }
    for (k, (_, why)) in steps.iter_mut().enumerate() {
        for (at, _) in why {
            if let Some(i) = at.checked_sub(k) {
                *at = k + needed[&i];
            }
        }
    }
    Some((needed.into_keys().collect(), steps))
}

/// As core, but it looks for a short one.
fn short_core(sat: &str, n: usize, given: &[Clause]) -> Option<(Vec<usize>, Vec<Step>)> {
    let (mut places, mut steps) = core(sat, n, given)?;
    // Fewer clauses often need fewer reasons, but not always.
    for _ in 0..TRIES {
        let Some((kept, shorter)) = core(sat, n, &chosen(&places, given)) else {
            break;
        };
        if reasons(&steps) <= reasons(&shorter) {
            break;
        }
        (places, steps) = (chosen(&kept, &places), shorter);
    }
    Some((places, steps))
}

fn chosen<T: Clone>(places: &[usize], all: &[T]) -> Vec<T> {
    places.iter().map(|i| all[*i].clone()).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, lyr, sat, file] = &args[..] else { fail("refute LYR SAT FILE") };
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("{file}: {e}")));
    let formula = if file.ends_with(".smt2") {
        formula::read(&text).unwrap_or_else(|why| fail(&format!("this cannot be read: {why}")))
    } else {
        let Some((variables, clauses)) = read(&text) else { fail("this is not a file in the format of DIMACS") };
        Formula { variables, clauses, limits: vec![] }
    };
    let n = formula.variables;
    if n >= 1 << 15 || formula.clauses.iter().any(|c| c.len() >= 1 << 16) {
        fail("too many variables");
    }
    let Some(found) = all_cycles(sat, &formula) else { fail("no refutation: there are values that fit") };
    let mut all = formula.clauses.clone();
    all.extend(found.iter().map(denied));
    let Some((places, steps)) = short_core(sat, n, &all) else { fail("the solver contradicts itself") };
    let given = chosen(&places, &all);
    if !refuted(&given, &steps) {
        fail("the refutation of the solver does not hold");
    }
    let plain = places.iter().filter(|i| **i < formula.clauses.len()).count();
    let used: Vec<&Cycle> = places[plain..].iter().map(|i| &found[i - formula.clauses.len()]).collect();

    let mut said = Declarations::default();
    literals(&mut said, &given, &steps);
    let (root, from) = (node(0, given.len()), format!("p{}", steps.len() - 1));
    if used.is_empty() {
        tree(&mut said, &given, 0, given.len());
        refutation(&mut said, &given, (0, given.len(), given.len()), &steps);
        said.add(
            "answer".into(),
            format!("∀ (v : name -> bool) (claim : type 0) -> fit v {root} = true -> claim"),
            format!("no_values {root} {from}"),
        );
    } else {
        tree(&mut said, &given, 0, plain);
        tree(&mut said, &given, plain, given.len());
        let (clauses, rest) = (node(0, plain), node(plain, given.len()));
        said.define(root.clone(), "all_of", format!("both ({clauses}, {rest})"));
        let limits = numbers(&mut said, &formula, &used, plain);
        refutation(&mut said, &given, (0, plain, given.len()), &steps);
        said.add(
            "answer".into(),
            format!(
                "∀ (x : nat -> whole) (v : name -> bool) (claim : type 0) ->\n    \
                 agrees x v {limits} -> fit v {clauses} = true -> claim"
            ),
            format!("no_numbers {limits} {clauses} {rest} o{rest} {from}"),
        );
    }
    said.check(lyr).unwrap_or_else(|why| fail(&why));
    let cycles = if used.is_empty() { String::new() } else { format!(", {} cycles", used.len()) };
    println!(
        "proven: no values fit {} clauses ({plain} of them needed{cycles}, {} steps, {} reasons)",
        formula.clauses.len(),
        steps.len(),
        reasons(&steps)
    );
}

/// Enough cycles that no values of the variables are left, or none if some fit.
fn all_cycles(sat: &str, formula: &Formula) -> Option<Vec<Cycle>> {
    let mut clauses = formula.clauses.clone();
    let mut all = vec![];
    while let Some(values) = values(sat, formula.variables, &clauses) {
        let new = cycles(formula, &values);
        if new.is_empty() {
            return None;
        }
        clauses.extend(new.iter().map(denied));
        all.extend(new);
    }
    Some(all)
}

/// That not all of a cycle hold.
fn denied(cycle: &Cycle) -> Clause {
    cycle.iter().map(|(l, _)| l ^ 1).collect()
}

/// Proves the clauses from a place on, one for each cycle, and names the limits it is for.
fn numbers(said: &mut Declarations, formula: &Formula, used: &[&Cycle], place: usize) -> String {
    let show = |w: i64| format!("({}, {})", w.max(0), (-w).max(0));
    let limit = |(a, b, w): Limit| format!("(({a}, {b}), {})", show(w));
    let known: Vec<_> =
        formula.limits.iter().filter(|(v, ..)| used.iter().any(|c| c.iter().any(|(l, _)| l >> 1 == *v))).collect();
    for (v, yes, no) in &known {
        said.define(format!("v{v}"), "name", certificate::show_name(*v));
        said.define(format!("yes{v}"), "limit", limit(*yes));
        said.define(format!("no{v}"), "limit", limit(*no));
    }
    let known: Vec<usize> = known.iter().map(|k| k.0).collect();
    let root = limits(said, &known, 0, known.len());
    said.add(format!("i{root}"), format!("inside {root} {root}"), format!("all_limits {root}"));
    told(said, &known, &root, 0, known.len());
    for (k, cycle) in used.iter().enumerate() {
        let start = cycle[0].1.0;
        let c = format!("c{}", place + k);
        let (mut value, mut clause, mut above) = (format!("(stand {root} {start})"), "empty".to_string(), (0, 0));
        let mut to = start;
        for (l, (a, b, w)) in cycle.iter().rev() {
            assert_eq!(*b, to, "a cycle");
            let sum = (above.0 + w.max(&0), above.1 + (-w).max(0));
            value = format!(
                "(onward {{all := {root}}} {{f := {clause}}} {{a := {a}}} {{b := {b}}} {{c := {start}}} \
                 {{w := {}}} {{u := ({}, {})}} {} t{} {value})",
                show(*w),
                above.0,
                above.1,
                name(*l),
                name(*l)
            );
            clause = format!("(with_ ({}, {clause}))", name(l ^ 1));
            (above, to) = (sum, *a);
        }
        said.define(format!("h{k}"), "whole", format!("({}, {})", above.0, above.1));
        said.weigh(format!("r{k}"), format!("walk {root} {c} (({start}, {start}), h{k})"), value, 1 + cycle.len());
        let below = above.1 - above.0 - 1;
        said.add(
            format!("z{k}"),
            format!("always {root} (single {c})"),
            format!("round {c} {start} h{k} r{k} (short {{w := h{k}}} {{k := {below}}} refl)"),
        );
    }
    hold(said, &root, place, place, place + used.len());
    root
}

fn limits(said: &mut Declarations, known: &[usize], from: usize, to: usize) -> String {
    let value = if to - from == 1 {
        let v = known[from];
        format!("says (v{v}, (yes{v}, no{v}))")
    } else {
        let half = usize::midpoint(from, to);
        let (a, b) = (limits(said, known, from, half), limits(said, known, half, to));
        format!("more ({a}, {b})")
    };
    let here = format!("s{from}_{to}");
    said.define(here.clone(), "limits", value);
    here
}

/// What each literal of the known variables says.
fn told(said: &mut Declarations, known: &[usize], root: &str, from: usize, to: usize) {
    let here = format!("is{from}_{to}");
    if to - from == 1 {
        let v = known[from];
        for (l, what, law) in [(v * 2, "yes", "if_true"), (v * 2 + 1, "no", "if_false")] {
            said.add(
                format!("t{}", name(l)),
                format!("tells {root} {} {what}{v}", name(l)),
                format!("{law} {root} v{v} yes{v} no{v} {here}"),
            );
        }
        return;
    }
    let half = usize::midpoint(from, to);
    let (a, b) = (format!("s{from}_{half}"), format!("s{half}_{to}"));
    for (law, part, from, to) in [("first_limits", &a, from, half), ("other_limits", &b, half, to)] {
        said.add(format!("i{part}"), format!("inside {root} {part}"), format!("{law} {root} {a} {b} {here}"));
        told(said, known, root, from, to);
    }
}

/// That all clauses for the cycles hold.
fn hold(said: &mut Declarations, root: &str, first: usize, from: usize, to: usize) {
    let here = node(from, to);
    let value = if to - from == 1 {
        format!("z{}", from - first)
    } else {
        let half = usize::midpoint(from, to);
        hold(said, root, first, from, half);
        hold(said, root, first, half, to);
        let (a, b) = (node(from, half), node(half, to));
        format!("both_always {a} {b} o{a} o{b}")
    };
    said.add(format!("o{here}"), format!("always {root} {here}"), value);
}
