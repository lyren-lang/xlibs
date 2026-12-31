//! Proves in Lyren that the clauses or the formula of a file cannot hold.
//!
//! `refute LYR SAT FILE` takes a file in the format of DIMACS, or one of SMT-LIB with the name
//! `*.smt2`. The solver of `pkgs/sat` finds the reasons, and the dependent checker has to take
//! each of them. They go into many files, since each file has one budget. The last
//! declaration, `answer`, says that no values of the variables make all clauses hold that the
//! refutation needs, and so none make all clauses hold.
//!
//! For a formula it says that no whole numbers and truth values make the formula hold. How
//! the clauses follow from it is a part of the proof.
//!
//! Neither the solver, nor the clauses of a formula, nor the search for cycles is trusted.
//! What is trusted is that the files have the clauses of the problem, or the formula as
//! `refute/formula.rs` reads it.

use std::collections::BTreeMap;
use std::process::exit;

#[path = "../soundness/certificate.rs"]
mod certificate;
#[path = "../refute/clauses.rs"]
mod clauses;
#[path = "../refute/cycles.rs"]
mod cycles;
#[path = "../refute/formula.rs"]
mod formula;
#[path = "../refute/proof.rs"]
mod proof;
#[path = "../refute/statement.rs"]
mod statement;
use certificate::{Clause, Step, certificate, refuted};
use clauses::{Clauses, Core};
use cycles::{Cycle, cycles, values};
use proof::{Declarations, literals, node, refutation, tree};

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

/// What there is to refute.
struct Problem {
    clauses: Clauses,
    variables: usize,
    /// The formula of each assertion with its core, and the cores of the rows of them.
    asserted: Vec<(formula::Source, usize)>,
    rows: Vec<usize>,
}

fn read_formula(text: &str) -> Result<Problem, String> {
    let mut clauses = Clauses::default();
    let mut asserted: Vec<_> =
        formula::read(text)?.into_iter().map(|s| (clauses.core(&s), s)).map(|(c, s)| (s, c)).collect();
    if asserted.is_empty() {
        let yes = formula::Source::Yes;
        asserted.push((yes.clone(), clauses.core(&yes)));
    }
    let mut rows = vec![asserted[asserted.len() - 1].1];
    for (_, core) in asserted.iter().rev().skip(1) {
        rows.push(clauses.place(Core::Join(*core, rows[rows.len() - 1])));
    }
    rows.reverse();
    clauses.hold(None, rows[0]);
    let variables = clauses.variables.len();
    Ok(Problem { clauses, variables, asserted, rows })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, lyr, sat, file] = &args[..] else { fail("refute LYR SAT FILE") };
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| fail(&format!("{file}: {e}")));
    let problem = if file.ends_with(".smt2") {
        read_formula(&text).unwrap_or_else(|why| fail(&format!("this cannot be read: {why}")))
    } else {
        let Some((variables, all)) = read(&text) else { fail("this is not a file in the format of DIMACS") };
        let mut clauses = Clauses::default();
        clauses.clauses = all;
        Problem { clauses, variables, asserted: vec![], rows: vec![] }
    };
    let (n, clauses) = (problem.variables, &problem.clauses.clauses);
    if n >= 1 << 15 || clauses.iter().any(|c| c.len() >= 1 << 16) {
        fail("too many variables");
    }
    let Some(found) = all_cycles(sat, &problem) else { fail("no refutation: there are values that fit") };
    let mut all = clauses.clone();
    all.extend(found.iter().map(denied));
    let Some((places, steps)) = short_core(sat, n, &all) else { fail("the solver contradicts itself") };
    let given = chosen(&places, &all);
    if !refuted(&given, &steps) {
        fail("the refutation of the solver does not hold");
    }
    let (kept, new): (Vec<usize>, Vec<usize>) = places.iter().partition(|i| **i < clauses.len());
    let used: Vec<&Cycle> = new.iter().map(|i| &found[i - clauses.len()]).collect();

    let mut said = Declarations::default();
    literals(&mut said, &given, &steps);
    tree(&mut said, &given, 0, given.len());
    refutation(&mut said, &given, &steps);
    let (root, last) = (node(0, given.len()), format!("p{}", steps.len() - 1));
    if problem.asserted.is_empty() {
        said.add(
            "answer".into(),
            format!("∀ (v : name -> bool) (claim : type 0) -> fit v {root} = true -> claim"),
            format!("no_values {root} {last}"),
        );
    } else {
        statement::statement(&mut said, &problem, &given, &kept, &used);
        said.add(
            "answer".into(),
            "∀ (x : nat -> whole) (p : nat -> bool) (claim : type 0) ->\n    value x p asserted0 = true -> claim"
                .into(),
            format!("no_solution {root} copy0 h{root} {last}"),
        );
    }
    said.check(lyr).unwrap_or_else(|why| fail(&why));
    let size = format!("{} steps, {} reasons", steps.len(), reasons(&steps));
    if problem.asserted.is_empty() {
        println!("proven: no values fit {} clauses ({} of them needed, {size})", clauses.len(), kept.len());
    } else {
        println!("proven: no values fit the formula ({} clauses, {} cycles, {size})", kept.len(), used.len());
    }
}

/// Enough cycles that no values of the variables are left, or none if some fit.
fn all_cycles(sat: &str, problem: &Problem) -> Option<Vec<Cycle>> {
    let mut clauses = problem.clauses.clauses.clone();
    let mut all = vec![];
    while let Some(values) = values(sat, problem.variables, &clauses) {
        let new = cycles(&problem.clauses, &values);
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
