//! # Linear programming solver
//!
//! Implements the [simplex method](<https://en.wikipedia.org/wiki/Simplex_algorithm>) to solve a linear programming problem.
#![allow(unused)]

use anyhow::Result;
use approx::{abs_diff_eq, relative_eq};
use colored::Colorize;
use itertools::Itertools;
use nalgebra::{ComplexField, Const, DMatrix, DVector, Dyn, OMatrix, U1, Vector1, stack};
use num::rational::Rational64;
use num::{Signed, Zero};
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::fmt::Formatter;
use std::ops::{Index, IndexMut};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LPOps {
    Eq,
    Gte,
    Lte,
}

fn to_rational(x: i64) -> Rational64 {
    Rational64::from_integer(x)
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LPBuilder {
    pub(crate) objective: Vec<i64>,
    pub(crate) constraints: Vec<Vec<i64>>,
    pub(crate) ans: Vec<i64>,
    pub(crate) ops: Vec<LPOps>,
}

impl LPBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_objective(&mut self, objective: Vec<i64>) -> &mut Self {
        self.objective = objective;
        self
    }

    pub fn add_constraint(
        &mut self,
        mut constraint: Vec<i64>,
        mut op: LPOps,
        mut ans: i64,
    ) -> &mut Self {
        // Need to ensure that RHS of constraint is positive
        if ans < 0 {
            ans *= -1;
            for term in constraint.iter_mut() {
                *term *= -1;
            }
            op = match op {
                LPOps::Eq => LPOps::Eq,
                LPOps::Gte => LPOps::Lte,
                LPOps::Lte => LPOps::Gte,
            }
        }

        let constraint_exists = self
            .constraints
            .iter()
            .enumerate()
            .filter(|&(ind, c)| c == &constraint)
            .map(|(ind, _)| ind)
            .any(|ind| (self.ops[ind] == op && self.ans[ind] == ans));

        if !constraint_exists {
            self.constraints.push(constraint);
            self.ans.push(ans);
            self.ops.push(op);
        }
        self
    }

    pub fn build(&self) -> LinearProgrammingProblem {
        let m = self.constraints.len();
        let n_x = self.constraints.first().map(|v| v.len()).unwrap_or(0);

        let n_slack = self
            .ops
            .iter()
            .filter(|&op| matches!(op, LPOps::Lte | LPOps::Gte))
            .count();

        let n_art = self
            .ops
            .iter()
            .filter(|&op| matches!(op, LPOps::Gte | LPOps::Eq))
            .count();

        let slack_start = n_x;
        let art_start = slack_start + n_slack;
        let z_col = art_start + n_art;
        let w_col = z_col + 1;
        let rhs_col = w_col + 1;

        let total_cols = rhs_col + 1;
        let total_rows = m + 2;

        let p2_row = m;
        let p1_row = m + 1;

        let mut t = Tableau::new(total_rows, total_cols);
        let mut active = vec![usize::MAX; total_rows];

        let mut slack_j = slack_start;
        let mut art_j = art_start;

        // Constraints
        for i in 0..m {
            for (j, tableau_cell) in t.row_mut(i).iter_mut().enumerate().take(n_x) {
                *tableau_cell = Rational64::from_integer(self.constraints[i][j]);
            }

            match self.ops[i] {
                LPOps::Lte => {
                    t[(i, slack_j)] = Rational64::ONE;
                    active[i] = slack_j;
                    slack_j += 1;
                }
                LPOps::Gte => {
                    // surplus -1 and artificial +1, basic is artificial
                    t[(i, slack_j)] = -Rational64::ONE;
                    slack_j += 1;

                    t[(i, art_j)] = Rational64::ONE;
                    active[i] = art_j;
                    art_j += 1;
                }
                LPOps::Eq => {
                    t[(i, art_j)] = Rational64::ONE;
                    active[i] = art_j;
                    art_j += 1;
                }
            }

            t[(i, rhs_col)] = Rational64::from_integer(self.ans[i])
        }

        // Phase 2 objective: -c^T x + z = 0
        for (j, tableau_cell) in t.row_mut(p2_row).iter_mut().enumerate().take(n_x) {
            *tableau_cell = Rational64::from_integer(-self.objective[j]);
        }
        t[(p2_row, z_col)] = Rational64::ONE;
        active[p2_row] = z_col;

        // Phase 1 objective: (sum artificials) + w = 0  => w = -sum a
        // Initialise the coefficients on artificials to +1, and w to +1.
        for tableau_cell in t.row_mut(p1_row).iter_mut().take(z_col).skip(art_start) {
            *tableau_cell = Rational64::ONE;
        }
        t[(p1_row, w_col)] = Rational64::ONE;
        active[p1_row] = w_col;

        let mut lp = LinearProgrammingProblem {
            tableau: t,
            n_constraints: m,
            slack_var_start: slack_start,
            artificial_var_start: art_start,
            z_col,
            rhs_col,
            active,
        };

        // "Price out" phase 1 objective with respect to the initial basis:
        // For each constraint row where an artificial is basic, eliminate it from the phase 1 row.
        for i in 0..m {
            let bc = lp.active[i];
            if bc >= lp.artificial_var_start && bc < lp.z_col {
                // Phase1 has +1 at this artificial; subtract the row to make it 0.
                lp.row_add_scaled(p1_row, i, -lp.tableau[(p1_row, bc)]);
            }
        }

        lp
    }
}

