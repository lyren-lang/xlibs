//! Cycles of differences below zero.

use super::certificate::{Clause, asked};
use super::formula::{Formula, Limit};

/// Literals that cannot hold together, with what they say, from one number around to it.
pub type Cycle = Vec<(usize, Limit)>;

/// Cycles among what these values say, no two of which share all of their literals.
pub fn cycles(formula: &Formula, values: &[bool]) -> Vec<Cycle> {
    let mut edges: Cycle =
        formula.limits.iter().map(|(v, yes, no)| if values[*v] { (v * 2, *yes) } else { (v * 2 + 1, *no) }).collect();
    let mut all = vec![];
    while let Some(cycle) = below_zero(&edges) {
        edges.retain(|e| e.0 != cycle[0].0);
        all.push(cycle);
    }
    all
}

/// As Bellman and Ford do, from all numbers at once.
fn below_zero(edges: &[(usize, Limit)]) -> Option<Cycle> {
    let size = edges.iter().map(|(_, (a, b, _))| a.max(b) + 1).max()?;
    let mut height = vec![0; size];
    let mut through = vec![None; size];
    let mut fallen = None;
    for _ in 0..=size {
        fallen = None;
        for (i, (_, (a, b, w))) in edges.iter().enumerate() {
            if height[*a] + w < height[*b] {
                height[*b] = height[*a] + w;
                through[*b] = Some(i);
                fallen = Some(*b);
            }
        }
        fallen?;
    }
    let back = |at: usize| edges[through[at].expect("an edge")];
    let start = (0..size).fold(fallen?, |at, _| back(at).1.0);
    let mut cycle = vec![back(start)];
    while cycle.last()?.1.0 != start {
        cycle.push(back(cycle.last()?.1.0));
    }
    cycle.reverse();
    Some(cycle)
}

/// Values of the variables, or none if the solver has none.
pub fn values(solver: &str, n: usize, given: &[Clause]) -> Option<Vec<bool>> {
    let all: Vec<bool> = asked(solver, "model", n, given).into_iter().map(|v| v == 1).collect();
    (all.len() == n).then_some(all)
}
