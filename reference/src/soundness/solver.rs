//! Statements about the clauses of a formula, chains of differences and refutations.

use super::certificate::{Clause, Step, certificate, refuted, show_literal};
use super::{Case, Dice, definitions};

const TERMS: &str = include_str!("../../../proofs/smt_terms.lyr");
const CLAUSES: &str = include_str!("../../../proofs/smt_clauses.lyr");
const USED: &str = include_str!("../../../proofs/smt_used_clauses.lyr");
const CYCLES: &str = include_str!("../../../proofs/smt_cycles.lyr");
const REFUTATION: &str = include_str!("../../../proofs/sat_refutation.lyr");

pub const IMPORTS: &str = "let env.core.(
  bool.(bool, false, true),
  num.(nat),
  proof.(elim, refl),
  universe.(type),
)

";

/// A statement and the same with a fault, of which one is drawn.
pub fn either(kind: &'static str, d: &mut Dice, right: String, wrong: String) -> Case {
    if d.below(2) == 0 {
        Case { kind, wrong: false, base: "", source: right, twin: None }
    } else {
        Case { kind, wrong: true, base: "", source: wrong, twin: Some(right) }
    }
}

/// A function on 0, 1 and all greater numbers.
pub fn table(of: &str, at: [String; 3]) -> String {
    let [a, b, c] = at;
    format!(
        "| n -> elim (| (n : nat) -> {of}) {a} (| (n : nat) (r : {of}) -> \
         elim (| (n : nat) -> {of}) {b} (| (n : nat) (r : {of}) -> {c}) n) n"
    )
}

// Clauses

enum Formula {
    Atom(usize),
    Deny(Box<Formula>),
    /// With a value for its new variable.
    Join(bool, Box<Formula>, Box<Formula>),
}
use Formula::{Atom, Deny, Join};

impl Formula {
    fn draw(d: &mut Dice, depth: u32) -> Self {
        let sub = |d: &mut Dice| Box::new(Self::draw(d, depth - 1));
        match d.below(if depth == 0 { 1 } else { 5 }) {
            0 => Atom(d.below(3) as usize),
            1 => Deny(sub(d)),
            _ => {
                let (a, b) = (sub(d), sub(d));
                // Mostly the value that fits, as clauses hardly ever hold otherwise.
                Join(d.below(4) != 0, a, b)
            }
        }
    }

    /// Turns the drawn flags into values: whether to take the one that fits.
    fn settle(self, a: &[bool; 3]) -> Self {
        match self {
            Atom(n) => Atom(n),
            Deny(p) => Deny(Box::new(p.settle(a))),
            Join(fits, p, q) => {
                let (p, q) = (p.settle(a), q.settle(a));
                let v = (p.literal(a) && q.literal(a)) == fits;
                Join(v, Box::new(p), Box::new(q))
            }
        }
    }

    fn literal(&self, a: &[bool; 3]) -> bool {
        match self {
            Atom(n) => a[*n],
            Deny(p) => !p.literal(a),
            Join(v, _, _) => *v,
        }
    }

    fn meaning(&self, a: &[bool; 3]) -> bool {
        match self {
            Atom(n) => a[*n],
            Deny(p) => !p.meaning(a),
            Join(_, p, q) => p.meaning(a) && q.meaning(a),
        }
    }

    /// Whether the clauses hold that let the parts follow from the literal, the literal from
    /// the parts, or both.
    fn hold(&self, a: &[bool; 3], down: bool, up: bool) -> bool {
        match self {
            Atom(_) => true,
            Deny(p) => p.hold(a, up, down),
            Join(v, p, q) => {
                let both = p.literal(a) && q.literal(a);
                (!down || !v || both)
                    && (!up || *v || !both)
                    && p.hold(a, down, up)
                    && q.hold(a, down, up)
            }
        }
    }

    fn show(&self) -> String {
        match self {
            Atom(n) => format!("(atom {n})"),
            Deny(p) => format!("(deny {})", p.show()),
            Join(_, p, q) => format!("(join ({}, {}))", p.show(), q.show()),
        }
    }

    fn fresh(&self) -> String {
        match self {
            Atom(_) => "only".into(),
            Deny(p) => p.fresh(),
            Join(v, p, q) => format!("({v}, ({}, {}))", p.fresh(), q.fresh()),
        }
    }
}