fn _subscript_variable(variable: char, ind: usize) -> String {
    let ind_str = ind
        .to_string()
        .chars()
        .map(|c| match c {
            '0' => '\u{2080}',
            '1' => '\u{2081}',
            '2' => '\u{2082}',
            '3' => '\u{2083}',
            '4' => '\u{2084}',
            '5' => '\u{2085}',
            '6' => '\u{2086}',
            '7' => '\u{2087}',
            '8' => '\u{2088}',
            '9' => '\u{2089}',
            _ => c,
        })
        .collect::<String>();
    format!("{}{}", variable, ind_str)
}

fn _pretty_print_variable(variable: char, ind: usize, term: f64) -> String {
    let variable = _subscript_variable(variable, ind);

    if term == 1_f64 {
        variable
    } else if term == -1_f64 {
        format!("-{}", variable)
    } else {
        format!("{}{}", term, variable)
    }
}

/// A dense simplex tableau backed by one contiguous buffer rather than a
/// `Vec` of row `Vec`s, so building and cloning (once per branch-and-bound
/// node) touch a single allocation instead of one per row, and pivoting -
/// the hottest loop in the solver - touches none at all.
#[derive(Debug, Clone)]
struct Tableau {
    data: Vec<Rational64>,
    n_cols: usize,
}

impl Tableau {
    fn new(n_rows: usize, n_cols: usize) -> Self {
        Self {
            data: vec![Rational64::zero(); n_rows * n_cols],
            n_cols,
        }
    }

    fn n_rows(&self) -> usize {
        self.data.len() / self.n_cols
    }

    fn row(&self, r: usize) -> &[Rational64] {
        &self.data[r * self.n_cols..(r + 1) * self.n_cols]
    }

    fn row_mut(&mut self, r: usize) -> &mut [Rational64] {
        &mut self.data[r * self.n_cols..(r + 1) * self.n_cols]
    }

    /// Inserts a new row of `n_cols` values at row index `r`, shifting every
    /// row at/after `r` down by one.
    fn insert_row(&mut self, r: usize, row: Vec<Rational64>) {
        debug_assert_eq!(row.len(), self.n_cols);
        let pos = r * self.n_cols;
        self.data.splice(pos..pos, row);
    }

    /// Inserts a new all-zero column at `pos` into every row, shifting
    /// everything at/after `pos` right by one.
    fn insert_col(&mut self, pos: usize) {
        let n_rows = self.n_rows();
        let old_cols = self.n_cols;
        let mut data = Vec::with_capacity(n_rows * (old_cols + 1));
        for r in 0..n_rows {
            let start = r * old_cols;
            data.extend_from_slice(&self.data[start..start + pos]);
            data.push(Rational64::zero());
            data.extend_from_slice(&self.data[start + pos..start + old_cols]);
        }
        self.data = data;
        self.n_cols = old_cols + 1;
    }
}

impl Index<(usize, usize)> for Tableau {
    type Output = Rational64;

    fn index(&self, (r, c): (usize, usize)) -> &Rational64 {
        &self.data[r * self.n_cols + c]
    }
}

