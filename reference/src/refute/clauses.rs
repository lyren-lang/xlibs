//! Clauses for a formula, each with why it holds whenever the formula does.

use std::collections::HashMap;

use super::certificate::Clause;
use super::formula::Limit;
use super::formula::Source::{self, Alike, Also, AtMost, Choose, Either, Implies, No, Not, Truth, Unlike, Yes};

/// As the type `formula` in the proofs, with the places of the parts.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Core {
    Sure,
    Fact(usize),
    Apart(Limit),
    Deny(usize),
    Join(usize, usize),
}
use Core::{Apart, Deny, Fact, Join, Sure};

/// Why a clause holds.
#[derive(Clone, Copy)]
pub enum Why {
    /// It is what always holds.
    Sure,
    /// A join follows from its parts.
    Up(usize),
    /// The part with this number follows from a join.
    Down(usize, usize),
    /// A part of the whole formula, by its place in `parts`.
    One(usize),
    /// The same if it says that not all parts of a join hold.
    Any(usize),
}

#[derive(Default)]
pub struct Clauses {
    pub cores: Vec<Core>,
    /// For each core what it is a part of, if that is no other than the whole formula: the
    /// place there and whether it is the second one of the two.
    pub parts: Vec<(Option<(usize, bool)>, usize)>,
    /// What each variable stands for.
    pub variables: Vec<usize>,
    pub clauses: Vec<Clause>,
    pub why: Vec<Why>,
    places: HashMap<Core, usize>,
    literals: HashMap<usize, usize>,
}

impl Clauses {
    /// The same as the function `core` of the proofs makes, which the checker compares.
    pub fn core(&mut self, s: &Source) -> usize {
        match s {
            Yes => self.place(Sure),
            No => {
                let sure = self.place(Sure);
                self.place(Deny(sure))
            }
            Truth(n) => self.place(Fact(*n)),
            AtMost(l) => self.place(Apart(*l)),
            Not(a) => {
                let a = self.core(a);
                self.turn(a)
            }
            Also(k) => {
                let (a, b) = (self.core(&k[0]), self.core(&k[1]));
                self.place(Join(a, b))
            }
            Either(k) => {
                let (a, b) = (self.core(&k[0]), self.core(&k[1]));
                let a = self.turn(a);
                self.follow(a, b)
            }
            Implies(k) => {
                let (a, b) = (self.core(&k[0]), self.core(&k[1]));
                self.follow(a, b)
            }
            Alike(k) => self.alike(k),
            Unlike(k) => {
                let same = self.alike(k);
                self.turn(same)
            }
            Choose(k) => {
                let (c, a, b) = (self.core(&k[0]), self.core(&k[1]), self.core(&k[2]));
                let yes = self.follow(c, a);
                let c = self.turn(c);
                let no = self.follow(c, b);
                self.place(Join(yes, no))
            }
        }
    }

    pub fn place(&mut self, core: Core) -> usize {
        *self.places.entry(core).or_insert_with(|| {
            self.cores.push(core);
            self.cores.len() - 1
        })
    }

    fn turn(&mut self, a: usize) -> usize {
        if let Deny(b) = self.cores[a] { b } else { self.place(Deny(a)) }
    }

    fn follow(&mut self, a: usize, b: usize) -> usize {
        let b = self.turn(b);
        let both = self.place(Join(a, b));
        self.turn(both)
    }

    fn alike(&mut self, k: &[Source; 2]) -> usize {
        let (a, b) = (self.core(&k[0]), self.core(&k[1]));
        let (p, q) = (self.follow(a, b), self.follow(b, a));
        self.place(Join(p, q))
    }

    /// The joins from one on, each the second part of the one before it, and the last part.
    pub fn row(&self, mut join: usize) -> Vec<usize> {
        let mut all = vec![join];
        while let Join(_, b) = self.cores[join] {
            all.push(b);
            join = b;
        }
        all
    }

    /// The parts of a join, but for those that are the second part of the second part and so on.
    pub fn kids(&self, join: usize) -> Vec<usize> {
        let first = |i: &usize| if let Join(a, _) = self.cores[*i] { a } else { *i };
        self.row(join).iter().map(first).collect()
    }

    fn add(&mut self, clause: Clause, why: Why) {
        self.clauses.push(clause);
        self.why.push(why);
    }

    /// The literal for a core, with clauses that tie it to its parts.
    fn literal(&mut self, core: usize) -> usize {
        if let Deny(a) = self.cores[core] {
            return self.literal(a) ^ 1;
        }
        if let Some(l) = self.literals.get(&core) {
            return *l;
        }
        let l = self.variables.len() * 2;
        self.variables.push(core);
        self.literals.insert(core, l);
        match self.cores[core] {
            Join(..) => {
                let kids: Clause = self.kids(core).into_iter().map(|k| self.literal(k)).collect();
                for (i, k) in kids.iter().enumerate() {
                    self.add(vec![l ^ 1, *k], Why::Down(core, i));
                }
                self.add([l].into_iter().chain(kids.iter().map(|k| k ^ 1)).collect(), Why::Up(core));
            }
            Sure => self.add(vec![l], Why::Sure),
            _ => {}
        }
        l
    }

    /// Clauses for a part that has to hold.
    pub fn hold(&mut self, from: Option<(usize, bool)>, core: usize) {
        let place = self.parts.len();
        self.parts.push((from, core));
        match self.cores[core] {
            Join(a, b) => {
                self.hold(Some((place, false)), a);
                self.hold(Some((place, true)), b);
            }
            Deny(a) if matches!(self.cores[a], Join(..)) => {
                let clause = self.kids(a).into_iter().map(|k| self.literal(k) ^ 1).collect();
                self.add(clause, Why::Any(place));
            }
            _ => {
                let l = self.literal(core);
                self.add(vec![l], Why::One(place));
            }
        }
    }
}
