use aoc::utils::disjointset::DisjointSet;
use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_comparisons(c: &mut Criterion) {
    let mut group = c.benchmark_group("DSU Unions");
    let iterations = 1000;

    group.bench_function("Raw DisjointSet (usize)", |b| {
        b.iter_batched(
            || DisjointSet::new(iterations),
            |mut dsu| {
                for i in 0..iterations - 1 {
                    dsu.union(black_box(i), black_box(i + 1));
                }
                dsu.find(black_box(0))
            },
            BatchSize::SmallInput,
        )
    });

    group.finish();
}

fn bench_path_compression(c: &mut Criterion) {
    let size = 100_000;
    let mut dsu = DisjointSet::new(size);
    // Create one massive chain
    for i in 0..size - 1 {
        dsu.union(i, i + 1);
    }

    c.bench_function("DSU Path Compression (Deep Tree)", |b| {
        // We use a separate find for each iteration to see the
        // transition from O(N) to O(alpha(N))
        b.iter(|| black_box(dsu.find(black_box(0))))
    });
}

criterion_group!(benches, bench_comparisons, bench_path_compression);
criterion_main!(benches);
