//! That the clauses and the cycles hold whenever the formula does.

use std::collections::{BTreeMap, BTreeSet};

use super::certificate::{Clause, show_name};
use super::clauses::{Clauses, Core, Why};
use super::cycles::Cycle;
use super::formula::{Limit, Source, beyond};
use super::proof::{Declarations, clause_of, name, node};
use super::{Problem, clauses};

fn show_limit((a, b, (p, q)): Limit) -> String {
    format!("(({a}, {b}), ({p}, {q}))")
}

fn show(s: &Source) -> String {
    let two = |name: &str, k: &[Source; 2]| format!("({name} ({}, {}))", show(&k[0]), show(&k[1]));
    match s {
        Source::Yes => "yes".into(),
        Source::No => "no".into(),
        Source::Truth(n) => format!("(truth {n})"),
        Source::AtMost(l) => format!("(at_most {})", show_limit(*l)),
        Source::Not(a) => format!("(not {})", show(a)),
        Source::Also(k) => two("also", k),
        Source::Either(k) => two("either", k),
        Source::Implies(k) => two("implies", k),
        Source::Unlike(k) => two("unlike", k),
        Source::Alike(k) => two("alike", k),
        Source::Choose(k) => format!("(choose ({}, ({}, {})))", show(&k[0]), show(&k[1]), show(&k[2])),
    }
}

/// The parts of the core that are of use, and names for what is known of them.
struct Parts<'a> {
    said: &'a mut Declarations,
    of: &'a Clauses,
    whole: usize,
    cores: BTreeSet<usize>,
    done: BTreeSet<String>,
}

pub fn statement(said: &mut Declarations, problem: &Problem, given: &[Clause], kept: &[usize], used: &[&Cycle]) {
    let mut parts =
        Parts { said, of: &problem.clauses, whole: problem.rows[0], cores: BTreeSet::new(), done: BTreeSet::new() };
    for (i, (source, core)) in problem.asserted.iter().enumerate() {
        parts.core(*core);
        parts.said.define(format!("formula{i}"), "source", show(source));
        parts.said.add(format!("copy_{i}"), format!("copies formula{i} m{core}"), format!("copy formula{i}"));
    }
    let last = problem.rows.len() - 1;
    for (i, row) in problem.rows.iter().enumerate().rev() {
        parts.core(*row);
        let (value, copy) = if i == last {
            (format!("formula{i}"), format!("copy_{i}"))
        } else {
            (format!("also (formula{i}, asserted{})", i + 1), format!("both_copy copy_{i} copy{}", i + 1))
        };
        parts.said.define(format!("asserted{i}"), "source", value);
        parts.said.add(format!("copy{i}"), format!("copies asserted{i} m{row}"), copy);
    }
    let variables: BTreeSet<usize> = given.iter().flatten().map(|l| l >> 1).collect();
    for v in &variables {
        parts.core(problem.clauses.variables[*v]);
    }
    table(&mut parts, &variables);
    for v in &variables {
        let (core, n) = (problem.clauses.variables[*v], show_name(*v));
        let (yes, no) = (name(v * 2), name(v * 2 + 1));
        parts.said.add(format!("s{yes}"), format!("stands table0 {yes} m{core}"), format!("stands_true table0 {n}"));
        parts.said.add(
            format!("s{no}"),
            format!("stands table0 {no} (deny m{core})"),
            format!("stands_false {n} s{yes}"),
        );
    }
    for (k, i) in kept.iter().enumerate() {
        let value = parts.reason(&given[k], problem.clauses.why[*i]);
        let g = node(k, k + 1);
        let weight = 1 + given[k].len() / 2;
        parts.said.weigh(format!("h{g}"), format!("held m{} table0 {g}", problem.rows[0]), value, weight);
    }
    if !used.is_empty() {
        cycles(parts.said, &problem.clauses, problem.rows[0], used, kept.len());
    }
    hold(said, problem.rows[0], 0, given.len());
}

