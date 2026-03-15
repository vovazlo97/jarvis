//! Benchmarks for the Command Registry — the central read-heavy store used in Fast Path.
//!
//! Fast Path reads the registry on every recognised phrase, so read latency is critical.
//! Target: `registry_read_guard` < 1 µs (parking_lot RwLock).

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use jarvis_core::{command_registry, commands::JCommandsList};
use std::path::PathBuf;

fn make_pack(id: &str) -> JCommandsList {
    JCommandsList {
        path: PathBuf::from(id),
        commands: vec![],
    }
}

fn make_packs(n: usize) -> Vec<JCommandsList> {
    (0..n)
        .map(|i| make_pack(&format!("bench_pack_{}", i)))
        .collect()
}

/// Measure atomic write-replacement of the registry.
fn bench_load(c: &mut Criterion) {
    let mut group = c.benchmark_group("registry_load");

    for n in [1usize, 10, 100] {
        let packs = make_packs(n);
        group.bench_with_input(BenchmarkId::from_parameter(n), &packs, |b, packs| {
            b.iter(|| {
                command_registry::load(packs.clone());
            });
        });
    }

    group.finish();
}

/// Measure acquiring a shared read guard — the hot path operation.
fn bench_read_guard(c: &mut Criterion) {
    command_registry::load(make_packs(50));
    c.bench_function("registry_read_guard", |b| {
        b.iter(|| {
            let guard = command_registry::read();
            let _len = guard.len(); // prevent dead-code elimination
        });
    });
}

/// Measure cloning a full snapshot — used for background tasks.
fn bench_get_snapshot(c: &mut Criterion) {
    command_registry::load(make_packs(50));
    c.bench_function("registry_get_snapshot_50packs", |b| {
        b.iter(|| {
            command_registry::get_snapshot();
        });
    });
}

/// Measure `is_loaded` — cheap boolean check done at startup.
fn bench_is_loaded(c: &mut Criterion) {
    command_registry::load(make_packs(1));
    c.bench_function("registry_is_loaded", |b| {
        b.iter(|| {
            command_registry::is_loaded();
        });
    });
}

criterion_group!(
    benches,
    bench_load,
    bench_read_guard,
    bench_get_snapshot,
    bench_is_loaded
);
criterion_main!(benches);