impl IndexMut<(usize, usize)> for Tableau {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut Rational64 {
        &mut self.data[r * self.n_cols + c]
    }
}

/// Solve LP problem using normal simplex method.
#[derive(Clone)]
pub struct LinearProgrammingProblem {
    /// The simplex tableau.
    tableau: Tableau,
    /// Number of constraints
    n_constraints: usize,
    /// Index where slack variables start.
    slack_var_start: usize,
    /// Index where artificial variables start.
    artificial_var_start: usize,
    z_col: usize,
    rhs_col: usize,
    active: Vec<usize>,
}

pub enum SimplexResult {
    Optimal,
    Unbounded,
}

impl LinearProgrammingProblem {
    fn is_basic_in_constraints(&self, col: usize) -> bool {
        self.active
            .iter()
            .take(self.n_constraints)
            .any(|&bc| bc == col)
    }

    fn rhs(&self, row: usize) -> Rational64 {
        self.tableau[(row, self.rhs_col)]
    }

    fn row_add_scaled(&mut self, dst: usize, src: usize, scale: Rational64) {
        if scale.is_zero() {
            return;
        }
        for j in 0..self.tableau.n_cols {
            let v = scale * self.tableau[(src, j)];
            self.tableau[(dst, j)] += v;
        }
    }

    /// Choose entering variable as the most negative coefficient in the objective row
    /// among allowed columns, excluding `z`, `w`, `rhs`, and columns currently basic.
    fn pivot_col(&self, obj_row: usize) -> Option<usize> {
        self.tableau.row(obj_row)[0..self.artificial_var_start]
            .iter()
            .enumerate()
            .filter(|&(col, coeff)| !self.is_basic_in_constraints(col) && coeff.is_negative())
            .min_by_key(|&(_, coeff)| *coeff)
            .map(|(col, _)| col)
    }

    /// Choose leaving row by minimum ratio test among constraint rows with positive pivot column coefficient.
    fn pivot_row(&self, enter_col: usize) -> Option<usize> {
        (0..self.n_constraints)
            .map(|i| (i, self.tableau[(i, enter_col)]))
            .filter(|(_, a)| a.is_positive())
            .min_by_key(|&(i, a)| self.rhs(i) / a)
            .map(|(i, _)| i)
    }

    /// Correct Gauss-Jordan simplex pivot:
    /// - Normalise the pivot row so the pivot element becomes 1.
    /// - Eliminate the entering column from all other rows.
    fn pivot(&mut self, pr: usize, pc: usize) {
        let pivot = self.tableau[(pr, pc)];
        assert!(!pivot.is_zero(), "pivot element must be non-zero");

        // Normalize pivot row so the pivot element becomes 1.
        for cell in self.tableau.row_mut(pr) {
            *cell /= pivot;
        }

        // Eliminate the entering column from every other row. Splitting the
        // flat buffer around the pivot row lets it stay borrowed read-only
        // while every other row is borrowed mutably at the same time,
        // avoiding a per-pivot row clone in what's the hottest loop in the
        // solver.
        let n_cols = self.tableau.n_cols;
        let (before, rest) = self.tableau.data.split_at_mut(pr * n_cols);
        let (pivot_row, after) = rest.split_at_mut(n_cols);

        for row in before.chunks_mut(n_cols).chain(after.chunks_mut(n_cols)) {
            let factor = row[pc];
            if factor.is_zero() {
                continue;
            }
            for (cell, &p) in row.iter_mut().zip(pivot_row.iter()) {
                *cell -= factor * p;
            }
        }

        self.active[pr] = pc;
    }

    fn remove_degenerate_artificials_from_basis(&mut self) {
        for i in 0..self.n_constraints {
            let basic = self.active[i];

            // Artificial basic?
            if !(basic >= self.artificial_var_start && basic < self.z_col) {
                continue;
            }
            // If this artificial is non-degenerate (rhs != 0), that
            // indicates phase 1 didn't actually drive artificials to
            // 0 (infeasible or not fully optimized).
            if !self.rhs(i).is_zero() {
                continue;
            }

            // Find a non-artificial, nonbasic column with a nonzero coefficient in this row.
            let entering = (0..self.artificial_var_start).find(|&col| {
                !self.tableau[(i, col)].is_zero() && !self.is_basic_in_constraints(col)
            });

            if let Some(col) = entering {
                self.pivot(i, col);
            }
        }
    }

