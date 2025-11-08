use criterion::{black_box, criterion_group, criterion_main, Criterion};
use hyperliquid_arbitraj::market::Edge;

fn bench_edge_calculation(c: &mut Criterion) {
    c.bench_function("edge_calc_100bps_spread", |b| {
        b.iter(|| {
            let perp = black_box(100.5);
            let spot = black_box(100.0);
            Edge::new(perp, spot, black_box(1000))
        })
    });

    c.bench_function("edge_calc_500bps_spread", |b| {
        b.iter(|| {
            let perp = black_box(105.0);
            let spot = black_box(100.0);
            Edge::new(perp, spot, black_box(1000))
        })
    });
}

criterion_group!(benches, bench_edge_calculation);
criterion_main!(benches);
