use aoc::utils::grid::Grid;
use aoc::utils::point::Point;
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn bench_grid_ops(c: &mut Criterion) {
    // Setup a 100x100 grid for a realistic AoC workload
    let size = 100;
    let grid = Grid::new('.', size, size);
    let center = Point::new(50, 50);

    let mut group = c.benchmark_group("Grid Access");

    // Test indexing speed (crucial for BFS/DFS)
    group.bench_function("indexing", |b| {
        b.iter(|| {
            let val = grid[black_box(center)];
            black_box(val);
        })
    });

    // Test neighbour generation
    group.bench_function("cardinal_neighbours", |b| {
        b.iter(|| {
            for p in grid.cardinal_neighbours(black_box(center)) {
                black_box(p);
            }
        })
    });
    group.finish();

    let mut trans_group = c.benchmark_group("Grid Transformations");

    // Test memory-heavy operations
    trans_group.bench_function("rotate_right_100x100", |b| {
        b.iter(|| {
            black_box(grid.rotate_right());
        })
    });

    trans_group.bench_function("expand_100x100", |b| {
        b.iter(|| {
            black_box(grid.expand('#'));
        })
    });

    trans_group.finish();

    let mut search_group = c.benchmark_group("Grid Search");

    search_group.bench_function("bfs_100x100", |b| {
        b.iter(|| {
            black_box(grid.bfs(black_box(center), |_, &c| c != '#'));
        })
    });

    search_group.finish();
}

criterion_group!(benches, bench_grid_ops);
criterion_main!(benches);