pub fn clauses(d: &mut Dice) -> Case {
    let a = [(); 3].map(|()| d.below(2) == 0);
    let f = Formula::draw(d, 3).settle(&a);
    let (says, v) = match d.below(5) {
        0 => ("literal f a m".to_string(), f.literal(&a)),
        1 => ("meaning f a".to_string(), f.meaning(&a)),
        2 => ("hold f a m".to_string(), f.hold(&a, true, true)),
        _ => {
            let way = d.below(2) == 0;
            (format!("used f a {way} m"), f.hold(&a, way, !way))
        }
    };
    let head = format!(
        "{IMPORTS}{}{}{}let a : nat -> bool := {}\n\nlet f : formula := {}\n\nlet m : fresh f := {}\n\n",
        definitions(TERMS, &["one", "when_true"]),
        definitions(
            CLAUSES,
            &["formula", "inverse", "and", "or", "meaning", "fresh", "literal", "gate", "hold"]
        ),
        definitions(USED, &["half", "used"]),
        table("bool", a.map(|b| b.to_string())),
        f.show(),
        f.fresh(),
    );
    let right = format!("{head}let r : {says} = {v} := refl\n");
    let wrong = format!("{head}let r : {says} = {} := refl\n", !v);
    either("clauses", d, right, wrong)
}

// Chains

pub fn chain(d: &mut Dice) -> Case {
    let nodes: Vec<usize> = (0..2 + d.below(3)).map(|_| d.below(3) as usize).collect();
    let mut pair = |n| (d.below(n), d.below(n));
    let x = [pair(6), pair(6), pair(6)];
    let weights: Vec<(u64, u64)> = nodes[1..].iter().map(|_| pair(5)).collect();
    let last = nodes[nodes.len() - 1];
    let mut chain = format!("(stay {{a := {last}}})");
    for (i, w) in weights.iter().enumerate().rev() {
        chain = format!(
            "(step {{a := {}}} {{b := {}}} {{c := {last}}} (({}, {}), {chain}))",
            nodes[i],
            nodes[i + 1],
            w.0,
            w.1
        );
    }
    let head = format!(
        "{IMPORTS}{}{}let x : nat -> whole := {}\n\nlet p : chain {} {last} := {chain}\n\n",
        definitions(TERMS, &["one"]),
        definitions(CYCLES, &["whole", "sum", "within", "negative", "chain", "length", "kept"]),
        table("whole", x.map(|(a, b)| format!("({a}, {b})"))),
        nodes[0],
    );
    let all = weights.iter().fold((0, 0), |s, w| (s.0 + w.0, s.1 + w.1));
    match d.below(3) {
        0 => {
            let says = |a, b| format!("{head}let r : length p = ({a}, {b}) := refl\n");
            let wrong = if d.below(2) == 0 { says(all.0 + 1, all.1 + 1) } else { says(all.0, all.1 + 1) };
            either("length", d, says(all.0, all.1), wrong)
        }
        1 => {
            let says =
                |k| format!("{head}let r : negative (length p) := short {{w := length p}} {{k := {k}}} refl\n");
            if all.0 < all.1 {
                let k = all.1 - all.0 - 1;
                either("negative", d, says(k), says(k + 1))
            } else {
                Case { kind: "negative", wrong: true, base: "", source: says(0), twin: None }
            }
        }
        _ => {
            // How much room each constraint leaves. One that is broken has none.
            let room: Vec<Option<u64>> = weights
                .iter()
                .enumerate()
                .map(|(i, w)| {
                    let (a, b) = (x[nodes[i]], x[nodes[i + 1]]);
                    (a.0 + b.1 + w.0).checked_sub(b.0 + a.1 + w.1)
                })
                .collect();
            let says = |room: &[u64]| {
                let mut all = "only".to_string();
                for (i, k) in room.iter().enumerate().rev() {
                    let (a, b, w) = (nodes[i], nodes[i + 1], weights[i]);
                    all = format!(
                        "(spare {{x := x {a}}} {{y := x {b}}} {{w := ({}, {})}} {{k := {k}}} refl, {all})",
                        w.0, w.1
                    );
                }
                format!("{head}let r : kept x p := {all}\n")
            };
            let mut ks: Vec<u64> = room.iter().map(|k| k.unwrap_or(0)).collect();
            if room.contains(&None) {
                return Case { kind: "kept", wrong: true, base: "", source: says(&ks), twin: None };
            }
            let right = says(&ks);
            let i = d.below(ks.len() as u64) as usize;
            ks[i] += 1;
            either("kept", d, right, says(&ks))
        }
    }
}

