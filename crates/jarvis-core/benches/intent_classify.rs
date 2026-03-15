//! Benchmarks for the intent classification cosine-similarity hot loop.
//!
//! The embedding model is NOT loaded here — we benchmark the pure arithmetic
//! that runs on every recognised phrase in the Fast Path.
//!
//! Model dimension: 384 (all-MiniLM-L6-v2).
//! Realistic intent counts: 20–100 commands.
//!
//! Target: < 50 µs for 100 intents at 384 dims (negligible vs 250 ms Fast Path budget).

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

/// Normalise a vector in-place (L2 norm).
fn normalize(v: &mut [f32]) {
    let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

/// Cosine similarity between a normalised query and a set of normalised intent vectors.
/// Returns (best_intent_index, best_score).
fn cosine_sim_search(query: &[f32], intents: &[Vec<f32>]) -> (usize, f64) {
    let mut best_idx = 0;
    let mut best_score: f64 = -1.0;

    for (i, intent) in intents.iter().enumerate() {
        let score: f64 = query
            .iter()
            .zip(intent.iter())
            .map(|(a, b)| (*a as f64) * (*b as f64))
            .sum();

        if score > best_score {
            best_score = score;
            best_idx = i;
        }
    }

    (best_idx, best_score)
}

/// Build deterministic test vectors that approximate real embedding distributions.
fn make_query(dim: usize, seed: usize) -> Vec<f32> {
    let mut v: Vec<f32> = (0..dim)
        .map(|i| ((i + seed) as f32 * 0.017_453_3).sin())
        .collect();
    normalize(&mut v);
    v
}

fn make_intents(n: usize, dim: usize) -> Vec<Vec<f32>> {
    (0..n)
        .map(|j| {
            let mut v: Vec<f32> = (0..dim)
                .map(|i| ((i * 3 + j * 7) as f32 * 0.017_453_3).cos())
                .collect();
            normalize(&mut v);
            v
        })
        .collect()
}

fn bench_cosine_sim(c: &mut Criterion) {
    let dim = 384; // all-MiniLM-L6-v2 output dimension
    let query = make_query(dim, 42);

    let mut group = c.benchmark_group("cosine_sim_384d");

    for n_intents in [20usize, 50, 100] {
        let intents = make_intents(n_intents, dim);
        group.bench_with_input(
            BenchmarkId::new("intents", n_intents),
            &(query.clone(), intents),
            |b, (q, ints)| {
                b.iter(|| cosine_sim_search(q, ints));
            },
        );
    }

    group.finish();
}

/// Benchmark normalize() itself — called once per query per Fast Path invocation.
fn bench_normalize(c: &mut Criterion) {
    let dim = 384;
    c.bench_function("normalize_384d", |b| {
        b.iter_with_setup(
            || make_query(dim, 1), // fresh unnormalized-ish vec each iter
            |mut v| normalize(&mut v),
        );
    });
}

criterion_group!(benches, bench_cosine_sim, bench_normalize);
criterion_main!(benches);
