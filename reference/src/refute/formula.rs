//! Formulas of SMT-LIB over truth values and differences of whole numbers.
//!
//! This shares nothing with `pkgs/smt`, so that a fault there does not come back here. That
//! `read` gives the formula of the file is the one thing that no proof looks at.

use std::collections::HashMap;

/// The number at the second place is at most the difference of the pair above the one at the
/// first place. The number at 0 is the zero that all others are measured from.
pub type Limit = (usize, usize, (i64, i64));

/// The opposite of a limit, as `beyond` in the proofs has it.
pub fn beyond((a, b, (p, q)): Limit) -> Limit {
    (b, a, (q, p + 1))
}

/// As the type `source` in the proofs.
#[derive(Clone)]
pub enum Source {
    Yes,
    No,
    Truth(usize),
    AtMost(Limit),
    Not(Box<Source>),
    Also(Box<[Source; 2]>),
    Either(Box<[Source; 2]>),
    Implies(Box<[Source; 2]>),
    Unlike(Box<[Source; 2]>),
    Alike(Box<[Source; 2]>),
    Choose(Box<[Source; 3]>),
}
use Source::{Alike, Also, AtMost, Choose, Either, Implies, No, Not, Truth, Unlike, Yes};

type Pair = fn(Box<[Source; 2]>) -> Source;

enum Tree {
    Word(String),
    List(Vec<Tree>),
}
use Tree::{List, Word};

/// The factors of the numbers, and a constant at 0.
type Sum = HashMap<usize, i64>;

enum Value {
    Bool(usize),
    Int(Sum),
}
use Value::{Bool, Int};

#[derive(Default)]
struct Reader {
    names: HashMap<String, Value>,
    truths: usize,
    numbers: usize,
    known: HashMap<Limit, Source>,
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

/// What the file asserts, one after the other.
pub fn read(text: &str) -> Read<Vec<Source>> {
    let mut r = Reader::default();
    let mut all = vec![];
    for command in trees(text)? {
        let List(parts) = command else { return Err("a word outside of a command".into()) };
        match &parts[..] {
            [Word(w), ..] if ["set-logic", "set-info", "set-option", "check-sat", "exit"].contains(&w.as_str()) => {}
            [Word(w), Word(name), Word(sort)] if w == "declare-const" => r.declare(name, sort)?,
            [Word(w), Word(name), List(none), Word(sort)] if w == "declare-fun" && none.is_empty() => {
                r.declare(name, sort)?;
            }
            [Word(w), t] if w == "assert" => all.push(r.truth(t)?),
            _ => return Err("a command that this does not know".into()),
        }
    }
    Ok(all)
}

/// a and (b and c), and so on.
fn row(how: Pair, all: Vec<Source>) -> Source {
    all.into_iter().rev().reduce(|rest, one| how(Box::new([one, rest]))).unwrap_or(Yes)
}

impl Reader {
    fn declare(&mut self, name: &str, sort: &str) -> Read<()> {
        let value = match sort {
            "Bool" => {
                self.truths += 1;
                Bool(self.truths - 1)
            }
            "Int" => {
                self.numbers += 1;
                Int(Sum::from([(self.numbers, 1)]))
            }
            _ => return Err(format!("the sort {sort}")),
        };
        match self.names.insert(name.into(), value) {
            None => Ok(()),
            Some(_) => Err(format!("{name} is there twice")),
        }
    }

    fn all(&mut self, kids: &[Tree]) -> Read<Vec<Source>> {
        kids.iter().map(|k| self.truth(k)).collect()
    }