    /// Inserts a new all-zero column at `pos` into every row (shifting
    /// everything at/after `pos` right by one), and keeps `active` consistent
    /// by bumping any basic-column index that was `>= pos`.
    fn insert_zero_column(&mut self, pos: usize) {
        self.tableau.insert_col(pos);
        for a in self.active.iter_mut() {
            if *a >= pos {
                *a += 1;
            }
        }
    }

    /// Adds one new bound constraint `x[k] <op> rhs` (exactly the kind of
    /// single-variable bound `branch_and_bound` introduces at each node) to
    /// an already-solved tableau, instead of rebuilding the whole LP from
    /// `LPBuilder::build()` and re-running the full two-phase simplex from an
    /// all-artificial starting basis.
    ///
    /// Columns always mean the same original variable regardless of how
    /// other rows have been pivoted, so `x[k] <op> rhs` is first written
    /// literally in terms of the original variables. If `x[k]` is currently
    /// basic in some row, that row is subtracted out (the same elimination a
    /// pivot performs) so the new row stays consistent with the existing
    /// Gauss-Jordan form - every other already-basic column keeps its 0
    /// elsewhere, since the row used for elimination already has 0 at those
    /// columns. The new row gets its own fresh slack/surplus (and, if
    /// needed, artificial) column, following the same layout
    /// `LPBuilder::build()` uses. Call [`Self::maximize`] (or
    /// [`Self::minimize`]) again afterwards to re-optimize from here - most
    /// of the existing tableau is already optimal, so this is normally just
    /// a handful of pivots rather than a full re-solve.
    fn add_bound(&mut self, k: usize, op: LPOps, rhs: i64) {
        let new_row_idx = self.n_constraints;
        let mut row = vec![Rational64::zero(); self.tableau.n_cols];
        row[k] = Rational64::ONE;
        let mut rhs = to_rational(rhs);
        let mut op = op;

        if let Some(basic_row) = self.active[0..self.n_constraints]
            .iter()
            .position(|&c| c == k)
        {
            for (cell, &basic) in row.iter_mut().zip(self.tableau.row(basic_row)) {
                *cell -= basic;
            }
            rhs -= self.rhs(basic_row);
        }

        // Keep the RHS non-negative, the same way LPBuilder::add_constraint
        // does, flipping the inequality direction if needed.
        if rhs.is_negative() {
            for v in row.iter_mut() {
                *v = -*v;
            }
            rhs = -rhs;
            op = match op {
                LPOps::Lte => LPOps::Gte,
                LPOps::Gte => LPOps::Lte,
                LPOps::Eq => LPOps::Eq,
            };
        }

        // This row's own slack/surplus column, inserted right before the
        // existing artificial block so [x][slack][artificial][z][w][rhs]
        // stays in order.
        let slack_col = self.artificial_var_start;
        let slack_val = match op {
            LPOps::Lte => Rational64::ONE,
            LPOps::Gte => -Rational64::ONE,
            LPOps::Eq => Rational64::zero(),
        };
        self.insert_zero_column(slack_col);
        row.insert(slack_col, slack_val);
        self.artificial_var_start += 1;
        self.z_col += 1;
        self.rhs_col += 1;

        let basic_col = if matches!(op, LPOps::Lte) {
            slack_col
        } else {
            let art_col = self.z_col;
            self.insert_zero_column(art_col);
            row.insert(art_col, Rational64::ONE);
            self.z_col += 1;
            self.rhs_col += 1;
            art_col
        };

        row[self.rhs_col] = rhs;

        if !matches!(op, LPOps::Lte) {
            // Price this new artificial into the Phase 1 objective row, the
            // same way LPBuilder::build() prices out the initial artificials.
            let p1_row = self.n_constraints + 1;
            for (cell, &r) in self.tableau.row_mut(p1_row).iter_mut().zip(&row) {
                *cell -= r;
            }
        }

        self.tableau.insert_row(new_row_idx, row);
        self.active.insert(new_row_idx, basic_col);
        self.n_constraints += 1;
    }

    fn simplex(&mut self, obj_row: usize) -> SimplexResult {
        loop {
            let Some(enter) = self.pivot_col(obj_row) else {
                return SimplexResult::Optimal;
            };
            let Some(leave) = self.pivot_row(enter) else {
                return SimplexResult::Unbounded;
            };
            self.pivot(leave, enter);
        }
    }