/// What each variable stands for, as a tree over the digits of the names.
fn table(parts: &mut Parts, variables: &BTreeSet<usize>) {
    // The place 0 has the root, and each place the next digit as its lowest one.
    fn part(parts: &mut Parts, cores: &BTreeMap<usize, usize>, step: usize, at: usize, next: &mut usize) -> String {
        if !cores.keys().any(|n| *n % step == at % step && *n >= at) {
            return "blank".into();
        }
        let here = *next;
        *next += 1;
        let value = cores.get(&at).map_or("sure".into(), |c| format!("m{c}"));
        let (even, odd) =
            (part(parts, cores, step * 2, at + step, next), part(parts, cores, step * 2, at + step * 2, next));
        parts.said.define(format!("table{here}"), "table", format!("node ({value}, ({even}, {odd}))"));
        format!("table{here}")
    }
    let cores = variables.iter().map(|v| (v + 1, parts.of.variables[*v])).collect();
    part(parts, &cores, 1, 1, &mut 0);
}

impl Parts<'_> {
    /// Gives a core its name, after those of its parts.
    fn core(&mut self, core: usize) {
        if !self.cores.insert(core) {
            return;
        }
        let value = match self.of.cores[core] {
            Core::Sure => "sure".into(),
            Core::Fact(n) => format!("fact {n}"),
            Core::Apart(l) => format!("apart {}", show_limit(l)),
            Core::Deny(a) => {
                self.core(a);
                format!("deny m{a}")
            }
            Core::Join(a, b) => {
                self.core(a);
                self.core(b);
                format!("join (m{a}, m{b})")
            }
        };
        self.said.define(format!("m{core}"), "formula", value);
    }

    /// Why a clause holds whenever the whole formula does.
    fn reason(&mut self, clause: &Clause, why: Why) -> String {
        let whole = self.whole;
        match why {
            Why::Sure => format!("sure_held m{whole} {} s{}", name(clause[0]), name(clause[0])),
            Why::Up(join) => {
                let back = self.back(join, &clause[1..]);
                format!("gate_up m{whole} {} s{} {back}", name(clause[0]), name(clause[0]))
            }
            Why::Down(join, kid) => {
                let l = name(clause[0] ^ 1);
                let part = self.kid(join, kid);
                let k = name(clause[1]);
                format!("gate_down m{whole} {l} {k} s{l} {part} s{k}")
            }
            Why::One(place) => {
                let part = self.part(place);
                format!("root_one {} {part} s{}", name(clause[0]), name(clause[0]))
            }
            Why::Any(place) => {
                let part = self.part(place);
                let Core::Deny(join) = self.of.cores[self.of.parts[place].1] else { unreachable!("it denies a join") };
                let back = self.back(join, clause);
                format!("root_any {part} {back}")
            }
        }
    }

    /// That a join holds or one of its parts does not, with literals for the latter.
    fn back(&mut self, join: usize, rest: &[usize]) -> String {
        const ROW: usize = 8;
        let row = self.of.row(join);
        let here = |i: usize| format!("b{join}_{i}");
        if self.done.insert(here(0)) {
            for from in (0..rest.len()).step_by(ROW).rev() {
                let to = (from + ROW).min(rest.len());
                let start = if to == rest.len() { String::new() } else { here(to) };
                let value = rest[from..to].iter().rev().fold(start, |all, l| {
                    let l = name(l ^ 1);
                    if all.is_empty() { format!("last_back {l} s{l}") } else { format!("next_back {l} s{l} ({all})") }
                });
                let says = format!("backs table0 m{} {}", row[from], clause_of(&rest[from..]));
                self.said.weigh(here(from), says, value, 1 + (to - from));
            }
        }
        here(0)
    }

    /// That a part of a join follows from it.
    fn kid(&mut self, join: usize, kid: usize) -> String {
        let row = self.of.row(join);
        let here = |i: usize| format!("j{join}_{i}");
        for i in 0..=kid {
            if self.done.insert(here(i)) {
                let value = match i.checked_sub(1) {
                    None => format!("whole_part m{join}"),
                    Some(before) => {
                        let Core::Join(a, b) = self.of.cores[row[before]] else { unreachable!("a row has joins") };
                        format!("second_part m{a} m{b} {}", here(before))
                    }
                };
                self.said.add(here(i), format!("part m{join} m{}", row[i]), value);
            }
        }
        match self.of.cores[row[kid]] {
            Core::Join(a, b) => format!("(first_part m{a} m{b} {})", here(kid)),
            _ => here(kid),
        }
    }

    /// That a part of the whole formula follows from it.
    fn part(&mut self, place: usize) -> String {
        let here = format!("y{place}");
        if !self.done.insert(here.clone()) {
            return here;
        }
        let (from, core) = self.of.parts[place];
        self.core(core);
        let value = match from {
            None => format!("whole_part m{core}"),
            Some((from, second)) => {
                let before = self.part(from);
                let Core::Join(a, b) = self.of.cores[self.of.parts[from].1] else { unreachable!("it has two parts") };
                format!("{} m{a} m{b} {before}", if second { "second_part" } else { "first_part" })
            }
        };
        self.said.add(here.clone(), format!("part m{} m{core}", self.whole), value);
        here
    }
}