// Refutations

fn satisfiable(n: usize, given: &[Clause]) -> bool {
    (0..1usize << n).any(|v| given.iter().all(|c| c.iter().any(|l| (v >> (l >> 1)) & 1 != l & 1)))
}

fn show_reasons(reasons: &[(usize, Option<usize>)]) -> String {
    reasons.iter().rev().fold(String::new(), |all, (i, left)| match left {
        Some(l) => format!("(next (({i}, {}), {all}))", show_literal(*l)),
        None => format!("(conflict {i})"),
    })
}

/// The statement that the steps show that the clauses cannot hold, or that they do not.
fn stated(given: &[Clause], steps: &[Step], says: bool) -> String {
    let body = REFUTATION.split_once("// A variable. Its").expect("the first type").1;
    let given = given.iter().rev().fold("none".to_string(), |all, c| format!("(also ({}, {all}))", show_clause(c)));
    let steps = steps.iter().rev().fold("done".to_string(), |all, (c, h)| {
        let h = show_reasons(h);
        format!("(step (({}, {h}), {all}))", show_clause(c))
    });
    format!(
        "{IMPORTS}{}{}// A variable. Its{body}\nlet given : clauses := {given}\n\nlet why : steps := {steps}\n\n\
         let r : refuted given why = {says} := refl\n",
        definitions(TERMS, &["when_true"]),
        definitions(CLAUSES, &["inverse", "and", "or"]),
    )
}

fn spoil(d: &mut Dice, n: usize, given: &mut Vec<Clause>, steps: &mut Vec<Step>) {
    let i = d.below(steps.len() as u64) as usize;
    let (clause, reasons) = &mut steps[i];
    let mut pick = |n: usize| d.below(n.max(1) as u64) as usize;
    match pick(7) {
        // The last one is the conflict and has to stay the last one.
        0 if reasons.len() > 1 => {
            reasons.remove(pick(reasons.len() - 1));
        }
        1 => {
            let at = pick(reasons.len());
            reasons[at].0 = pick(given.len() + 2);
        }
        6 if reasons.len() > 1 => {
            let at = pick(reasons.len() - 1);
            reasons[at].1 = Some(pick(n * 2));
        }
        2 if !clause.is_empty() => {
            clause.remove(pick(clause.len()));
        }
        3 if !clause.is_empty() => {
            let at = pick(clause.len());
            clause[at] = pick(n * 2);
        }
        4 => {
            given.remove(pick(given.len()));
        }
        _ => {
            steps.remove(i);
        }
    }
}

pub fn refutation(d: &mut Dice, solver: &str) -> Option<Case> {
    let n = 2 + d.below(3) as usize;
    let mut given: Vec<Clause> = vec![];
    while satisfiable(n, &given) {
        if given.len() == 24 {
            return None;
        }
        let mut c: Clause = vec![];
        for _ in 0..1 + d.below(3) {
            let l = d.below(n as u64 * 2) as usize;
            if !c.contains(&l) && !c.contains(&(l ^ 1)) {
                c.push(l);
            }
        }
        given.push(c);
    }
    let mut steps = certificate(solver, n, &given);
    assert!(refuted(&given, &steps), "a certificate that shows nothing: {given:?} {steps:?}");
    let kind = if d.below(2) == 0 {
        "refutation"
    } else {
        spoil(d, n, &mut given, &mut steps);
        "spoilt"
    };
    let says = refuted(&given, &steps);
    // The law in proofs says that this cannot be.
    assert!(!says || !satisfiable(n, &given), "steps that show too much: {given:?} {steps:?}");
    Some(either(kind, d, stated(&given, &steps, says), stated(&given, &steps, !says)))
}

fn show_clause(c: &[usize]) -> String {
    c.iter().rev().fold("empty".into(), |all, l| format!("(with_ ({}, {all}))", show_literal(*l)))
}
