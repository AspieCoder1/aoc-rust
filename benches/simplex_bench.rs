use aoc::utils::simplex::{LPBuilder, LPOps, branch_and_bound};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

/// A small 2-variable system shaped like 2024 day13's "claw machine"
/// problems: two buttons, each nudging an (x, y) position, minimising total
/// presses to reach an exact target.
fn claw_machine() -> LPBuilder {
    let mut builder = LPBuilder::new();
    builder.add_objective(vec![1, 1]);
    builder.add_constraint(vec![94, 22], LPOps::Eq, 8400);
    builder.add_constraint(vec![34, 67], LPOps::Eq, 5400);
    builder
}

/// A synthetic stand-in for a larger wiring-constraint system in the shape
/// of 2025 day10 (more buttons, Gte lower bounds rather than day10's exact
/// Eq constraints, chosen so the LP relaxation is fractional and
/// branch_and_bound has real branching work to do).
fn larger_system() -> LPBuilder {
    let mut builder = LPBuilder::new();
    builder.add_objective(vec![1; 6]);
    builder.add_constraint(vec![2, 2, 2, 0, 0, 0], LPOps::Gte, 7);
    builder.add_constraint(vec![0, 0, 0, 2, 2, 2], LPOps::Gte, 9);
    builder.add_constraint(vec![1, 0, 0, 1, 0, 0], LPOps::Gte, 3);
    builder
}

fn bench_branch_and_bound(c: &mut Criterion) {
    let mut group = c.benchmark_group("Simplex BranchAndBound");

    group.bench_function("claw_machine", |b| {
        b.iter(|| black_box(branch_and_bound(black_box(&claw_machine()))))
    });

    group.bench_function("larger_system", |b| {
        b.iter(|| black_box(branch_and_bound(black_box(&larger_system()))))
    });

    group.finish();
}

criterion_group!(benches, bench_branch_and_bound);
criterion_main!(benches);