/// Proves the clauses from a place on, one for each cycle.
fn cycles(said: &mut Declarations, of: &clauses::Clauses, whole: usize, used: &[&Cycle], place: usize) {
    let known: BTreeSet<usize> = used.iter().flat_map(|c| c.iter().map(|(l, _)| l >> 1)).collect();
    let known: Vec<usize> = known.into_iter().collect();
    for v in &known {
        let Core::Apart(l) = of.cores[of.variables[*v]] else { unreachable!("a cycle has limits") };
        said.define(format!("v{v}"), "name", show_name(*v));
        said.define(format!("yes{v}"), "limit", show_limit(l));
        said.define(format!("no{v}"), "limit", show_limit(beyond(l)));
    }
    let root = limits(said, &known, 0, known.len());
    said.add(format!("i{root}"), format!("inside {root} {root}"), format!("all_limits {root}"));
    told(said, &known, &root, 0, known.len());
    for (k, cycle) in used.iter().enumerate() {
        let start = cycle[0].1.0;
        let c = format!("c{}", place + k);
        let (mut value, mut clause, mut above) = (format!("(stand {root} {start})"), "empty".to_string(), (0, 0));
        let mut to = start;
        for (l, (a, b, (p, q))) in cycle.iter().rev() {
            assert_eq!(*b, to, "a cycle");
            let sum = (above.0 + p, above.1 + q);
            value = format!(
                "(onward {{all := {root}}} {{f := {clause}}} {{a := {a}}} {{b := {b}}} {{c := {start}}} \
                 {{w := ({p}, {q})}} {{u := ({}, {})}} {} t{} {value})",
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
        said.add(
            format!("h{}", node(place + k, place + k + 1)),
            format!("held m{whole} table0 {}", node(place + k, place + k + 1)),
            format!("cycles_held m{whole} {} z{k} f{root}", node(place + k, place + k + 1)),
        );
    }
}

/// The limits of the known variables, which have the values that the numbers give them.
fn limits(said: &mut Declarations, known: &[usize], from: usize, to: usize) -> String {
    let (value, fits) = if to - from == 1 {
        let v = known[from];
        (format!("says (v{v}, (yes{v}, no{v}))"), format!("limit_fits v{v} yes{v} sa{v}"))
    } else {
        let half = usize::midpoint(from, to);
        let (a, b) = (limits(said, known, from, half), limits(said, known, half, to));
        (format!("more ({a}, {b})"), format!("both_fit {a} {b} f{a} f{b}"))
    };
    let here = format!("s{from}_{to}");
    said.define(here.clone(), "limits", value);
    said.add(format!("f{here}"), format!("fits table0 {here}"), fits);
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

/// That all clauses hold if the formula does, from one for each of them on.
fn hold(said: &mut Declarations, whole: usize, from: usize, to: usize) {
    if to - from == 1 {
        return;
    }
    let half = usize::midpoint(from, to);
    hold(said, whole, from, half);
    hold(said, whole, half, to);
    let (here, a, b) = (node(from, to), node(from, half), node(half, to));
    said.add(format!("h{here}"), format!("held m{whole} table0 {here}"), format!("both_held {a} {b} h{a} h{b}"));
}
