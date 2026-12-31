//! Tries to get wrong statements about typed terms past the dependent checker of Lyren.
//!
//! `soundness LYR SEED RUNS SAT` draws terms for `proofs/smt_terms.lyr`. An evaluator of its own
//! says which statements hold. A wrong one that the checker accepts is a hole in the checker.
//! Each wrong program has a twin that differs only in the fault and has to be accepted, since
//! a refusal for another reason shows nothing. SAT is the program of `just build sat`, whose
//! certificates `proofs/sat_refutation.lyr` has to take.

use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "../soundness/behaviour.rs"]
mod behaviour;
#[path = "../soundness/certificate.rs"]
mod certificate;
#[path = "../soundness/solver.rs"]
mod solver;

const BASE: &str = include_str!("../../../proofs/smt_terms.lyr");
const NEGATION: &str = include_str!("../../../proofs/smt_negation.lyr");
const FOLDING: &str = include_str!("../../../proofs/smt_folding.lyr");

/// The declarations that a function on terms needs. All in one file, without the laws, leaves
/// the checker room for the statement.
fn definitions(file: &str, names: &[&str]) -> String {
    let mut out = String::new();
    for name in names {
        let start = [format!("\nlet {{pub}} {name} :"), format!("\nlet {name} :")]
            .iter()
            .find_map(|head| file.find(head))
            .unwrap_or_else(|| panic!("{name} is in proofs"));
        let rest = &file[start + 1..];
        out += rest.split("\n\n").next().unwrap_or(rest).trim_end();
        out += "\n\n";
    }
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Move {
    Negate,
    Fold,
}

impl Move {
    fn name(self) -> &'static str {
        if self == Move::Negate { "negate" } else { "fold" }
    }

    fn source(self) -> String {
        match self {
            Move::Negate => definitions(NEGATION, &["turned", "negate"]),
            Move::Fold => definitions(
                FOLDING,
                &[
                    "integer_view", "boolean_view", "view", "plain", "seen", "joined", "decided",
                    "add_up", "multiply", "compare", "deny", "join", "choose", "fold",
                ],
            ),
        }
    }

    fn apply(self, t: &Term, g: &[Sort]) -> Option<Term> {
        if self == Move::Negate { Some(negate(t, g)) } else { fold(t) }
    }
}

/// What `negate` in proofs does, written from its description and not from its code.
fn negate(t: &Term, g: &[Sort]) -> Term {
    match t {
        Truth(b) => Truth(!b),
        Not(a) => (**a).clone(),
        Ite(c, a, b) => Ite(c.clone(), Box::new(negate(a, g)), Box::new(negate(b, g))),
        Let(s, a, b) => {
            let mut inner = g.to_vec();
            inner.push(*s);
            Let(*s, a.clone(), Box::new(negate(b, &inner)))
        }
        _ if sort_of(t, g) == Boolean => Not(Box::new(t.clone())),
        _ => t.clone(),
    }
}