    pub fn minimize(&mut self) -> Option<Rational64> {
        let p2 = self.n_constraints;
        let slack_var_start = self.slack_var_start;
        for v in self.tableau.row_mut(p2)[0..slack_var_start].iter_mut() {
            *v = -*v;
        }
        self.maximize().map(|n| -n)
    }

    pub fn maximize(&mut self) -> Option<Rational64> {
        let p2 = self.n_constraints;
        let p1 = self.n_constraints + 1;

        match self.simplex(p1) {
            SimplexResult::Optimal => {}
            SimplexResult::Unbounded => return None,
        }

        // Feasibility: w = RHS in phase1 row (since w is the objective variable with coefficient 1).
        if !self.rhs(p1).is_zero() {
            return None; // infeasible
        }
        self.remove_degenerate_artificials_from_basis();

        match self.simplex(p2) {
            SimplexResult::Optimal => Some(self.rhs(p2)),
            SimplexResult::Unbounded => None,
        }
    }

    pub fn solution_x(&self) -> Vec<Rational64> {
        let mut x = vec![Rational64::ZERO; self.slack_var_start];

        for row in 0..self.n_constraints {
            let col = self.active[row];
            if col < self.slack_var_start {
                x[col] = self.tableau[(row, self.rhs_col)];
            }
        }

        x
    }
}