    fn truth(&mut self, t: &Tree) -> Read<Source> {
        let parts = match t {
            Word(w) if w == "true" => return Ok(Yes),
            Word(w) if w == "false" => return Ok(No),
            Word(w) => {
                return match self.names.get(w) {
                    Some(Bool(n)) => Ok(Truth(*n)),
                    _ => Err(format!("{w} is no truth value")),
                };
            }
            List(parts) => parts,
        };
        let [Word(w), kids @ ..] = &parts[..] else { return Err("a list without an operator".into()) };
        if kids.is_empty() {
            return Err(format!("{w} without anything"));
        }
        match w.as_str() {
            "not" if kids.len() == 1 => Ok(Not(Box::new(self.truth(&kids[0])?))),
            "and" => Ok(row(Also, self.all(kids)?)),
            "or" => Ok(row(Either, self.all(kids)?)),
            "=>" => Ok(row(Implies, self.all(kids)?)),
            "xor" => {
                let all = self.all(kids)?;
                Ok(all.into_iter().reduce(|a, b| Unlike(Box::new([a, b]))).expect("one at least"))
            }
            "ite" if kids.len() == 3 => {
                let all: Box<[Source; 3]> = self.all(kids)?.try_into().map_err(|_| "ite")?;
                Ok(Choose(all))
            }
            "=" | "distinct" if self.sum(&kids[0]).is_err() => {
                let k = self.all(kids)?;
                pairs(w, &k, |a, b, same| Ok((if same { Alike } else { Unlike })(Box::new([a.clone(), b.clone()]))))
            }
            "=" | "distinct" => {
                let k = self.sums(kids)?;
                pairs(w, &k, |a, b, same| {
                    let both = Also(Box::new([self.at_most(a, b, 0)?, self.at_most(b, a, 0)?]));
                    Ok(if same { both } else { Not(Box::new(both)) })
                })
            }
            "<=" | "<" | ">=" | ">" => {
                let k = self.sums(kids)?;
                let next: Read<Vec<Source>> = k
                    .windows(2)
                    .map(|p| match w.as_str() {
                        "<=" => self.at_most(&p[0], &p[1], 0),
                        "<" => self.at_most(&p[0], &p[1], -1),
                        ">=" => self.at_most(&p[1], &p[0], 0),
                        _ => self.at_most(&p[1], &p[0], -1),
                    })
                    .collect();
                Ok(row(Also, next?))
            }
            _ => Err(format!("the operator {w}")),
        }
    }

    fn sums(&self, kids: &[Tree]) -> Read<Vec<Sum>> {
        kids.iter().map(|k| self.sum(k)).collect()
    }

    fn sum(&self, t: &Tree) -> Read<Sum> {
        let parts = match t {
            Word(w) => {
                return match (w.parse::<i32>(), self.names.get(w)) {
                    (Ok(n), _) if n >= 0 => Ok(Sum::from([(0, n.into())])),
                    (_, Some(Int(s))) => Ok(s.clone()),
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
    fn at_most(&mut self, a: &Sum, b: &Sum, above: i64) -> Read<Source> {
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
        let pair = |w: i64| (w.max(0), (-w).max(0));
        let yes = (from, to, pair(most));
        // The opposite of what is there already is that with a not, so that both share a variable.
        let no = (to, from, pair(-most - 1));
        let known = self.known.entry(yes).or_insert(AtMost(yes)).clone();
        self.known.entry(no).or_insert(Not(Box::new(AtMost(yes))));
        Ok(known)
    }
}

/// All alike one after the other, or no two alike.
fn pairs<T>(how: &str, k: &[T], mut pair: impl FnMut(&T, &T, bool) -> Read<Source>) -> Read<Source> {
    let mut all = vec![];
    for i in 0..k.len() {
        for j in i + 1..k.len() {
            if how == "distinct" {
                all.push(pair(&k[i], &k[j], false)?);
            } else if j == i + 1 {
                all.push(pair(&k[i], &k[j], true)?);
            }
        }
    }
    Ok(row(Also, all))
}

fn plus(a: &Sum, b: &Sum, times: i64) -> Sum {
    let mut all = a.clone();
    for (v, f) in b {
        *all.entry(*v).or_default() += f * times;
    }
    all
}
