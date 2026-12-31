//! Clauses for a formula of SMT-LIB over truth values and differences of whole numbers.
//!
//! This shares nothing with `pkgs/smt`, so that a fault there does not come back here.

use std::collections::HashMap;

use super::certificate::Clause;

/// The number at the second place is at most so much above the one at the first place. The
/// number at 0 is the zero that all others are measured from.
pub type Limit = (usize, usize, i64);

#[derive(Default)]
pub struct Formula {
    pub variables: usize,
    pub clauses: Vec<Clause>,
    /// A variable with what it says if it is true and if it is false.
    pub limits: Vec<(usize, Limit, Limit)>,
}

enum Tree {
    Word(String),
    List(Vec<Tree>),
}
use Tree::{List, Word};

/// The factors of the numbers, and a constant at 0.
type Sum = HashMap<usize, i64>;

enum Value {
    Truth(usize),
    Number(Sum),
}
use Value::{Number, Truth};

#[derive(Default)]
struct Reader {
    out: Formula,
    names: HashMap<String, Value>,
    numbers: usize,
    known: HashMap<Limit, usize>,
}

type Read<T> = Result<T, String>;

fn trees(text: &str) -> Read<Vec<Tree>> {
    let plain: String =
        text.lines().map(|l| l.split(';').next().unwrap_or("")).fold(String::new(), |all, l| all + l + "\n");
    let mut open = vec![vec![]];
    for word in plain.replace('(', " ( ").replace(')', " ) ").split_whitespace() {
        let done = match word {
            "(" => {
                open.push(vec![]);
                continue;
            }
            ")" => List(open.pop().ok_or("a ) too many")?),
            _ => Word(word.into()),
        };
        open.last_mut().ok_or("a ) too many")?.push(done);
    }
    let all = open.pop().ok_or("a ) too many")?;
    if open.is_empty() { Ok(all) } else { Err("a ) is missing".into()) }
}

pub fn read(text: &str) -> Read<Formula> {
    let mut r = Reader::default();
    for command in trees(text)? {
        let List(parts) = command else {
            return Err("a word outside of a command".into());
        };
        match &parts[..] {
            [Word(w), ..] if ["set-logic", "set-info", "set-option", "check-sat", "exit"].contains(&w.as_str()) => {}
            [Word(w), Word(name), Word(sort)] if w == "declare-const" => r.declare(name, sort)?,
            [Word(w), Word(name), List(none), Word(sort)] if w == "declare-fun" && none.is_empty() => {
                r.declare(name, sort)?;
            }
            [Word(w), t] if w == "assert" => r.hold(t)?,
            _ => return Err("a command that this does not know".into()),
        }
    }
    Ok(r.out)
}

impl Reader {
    fn fresh(&mut self) -> usize {
        self.out.variables += 1;
        self.out.variables * 2 - 2
    }

    fn declare(&mut self, name: &str, sort: &str) -> Read<()> {
        let value = match sort {
            "Bool" => Truth(self.fresh()),
            "Int" => {
                self.numbers += 1;
                Number(Sum::from([(self.numbers, 1)]))
            }
            _ => return Err(format!("the sort {sort}")),
        };
        match self.names.insert(name.into(), value) {
            None => Ok(()),
            Some(_) => Err(format!("{name} is there twice")),
        }
    }

    fn hold(&mut self, t: &Tree) -> Read<()> {
        if let List(parts) = t
            && let [Word(w), kids @ ..] = &parts[..]
        {
            if w == "and" {
                return kids.iter().try_for_each(|k| self.hold(k));
            }
            if w == "or" {
                let clause = self.truths(kids)?;
                self.out.clauses.push(clause);
                return Ok(());
            }
        }
        let l = self.truth(t)?;
        self.out.clauses.push(vec![l]);
        Ok(())
    }

    fn truths(&mut self, kids: &[Tree]) -> Read<Clause> {
        kids.iter().map(|k| self.truth(k)).collect()
    }

    /// A literal that holds just if all of these do.
    fn all(&mut self, kids: Clause) -> usize {
        if let [one] = kids[..] {
            return one;
        }
        let g = self.fresh();
        self.out.clauses.extend(kids.iter().map(|k| vec![g ^ 1, *k]));
        self.out.clauses.push(kids.iter().map(|k| k ^ 1).chain([g]).collect());
        g
    }

    fn any(&mut self, kids: Clause) -> usize {
        self.all(kids.into_iter().map(|k| k ^ 1).collect()) ^ 1
    }

    fn alike(&mut self, a: usize, b: usize) -> usize {
        let (p, q) = (self.any(vec![a ^ 1, b]), self.any(vec![a, b ^ 1]));
        self.all(vec![p, q])
    }