pub fn branch_and_bound(root: &LPBuilder) -> Option<i64> {
    let mut best: Option<i64> = None;
    let mut stack = vec![root.build()];
    // Only the root needs the one-time Phase 2 sign flip `minimize()` does;
    // every other node is a clone of an already-`minimize()`d instance (the
    // sign flip must happen exactly once per LP, not once per node), so it
    // re-optimizes via `maximize()` directly and negates the result itself.
    let mut is_root = true;

    while let Some(mut lp) = stack.pop() {
        let obj = if is_root {
            is_root = false;
            lp.minimize()
        } else {
            lp.maximize().map(|n| -n)
        };
        let Some(obj) = obj else {
            continue; // infeasible/unbounded node
        };
        let node_lb = obj.ceil();
        if let Some(best_val) = best
            && node_lb >= best_val.into()
        {
            continue;
        }
        let x = lp.solution_x();
        // Branch on the most-fractional variable (closest to a half) rather
        // than just the first one found - this tends to shrink the search
        // tree compared to an arbitrary choice.
        let half = Rational64::new(1, 2);
        if let Some((k, xk)) = x
            .iter()
            .enumerate()
            .filter(|(_, v)| !v.is_integer())
            .min_by_key(|&(_, v)| (*v - v.floor() - half).abs())
        {
            let lo = xk.floor().to_integer();
            let hi = xk.ceil().to_integer();
            let mut lp_le = lp.clone();
            lp_le.add_bound(k, LPOps::Lte, lo);
            let mut lp_ge = lp;
            lp_ge.add_bound(k, LPOps::Gte, hi);
            stack.push(lp_le);
            stack.push(lp_ge);
        } else {
            let obj_i = obj.to_integer();
            best = Some(best.map_or(obj_i, |cur| cur.min(obj_i)));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    fn lp_builder() -> LPBuilder {
        let mut builder = LPBuilder::new();
        builder.add_objective(vec![2, 3, 4]);
        builder.add_constraint(vec![3, 2, 1], LPOps::Lte, 10);
        builder.add_constraint(vec![2, 5, 3], LPOps::Lte, 15);
        builder
    }

    fn lp_solver() -> LinearProgrammingProblem {
        lp_builder().build()
    }

    #[test]
    fn test_build() {
        let b1 = lp_builder();
        let b2 = LPBuilder::default()
            .add_objective(vec![2, 3, 4])
            .add_constraint(vec![3, 2, 1], LPOps::Lte, 10)
            .add_constraint(vec![2, 5, 3], LPOps::Lte, 15)
            .clone();
        assert_eq!(b1, b2);
    }

    #[test]
    fn test_solve() {
        let mut solver = lp_solver();
        assert_eq!(solver.maximize(), Some(Rational64::from_integer(20)));
    }

    #[test]
    fn test_add_constraint_normalizes_negative_rhs() {
        let mut builder = LPBuilder::new();
        builder.add_constraint(vec![1, 2], LPOps::Gte, -5);

        assert_eq!(builder.constraints, vec![vec![-1, -2]]);
        assert_eq!(builder.ops, vec![LPOps::Lte]);
        assert_eq!(builder.ans, vec![5]);

        // Eq's direction has no "flip" to undo, so it stays Eq.
        let mut builder = LPBuilder::new();
        builder.add_constraint(vec![1, 2], LPOps::Eq, -5);
        assert_eq!(builder.ops, vec![LPOps::Eq]);
    }

    #[test]
    fn test_add_constraint_dedups_identical_constraints() {
        let mut builder = LPBuilder::new();
        builder.add_constraint(vec![1, 2], LPOps::Lte, 10);
        builder.add_constraint(vec![1, 2], LPOps::Lte, 10);
        assert_eq!(builder.constraints.len(), 1);

        // Same coefficients but a different RHS is not a duplicate.
        builder.add_constraint(vec![1, 2], LPOps::Lte, 20);
        assert_eq!(builder.constraints.len(), 2);
    }

    #[test]
    fn test_minimize() {
        // Minimising 2x + 3y subject to x + y >= 4 is cheapest by pushing all
        // weight onto the cheaper variable x: x=4, y=0, cost=8.
        let mut builder = LPBuilder::new();
        builder.add_objective(vec![2, 3]);
        builder.add_constraint(vec![1, 1], LPOps::Gte, 4);

        let mut lp = builder.build();
        assert_eq!(lp.minimize(), Some(Rational64::from_integer(8)));
    }

    #[test]
    fn test_infeasible_returns_none() {
        // x = 5 and x = 10 can't both hold.
        let mut builder = LPBuilder::new();
        builder.add_objective(vec![1]);
        builder.add_constraint(vec![1], LPOps::Eq, 5);
        builder.add_constraint(vec![1], LPOps::Eq, 10);

        let mut lp = builder.build();
        assert_eq!(lp.maximize(), None);
    }

    #[test]
    fn test_unbounded_returns_none() {
        // maximize x + y s.t. x - y <= 5: y can grow without limit alongside
        // x, so the objective is unbounded above. Only Lte constraints are
        // used, so the origin is always feasible and this None can only come
        // from the Unbounded branch, not infeasibility.
        let mut builder = LPBuilder::new();
        builder.add_objective(vec![1, 1]);
        builder.add_constraint(vec![1, -1], LPOps::Lte, 5);

        let mut lp = builder.build();
        assert_eq!(lp.maximize(), None);
    }

    #[test]
    fn test_branch_and_bound_requires_branching() {
        // minimize x + y s.t. 2x + 2y >= 7: the LP relaxation's optimum is
        // 3.5 (fractional), so branch_and_bound must actually branch. The
        // integer optimum is 4 (e.g. x=4, y=0).
        let mut builder = LPBuilder::new();
        builder.add_objective(vec![1, 1]);
        builder.add_constraint(vec![2, 2], LPOps::Gte, 7);

        assert_eq!(branch_and_bound(&builder), Some(4));
    }

    #[test]
    fn test_branch_and_bound_infeasible() {
        let mut builder = LPBuilder::new();
        builder.add_objective(vec![1]);
        builder.add_constraint(vec![1], LPOps::Eq, 5);
        builder.add_constraint(vec![1], LPOps::Eq, 6);

        assert_eq!(branch_and_bound(&builder), None);
    }

    #[test]
    fn test_add_bound_matches_full_rebuild() {
        // Warm-start path: solve once, then bound x[0] <= 1 and re-optimize
        // from the existing tableau (what branch_and_bound does per node).
        let mut warm = lp_builder().build();
        assert!(warm.maximize().is_some());
        warm.add_bound(0, LPOps::Lte, 1);
        let warm_result = warm.maximize();

        // Cold path: the same extra bound, but baked in from a full rebuild.
        let mut cold_builder = lp_builder();
        cold_builder.add_constraint(vec![1, 0, 0], LPOps::Lte, 1);
        let mut cold = cold_builder.build();
        let cold_result = cold.maximize();

        assert_eq!(warm_result, cold_result);
    }
}
