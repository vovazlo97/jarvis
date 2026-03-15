//! Benchmarks for `commands::commands_hash` — SHA-256 over the command catalogue.
//!
//! The hash is recomputed on every hot-reload to decide whether embedding re-training
//! is needed. It must be fast enough not to delay the reload UX.
//!
//! Target: < 1 ms for 100 commands.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use jarvis_core::commands::JCommand;
use jarvis_core::commands::{self, JCommandsList};
use std::{collections::HashMap, path::PathBuf};

fn make_command(id: &str, n_phrases: usize) -> JCommand {
    let phrases: Vec<String> = (0..n_phrases)
        .map(|i| format!("phrase {} for command {}", i, id))
        .collect();

    let mut phrase_map = HashMap::new();
    phrase_map.insert("en".to_string(), phrases);

    JCommand::new_script_ref(id.to_string(), phrase_map, HashMap::new())
}

fn make_commands_list(n_commands: usize, phrases_per_cmd: usize) -> Vec<JCommandsList> {
    let commands: Vec<JCommand> = (0..n_commands)
        .map(|i| make_command(&format!("cmd_{:04}", i), phrases_per_cmd))
        .collect();

    vec![JCommandsList {
        path: PathBuf::from("bench_pack"),
        commands,
    }]
}

fn bench_commands_hash(c: &mut Criterion) {
    let mut group = c.benchmark_group("commands_hash");

    for n in [10usize, 50, 100] {
        let list = make_commands_list(n, 5);
        group.bench_with_input(BenchmarkId::from_parameter(n), &list, |b, cmds| {
            b.iter(|| commands::commands_hash(cmds));
        });
    }

    group.finish();
}

criterion_group!(benches, bench_commands_hash);
criterion_main!(benches);