    fn truth(&mut self, t: &Tree) -> Read<usize> {
        let parts = match t {
            Word(w) if w == "true" || w == "false" => {
                let l = self.fresh();
                self.out.clauses.push(vec![l]);
                return Ok(l ^ usize::from(w == "false"));
            }
            Word(w) => {
                return match self.names.get(w) {
                    Some(Truth(l)) => Ok(*l),
                    _ => Err(format!("{w} is no truth value")),
                };
            }
            List(parts) => parts,
        };
        let [Word(w), kids @ ..] = &parts[..] else {
            return Err("a list without an operator".into());
        };
        if kids.is_empty() {
            return Err(format!("{w} without anything"));
        }
        match w.as_str() {
            "not" if kids.len() == 1 => Ok(self.truth(&kids[0])? ^ 1),
            "and" => self.truths(kids).map(|k| self.all(k)),
            "or" => self.truths(kids).map(|k| self.any(k)),
            "=>" => {
                let mut k = self.truths(kids)?;
                let last = k.len() - 1;
                k[..last].iter_mut().for_each(|l| *l ^= 1);
                Ok(self.any(k))
            }
            "xor" => {
                let k = self.truths(kids)?;
                Ok(k[1..].iter().fold(k[0], |a, b| self.alike(a, *b) ^ 1))
            }
            "ite" if kids.len() == 3 => {
                let k = self.truths(kids)?;
                let (p, q) = (self.any(vec![k[0] ^ 1, k[1]]), self.any(vec![k[0], k[2]]));
                Ok(self.all(vec![p, q]))
            }
            "=" | "distinct" if self.sum(&kids[0]).is_err() => {
                let k = self.truths(kids)?;
                self.pairs(w, &k, |r, a, b| Ok(r.alike(*a, *b)))
            }
            "=" | "distinct" => {
                let k = self.sums(kids)?;
                self.pairs(w, &k, |r, a, b| {
                    let both = vec![r.at_most(a, b, 0)?, r.at_most(b, a, 0)?];
                    Ok(r.all(both))
                })
            }
            "<=" | "<" | ">=" | ">" => {
                let k = self.sums(kids)?;
                let next: Read<Clause> = k
                    .windows(2)
                    .map(|p| match w.as_str() {
                        "<=" => self.at_most(&p[0], &p[1], 0),
                        "<" => self.at_most(&p[0], &p[1], -1),
                        ">=" => self.at_most(&p[1], &p[0], 0),
                        _ => self.at_most(&p[1], &p[0], -1),
                    })
                    .collect();
                Ok(self.all(next?))
            }
            _ => Err(format!("the operator {w}")),
        }
    }

    /// All alike one after the other, or no two alike.
    fn pairs<T>(&mut self, how: &str, k: &[T], alike: impl Fn(&mut Self, &T, &T) -> Read<usize>) -> Read<usize> {
        let mut all = vec![];
        for i in 0..k.len() {
            for j in i + 1..k.len() {
                if how == "distinct" {
                    all.push(alike(self, &k[i], &k[j])? ^ 1);
                } else if j == i + 1 {
                    all.push(alike(self, &k[i], &k[j])?);
                }
            }
        }
        Ok(self.all(all))
    }

    fn sums(&self, kids: &[Tree]) -> Read<Vec<Sum>> {
        kids.iter().map(|k| self.sum(k)).collect()
    }

    fn sum(&self, t: &Tree) -> Read<Sum> {
        let parts = match t {
            Word(w) => {
                return match (w.parse::<i32>(), self.names.get(w)) {
                    (Ok(n), _) if n >= 0 => Ok(Sum::from([(0, n.into())])),
                    (_, Some(Number(s))) => Ok(s.clone()),
                    _ => Err(format!("{w} is no number")),
                };
            }
            List(parts) => parts,
        };
        let [Word(w), kids @ ..] = &parts[..] else {
            return Err("a list without an operator".into());
        };
        let kids = self.sums(kids)?;
        match (w.as_str(), &kids[..]) {
            ("+", _) => Ok(kids.iter().fold(Sum::new(), |a, b| plus(&a, b, 1))),
            ("-", [a]) => Ok(plus(&Sum::new(), a, -1)),
            ("-", [a, rest @ ..]) => Ok(rest.iter().fold(a.clone(), |a, b| plus(&a, b, -1))),
            _ => Err(format!("the operator {w}")),
        }
    }

    /// Whether a is at most so much above b.
    fn at_most(&mut self, a: &Sum, b: &Sum, above: i64) -> Read<usize> {
        let d = plus(a, b, -1);
        let most = above - d.get(&0).copied().unwrap_or(0);
        let mut parts: Vec<(i64, usize)> =
            d.into_iter().filter(|(v, f)| *v != 0 && *f != 0).map(|(v, f)| (f, v)).collect();
        parts.sort_unstable();
        let (from, to) = match parts[..] {
            [] => (0, 0),
            [(1, x)] => (0, x),
            [(-1, x)] => (x, 0),
            [(-1, y), (1, x)] => (y, x),
            _ => return Err("a sum that is no difference of two variables".into()),
        };
        let (yes, no) = ((from, to, most), (to, from, -most - 1));
        if let Some(l) = self.known.get(&yes) {
            return Ok(*l);
        }
        let l = self.fresh();
        self.known.insert(yes, l);
        self.known.insert(no, l ^ 1);
        self.out.limits.push((l >> 1, yes, no));
        Ok(l)
    }
}

fn plus(a: &Sum, b: &Sum, times: i64) -> Sum {
    let mut all = a.clone();
    for (v, f) in b {
        *all.entry(*v).or_default() += f * times;
    }
    all
}