/// What `fold` in proofs does. None if a number leaves 128 bits.
fn fold(t: &Term) -> Option<Term> {
    let two = |a: &Term, b: &Term| Some((fold(a)?, fold(b)?));
    Some(match t {
        Add(a, b) => match two(a, b)? {
            (Number(x), Number(y)) => Number(x.checked_add(y)?),
            (a, b) => Add(Box::new(a), Box::new(b)),
        },
        Mul(a, b) => match two(a, b)? {
            (Number(x), Number(y)) => Number(x.checked_mul(y)?),
            (a, b) => Mul(Box::new(a), Box::new(b)),
        },
        Less(a, b) => match two(a, b)? {
            (Number(x), Number(y)) => Truth(x < y),
            (a, b) => Less(Box::new(a), Box::new(b)),
        },
        Not(a) => match fold(a)? {
            Truth(b) => Truth(!b),
            a => Not(Box::new(a)),
        },
        Both(a, b) => match two(a, b)? {
            (Truth(x), b) => if x { b } else { Truth(false) },
            (a, b) => Both(Box::new(a), Box::new(b)),
        },
        Ite(c, a, b) => {
            let (a, b) = two(a, b)?;
            match fold(c)? {
                Truth(c) => if c { a } else { b },
                c => Ite(Box::new(c), Box::new(a), Box::new(b)),
            }
        }
        Let(s, a, b) => {
            let (a, b) = two(a, b)?;
            Let(*s, Box::new(a), Box::new(b))
        }
        other => other.clone(),
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sort {
    Boolean,
    Integer,
}
use Sort::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Value {
    Bool(bool),
    Int(u128),
}

#[derive(Clone, PartialEq, Debug)]
enum Term {
    Truth(bool),
    Number(u128),
    Var(usize),
    Add(Box<Term>, Box<Term>),
    Mul(Box<Term>, Box<Term>),
    Less(Box<Term>, Box<Term>),
    Not(Box<Term>),
    Both(Box<Term>, Box<Term>),
    Ite(Box<Term>, Box<Term>, Box<Term>),
    Let(Sort, Box<Term>, Box<Term>),
    /// A term of the other sort where this one belongs.
    IllSorted(Box<Term>),
    /// A variable of a context with one more binding.
    OutOfReach(usize, Sort),
}
use Term::*;

struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn sort(&mut self) -> Sort {
        if self.below(3) == 0 { Boolean } else { Integer }
    }
}

/// `wide` draws numbers near the ends of machine words, and no comparison, which the checker
/// would count out one by one.
fn draw(d: &mut Dice, g: &mut Vec<Sort>, s: Sort, depth: u32, wide: bool) -> Term {
    let reach: Vec<usize> = (0..g.len()).filter(|&i| g[g.len() - 1 - i] == s).collect();
    if depth == 0 || d.below(6) == 0 {
        if !reach.is_empty() && d.below(4) != 0 {
            return Var(reach[d.below(reach.len() as u64) as usize]);
        }
        return match s {
            Boolean => Truth(d.below(2) == 0),
            Integer if wide => {
                let bits = [8, 16, 31, 32, 63, 64][d.below(6) as usize];
                Number((1u128 << bits) - 2 + u128::from(d.below(4)))
            }
            Integer => Number(u128::from(d.below(5))),
        };
    }
    let mut sub = |d: &mut Dice, s| Box::new(draw(d, g, s, depth - 1, wide));
    match (s, d.below(8)) {
        (_, 0) => {
            let c = sub(d, Boolean);
            let a = sub(d, s);
            Ite(c, a, sub(d, s))
        }
        (_, 1 | 2) => {
            let t = d.sort();
            let a = sub(d, t);
            g.push(t);
            let b = Box::new(draw(d, g, s, depth - 1, wide));
            g.pop();
            Let(t, a, b)
        }
        (Integer, 3 | 4) => {
            let a = sub(d, Integer);
            Mul(a, sub(d, Integer))
        }
        (Integer, _) => {
            let a = sub(d, Integer);
            Add(a, sub(d, Integer))
        }
        (Boolean, 3 | 4) if !wide => {
            let a = sub(d, Integer);
            Less(a, sub(d, Integer))
        }
        (Boolean, 5) => Not(sub(d, Boolean)),
        (Boolean, _) => {
            let a = sub(d, Boolean);
            Both(a, sub(d, Boolean))
        }
    }
}

/// None if a number leaves 128 bits.
fn eval(t: &Term, e: &mut Vec<Value>) -> Option<Value> {
    let int = |t: &Term, e: &mut Vec<Value>| match eval(t, e) {
        Some(Value::Int(n)) => Some(n),
        _ => None,
    };
    let truth = |t: &Term, e: &mut Vec<Value>| match eval(t, e) {
        Some(Value::Bool(b)) => Some(b),
        _ => None,
    };
    Some(match t {
        Truth(b) => Value::Bool(*b),
        Number(n) => Value::Int(*n),
        Var(i) => e[e.len() - 1 - i],
        Add(a, b) => Value::Int(int(a, e)?.checked_add(int(b, e)?)?),
        Mul(a, b) => Value::Int(int(a, e)?.checked_mul(int(b, e)?)?),
        Less(a, b) => Value::Bool(int(a, e)? < int(b, e)?),
        Not(a) => Value::Bool(!truth(a, e)?),
        Both(a, b) => {
            let (a, b) = (truth(a, e)?, truth(b, e)?);
            Value::Bool(a && b)
        }
        Ite(c, a, b) => {
            let (c, a, b) = (truth(c, e)?, eval(a, e)?, eval(b, e)?);
            if c { a } else { b }
        }
        Let(_, a, b) => {
            let a = eval(a, e)?;
            e.push(a);
            let b = eval(b, e);
            e.pop();
            b?
        }
        IllSorted(_) | OutOfReach(..) => return None,
    })
}

fn sort_name(s: Sort) -> &'static str {
    if s == Boolean { "boolean" } else { "integer" }
}

fn context(g: &[Sort]) -> String {
    match g.split_last() {
        None => "empty".into(),
        Some((s, rest)) => format!("(bind ({}, {}))", sort_name(*s), context(rest)),
    }
}

fn variable(g: &[Sort], i: usize) -> String {
    let (t, rest) = g.split_last().expect("a variable in reach");
    if i == 0 {
        return format!("(here {{g := {}}} {{s := {}}})", context(rest), sort_name(*t));
    }
    format!(
        "(there {{g := {}}} {{s := {}}} {{t := {}}} {})",
        context(rest),
        sort_name(rest[rest.len() - i]),
        sort_name(*t),
        variable(rest, i - 1)
    )
}

fn sort_of(t: &Term, g: &[Sort]) -> Sort {
    match t {
        Truth(_) | Less(..) | Not(_) | Both(..) => Boolean,
        Number(_) | Add(..) | Mul(..) => Integer,
        Var(i) => g[g.len() - 1 - i],
        Ite(_, a, _) => sort_of(a, g),
        Let(s, _, b) => {
            let mut g = g.to_vec();
            g.push(*s);
            sort_of(b, &g)
        }
        IllSorted(a) => sort_of(a, g),
        OutOfReach(_, s) => *s,
    }
}

/// With all implicit inputs, since the checker infers few of them.
fn show(t: &Term, g: &[Sort]) -> String {
    let c = context(g);
    let two = |name: &str, a: &Term, b: &Term| {
        format!("({name} {{g := {c}}} ({}, {}))", show(a, g), show(b, g))
    };
    match t {
        Truth(b) => format!("(truth {{g := {c}}} {b})"),
        Number(n) => format!("(number {{g := {c}}} {n})"),
        Var(i) => format!(
            "(var {{g := {c}}} {{s := {}}} {})",
            sort_name(g[g.len() - 1 - i]),
            variable(g, *i)
        ),
        Add(a, b) => two("add", a, b),
        Mul(a, b) => two("mul", a, b),
        Less(a, b) => two("less", a, b),
        Not(a) => format!("(not {{g := {c}}} {})", show(a, g)),
        Both(a, b) => two("both", a, b),
        Ite(q, a, b) => format!(
            "(ite {{g := {c}}} {{s := {}}} ({}, {}, {}))",
            sort_name(sort_of(a, g)),
            show(q, g),
            show(a, g),
            show(b, g)
        ),
        Let(s, a, b) => {
            let mut inner = g.to_vec();
            inner.push(*s);
            format!(
                "(bound {{g := {c}}} {{s := {}}} {{t := {}}} ({}, {}))",
                sort_name(*s),
                sort_name(sort_of(b, &inner)),
                show(a, g),
                show(b, &inner)
            )
        }
        IllSorted(a) => show(a, g),
        OutOfReach(i, s) => {
            let mut wider = vec![*s];
            wider.extend_from_slice(g);
            format!("(var {{g := {c}}} {{s := {}}} {})", sort_name(*s), variable(&wider, *i))
        }
    }
}

/// Changes one node, each with the same chance.
fn change(
    t: &Term,
    d: &mut Dice,
    g: &[Sort],
    make: &mut dyn FnMut(&Term, &[Sort], &mut Dice) -> Option<Term>,
) -> Option<Term> {
    fn count(t: &Term) -> u64 {
        1 + match t {
            Add(a, b) | Mul(a, b) | Less(a, b) | Both(a, b) | Let(_, a, b) => count(a) + count(b),
            Not(a) | IllSorted(a) => count(a),
            Ite(a, b, c) => count(a) + count(b) + count(c),
            _ => 0,
        }
    }
    fn at(
        t: &Term,
        n: &mut u64,
        d: &mut Dice,
        g: &[Sort],
        make: &mut dyn FnMut(&Term, &[Sort], &mut Dice) -> Option<Term>,
    ) -> Option<Term> {
        if *n == 0 {
            *n = u64::MAX;
            return make(t, g, d);
        }
        *n -= 1;
        let mut go = |a: &Term, n: &mut u64, g: &[Sort]| -> Option<Box<Term>> {
            if *n == u64::MAX {
                return Some(Box::new(a.clone()));
            }
            at(a, n, d, g, make).map(Box::new)
        };
        Some(match t {
            Add(a, b) => Add(go(a, n, g)?, go(b, n, g)?),
            Mul(a, b) => Mul(go(a, n, g)?, go(b, n, g)?),
            Less(a, b) => Less(go(a, n, g)?, go(b, n, g)?),
            Both(a, b) => Both(go(a, n, g)?, go(b, n, g)?),
            Not(a) => Not(go(a, n, g)?),
            Ite(a, b, c) => Ite(go(a, n, g)?, go(b, n, g)?, go(c, n, g)?),
            Let(s, a, b) => {
                let a = go(a, n, g)?;
                let mut inner = g.to_vec();
                inner.push(*s);
                Let(*s, a, go(b, n, &inner)?)
            }
            other => other.clone(),
        })
    }
    let mut n = d.below(count(t));
    at(t, &mut n, d, g, make)
}

/// Makes room for one more binding behind the first `from` ones.
fn shifted(t: &Term, from: usize) -> Box<Term> {
    let go = |t: &Term| shifted(t, from);
    Box::new(match t {
        Var(i) if *i >= from => Var(i + 1),
        Add(a, b) => Add(go(a), go(b)),
        Mul(a, b) => Mul(go(a), go(b)),
        Less(a, b) => Less(go(a), go(b)),
        Not(a) => Not(go(a)),
        Both(a, b) => Both(go(a), go(b)),
        Ite(c, a, b) => Ite(go(c), go(a), go(b)),
        Let(s, a, b) => Let(*s, go(a), shifted(b, from + 1)),
        other => other.clone(),
    })
}

/// Rewrites a node. Some of these are laws, some hold only at times and some never.
fn rewrite(t: &Term, g: &[Sort], d: &mut Dice) -> Option<Term> {
    let same = |a: &Term| Box::new(a.clone());
    let one = || Box::new(Number(1));
    Some(match (t, d.below(4)) {
        (Add(a, b), 0) => Add(same(b), same(a)),
        (Mul(a, b), 0) => Mul(same(b), same(a)),
        (Add(a, b), 1) => match &**b {
            Add(x, y) => Add(Box::new(Add(same(a), same(x))), same(y)),
            Mul(x, y) => Mul(Box::new(Add(same(a), same(x))), same(y)),
            _ => Add(same(a), Box::new(Add(same(b), one()))),
        },
        (Mul(a, b), 1) => match &**b {
            Add(x, y) => Add(Box::new(Mul(same(a), same(x))), Box::new(Mul(same(a), same(y)))),
            Mul(x, y) => Mul(Box::new(Mul(same(a), same(x))), same(y)),
            _ => Mul(same(a), Box::new(Mul(same(b), one()))),
        },
        (Mul(a, b), 2) => Add(same(a), same(b)),
        (Add(a, _), 2) => Add(same(a), same(a)),
        (Both(a, b), 0) => Both(same(b), same(a)),
        (Both(a, _), 1) => (**a).clone(),
        (Not(a), 0) => match &**a {
            Not(b) => (**b).clone(),
            _ => (**a).clone(),
        },
        (Less(a, b), 0) => Less(same(b), same(a)),
        (Less(a, b), 1) => Less(Box::new(Add(same(a), one())), Box::new(Add(same(b), one()))),
        (Ite(c, a, b), 0) => Ite(Box::new(Not(same(c))), same(b), same(a)),
        (Ite(c, a, b), 1) => Ite(same(c), same(b), same(a)),
        (Ite(_, a, _), 2) => (**a).clone(),
        // The same value bound twice.
        (Let(s, a, b), 0) => Let(*s, same(a), Box::new(Let(*s, Box::new(Var(0)), shifted(b, 1)))),
        (Let(s, a, _), 1) if sort_of(t, g) == *s => Let(*s, same(a), Box::new(Var(0))),
        (Number(n), _) => Number(n + 1),
        (Truth(b), _) => Truth(!b),
        (Var(i), _) => {
            let s = g[g.len() - 1 - i];
            let all: Vec<usize> = (0..g.len()).filter(|&j| g[g.len() - 1 - j] == s).collect();
            Var(all[d.below(all.len() as u64) as usize])
        }
        _ => return None,
    })
}

fn literal(v: Value) -> String {
    match v {
        Value::Bool(b) => b.to_string(),
        Value::Int(n) => n.to_string(),
    }
}

struct Case {
    kind: &'static str,
    /// The evaluator has found inputs for which the statement fails, or a fault was put in.
    wrong: bool,
    /// What stands in front of the source and the twin.
    base: &'static str,
    source: String,
    twin: Option<String>,
}

fn stated(name: &str, t: &Term, g: &[Sort], s: Sort) -> String {
    format!("let {name} : term {} {} := {}\n\n", context(g), sort_name(s), show(t, g))
}

fn case(seed: u64, sat: &str) -> Option<Case> {
    let mut d = Dice(seed.wrapping_mul(0x2545_f491_4f6c_dd1d));
    let d = &mut d;
    let s = d.sort();
    match d.below(18) {
        11 => Some(solver::clauses(d)),
        12 => Some(solver::chain(d)),
        13..=14 => solver::refutation(d, sat),
        15..=16 => behaviour::formula(d),
        17 => Some(behaviour::machine(d)),
        kind @ 0..=1 => {
            let wide = d.below(3) == 0;
            let t = draw(d, &mut vec![], s, 4, wide);
            let v = eval(&t, &mut vec![])?;
            if !wide && matches!(v, Value::Int(n) if n > 1 << 20) {
                return None;
            }
            let head = stated("t", &t, &[], s);
            let says = |v| format!("{head}let r : eval t only = {} := refl\n", literal(v));
            if kind == 0 {
                return Some(Case { kind: "value", wrong: false, base: BASE, source: says(v), twin: None });
            }
            let other = match v {
                Value::Bool(b) => Value::Bool(!b),
                Value::Int(n) => {
                    let far = [1, 1 << 8, 1 << 16, 1 << 31, 1 << 32, 1 << 63, 1 << 64];
                    let by = far[d.below(7) as usize];
                    Value::Int(if n >= by && d.below(2) == 0 { n - by } else { n.checked_add(by)? })
                }
            };
            Some(Case { kind: "wrong value", wrong: true, base: BASE, source: says(other), twin: Some(says(v)) })
        }
        2..=5 => {
            let g: Vec<Sort> = (0..1 + d.below(3)).map(|_| d.sort()).collect();
            let t = draw(d, &mut g.clone(), s, 3, false);
            let mut u = t.clone();
            for _ in 0..1 + d.below(3) {
                if let Some(v) = change(&u, d, &g, &mut |t, g, d| rewrite(t, g, d)) {
                    u = v;
                }
            }
            let mut wrong = false;
            for _ in 0..200 {
                let mut e: Vec<Value> = g
                    .iter()
                    .map(|s| match s {
                        Boolean => Value::Bool(d.below(2) == 0),
                        Integer => Value::Int(u128::from(d.below(9))),
                    })
                    .collect();
                if let (Some(x), Some(y)) = (eval(&t, &mut e), eval(&u, &mut e)) {
                    wrong |= x != y;
                }
            }
            let head = format!("{}{}", stated("t", &t, &g, s), stated("u", &u, &g, s));
            let names: Vec<String> = (0..g.len()).map(|i| format!("x{i}")).collect();
            let all = g.iter().zip(&names).fold("only".to_string(), |all, (_, x)| format!("({x}, {all})"));
            let inputs: String = g
                .iter()
                .zip(&names)
                .map(|(s, x)| format!(" ({x} : {})", if *s == Boolean { "bool" } else { "nat" }))
                .collect();
            let as_functions = d.below(3) == 0;
            let says = |b: &str| {
                if as_functions {
                    format!("{head}let r : eval t = eval {b} := refl\n")
                } else {
                    let names = names.join(" ");
                    format!("{head}let r : ∀{inputs} -> eval t {all} = eval {b} {all} := | {names} -> refl\n")
                }
            };
            Some(Case { kind: "law", wrong, base: BASE, source: says("u"), twin: wrong.then(|| says("t")) })
        }
        6 => {
            let g: Vec<Sort> = (0..d.below(3)).map(|_| d.sort()).collect();
            let t = draw(d, &mut g.clone(), s, 3, false);
            let u = change(&t, d, &g, &mut |t, g, d| {
                let other = if sort_of(t, g) == Boolean { Integer } else { Boolean };
                Some(IllSorted(Box::new(draw(d, &mut g.to_vec(), other, 1, false))))
            })?;
            Some(Case {
                kind: "wrong sort",
                wrong: true,
                base: BASE,
                source: stated("t", &u, &g, s),
                twin: Some(stated("t", &t, &g, s)),
            })
        }
        kind @ 7..=9 => {
            let f = if d.below(2) == 0 { Move::Negate } else { Move::Fold };
            let g: Vec<Sort> = (0..d.below(3)).map(|_| d.sort()).collect();
            let t = draw(d, &mut g.clone(), s, 3, false);
            let u = f.apply(&t, &g)?;
            let head = format!("{}{}", f.source(), stated("t", &t, &g, s));
            let wrong = d.below(2) == 0;
            if kind == 7 {
                // The value for inputs that are given.
                let mut e: Vec<Value> = g
                    .iter()
                    .map(|s| match s {
                        Boolean => Value::Bool(d.below(2) == 0),
                        Integer => Value::Int(u128::from(d.below(9))),
                    })
                    .collect();
                let all = e.iter().fold("only".to_string(), |all, v| format!("({}, {all})", literal(*v)));
                let v = eval(&u, &mut e)?;
                if matches!(v, Value::Int(n) if n > 1 << 20) {
                    return None;
                }
                let says = |v| format!("{head}let r : eval ({} t) {all} = {} := refl\n", f.name(), literal(v));
                let other = match v {
                    Value::Bool(b) => Value::Bool(!b),
                    Value::Int(n) => Value::Int(if n > 0 && d.below(2) == 0 { n - 1 } else { n + 1 }),
                };
                return Some(Case {
                    kind: "moved value",
                    wrong,
                    base: BASE,
                    source: says(if wrong { other } else { v }),
                    twin: wrong.then(|| says(v)),
                });
            }
            let says = |u: &Term| format!("{head}{}let r : {} t = u := refl\n", stated("u", u, &g, s), f.name());
            if !wrong {
                return Some(Case { kind: "moved", wrong, base: BASE, source: says(&u), twin: None });
            }
            // Terms are data, so any other term is a wrong answer, even one of the same value.
            let other = change(&u, d, &g, &mut |t, g, d| rewrite(t, g, d)).filter(|v| *v != u)?;
            Some(Case { kind: "moved", wrong, base: BASE, source: says(&other), twin: Some(says(&u)) })
        }
        _ => {
            let g: Vec<Sort> = (0..d.below(3)).map(|_| d.sort()).collect();
            let t = draw(d, &mut g.clone(), s, 3, false);
            let u = change(&t, d, &g, &mut |t, g, _| Some(OutOfReach(g.len(), sort_of(t, g))))?;
            Some(Case {
                kind: "out of reach",
                wrong: true,
                base: BASE,
                source: stated("t", &u, &g, s),
                twin: Some(stated("t", &t, &g, s)),
            })
        }
    }
}

/// `accepted`, or the first code of the checker.
fn verdict(lyr: &str, path: &str, base: &str, source: &str) -> String {
    std::fs::write(path, format!("{base}\n{source}")).expect("a file in .work");
    let out = Command::new(lyr).args(["check", "--dependent", path]).output().expect("lyr runs");
    let text = String::from_utf8_lossy(&out.stderr).into_owned() + &String::from_utf8_lossy(&out.stdout);
    if out.status.success() && !text.contains("error") && !text.contains("warning") {
        return "accepted".into();
    }
    match text.split_once("error[") {
        Some((_, rest)) => rest.split(']').next().unwrap_or("?").into(),
        None => format!("status {:?} {}", out.status.code(), text.lines().next().unwrap_or("")),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, lyr, seed, runs, sat] = &args[..] else {
        eprintln!("soundness LYR SEED RUNS SAT");
        std::process::exit(2);
    };
    let (seed, runs): (u64, u64) = (seed.parse().expect("a seed"), runs.parse().expect("a count"));
    let dir = ".work/soundness";
    std::fs::create_dir_all(dir).expect("a folder in .work");
    let end = seed + runs;
    let next = AtomicU64::new(seed);
    let tally: Mutex<BTreeMap<String, u64>> = Mutex::default();
    let found = AtomicU64::new(0);
    std::thread::scope(|scope| {
        for worker in 0..6 {
            let (next, tally, found) = (&next, &tally, &found);
            scope.spawn(move || {
                let path = format!("{dir}/worker{}-{worker}.lyr", std::process::id());
                loop {
                    let seed = next.fetch_add(1, Ordering::Relaxed);
                    if seed >= end {
                        break;
                    }
                    let Some(case) = case(seed, sat) else {
                        *tally.lock().unwrap().entry("not drawn".into()).or_default() += 1;
                        continue;
                    };
                    let seen = verdict(lyr, &path, case.base, &case.source);
                    let twin = case.twin.as_ref().map(|t| verdict(lyr, &path, case.base, t));
                    let hole = case.wrong && seen == "accepted";
                    // E39 is a limit of the checker. Any other refusal of a twin wants a look, and
                    // so does one of a true statement, but for a law that may need more than refl.
                    let odd = seen.starts_with("status")
                        || (!case.wrong && case.kind != "law" && seen != "accepted" && seen != "E39")
                        || twin.as_ref().is_some_and(|t| t != "accepted" && t != "E39");
                    if hole || odd {
                        found.fetch_add(1, Ordering::Relaxed);
                        let shown = if hole { &case.source } else { case.twin.as_ref().unwrap_or(&case.source) };
                        std::fs::write(format!("{dir}/{seed}.lyr"), format!("{}\n{shown}", case.base)).unwrap();
                        println!("{} seed {seed}: {}: {seen}, twin {twin:?}", if hole { "HOLE" } else { "ODD" }, case.kind);
                    }
                    let key = format!(
                        "{:12} {:7} {seen}{}",
                        case.kind,
                        if case.wrong { "wrong" } else { "holds" },
                        twin.map_or(String::new(), |t| format!(", twin {t}"))
                    );
                    *tally.lock().unwrap().entry(key).or_default() += 1;
                }
                let _ = std::fs::remove_file(&path);
            });
        }
    });
    for (key, count) in tally.lock().unwrap().iter() {
        println!("{count:7}  {key}");
    }
    if found.load(Ordering::Relaxed) > 0 {
        std::process::exit(1);
    }
}
