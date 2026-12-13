//! Deterministic counter benchmarks (ADR-0022).
//!
//! Baseline (2026-12-13, iai-callgrind 0.16.1): gear 4KiB = 36236 Ir,
//! table gen = 3109 Ir. Soft gate: +10% Ir is a regression to review.
#![allow(missing_docs)]
#![allow(clippy::cast_possible_truncation)] // fixture bytes are (i*13) % 256

use std::hint::black_box;

use hash_gear::{GearHash, GearTable};
use iai_callgrind::{library_benchmark, library_benchmark_group, main};

fn stream() -> Vec<u8> {
    (0..4096u32).map(|i| (i * 13) as u8).collect()
}

#[library_benchmark]
#[benches::multiple(stream())]
fn bench_gear_4k(buf: Vec<u8>) -> u64 {
    let table = GearTable::default_table();
    let mut g = GearHash::new();
    for &b in &buf {
        g.push(black_box(&table), b);
    }
    g.fp()
}

#[library_benchmark]
fn bench_table_gen() -> u64 {
    let t = GearTable::seeded(black_box(0x9E37_79B9_7F4A_7C15));
    t.table()[0] ^ t.table()[255]
}

library_benchmark_group!(
    name = bench_hash_roll;
    benchmarks = bench_gear_4k, bench_table_gen
);
main!(library_benchmark_groups = bench_hash_roll);
