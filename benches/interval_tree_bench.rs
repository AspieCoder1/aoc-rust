use aoc::utils::interval_tree::{Interval, IntervalTree};
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn sample_intervals(n: i64) -> Vec<Interval<i64>> {
    (0..n).map(|i| Interval::new(i * 2, i * 2 + 10)).collect()
}

fn bench_insert(c: &mut Criterion) {
    let mut group = c.benchmark_group("IntervalTree Insert");

    for &size in &[100_i64, 1_000_i64] {
        let intervals = sample_intervals(size);

        group.bench_function(format!("insert_{size}"), |b| {
            b.iter_batched(
                IntervalTree::new,
                |mut tree| {
                    for iv in &intervals {
                        tree.insert(black_box(iv.low), black_box(iv.high));
                    }
                    tree
                },
                BatchSize::SmallInput,
            )
        });
    }

    group.finish();
}

fn bench_query(c: &mut Criterion) {
    let size = 1_000_i64;
    let tree: IntervalTree<i64> = sample_intervals(size).into_iter().collect();
    let mid = size; // somewhere in the middle of the inserted range

    let mut group = c.benchmark_group("IntervalTree Query");

    group.bench_function("find_at_point", |b| {
        b.iter(|| black_box(tree.find_at_point(black_box(mid))))
    });

    group.bench_function("find_all_overlapping", |b| {
        b.iter(|| black_box(tree.find_all_overlapping(black_box(Interval::new(mid, mid + 20)))))
    });

    group.finish();
}

criterion_group!(benches, bench_insert, bench_query);
criterion_main!(benches);
