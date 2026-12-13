//! Deterministic counter benchmarks (ADR-0022).
//!
//! Baseline (2026-12-13, iai-callgrind 0.16.1): hash64 1KiB = 13217 Ir,
//! 4KiB = 52385 Ir, 64B = 977 Ir. Soft gate: +10% Ir is a regression to review.
#![allow(missing_docs)]
#![allow(clippy::indexing_slicing)] // fixture slicing is bound (4096 >= 64)

use std::hint::black_box;

use hash_fast::hash64;
use iai_callgrind::{library_benchmark, library_benchmark_group, main};

/// 4096-byte hostile-style buffer, built by iterator chain: no RNG.
fn buffer() -> Vec<u8> {
    #[allow(clippy::cast_possible_truncation)] // (i * 7) % 256 is the fixture
    (0..4096u32).map(|i| (i * 7) as u8).collect()
}

#[library_benchmark]
#[benches::multiple(buffer())]
fn bench_hash64_1k(buf: Vec<u8>) -> u64 {
    hash64(black_box(&buf[..1024]))
}

#[library_benchmark]
#[benches::multiple(buffer())]
fn bench_hash64_4k(buf: Vec<u8>) -> u64 {
    hash64(black_box(&buf))
}

#[library_benchmark]
#[benches::multiple(buffer())]
fn bench_hash64_64b(buf: Vec<u8>) -> u64 {
    hash64(black_box(&buf[..64]))
}

library_benchmark_group!(
    name = bench_hash_fast;
    benchmarks = bench_hash64_1k, bench_hash64_4k, bench_hash64_64b
);
main!(library_benchmark_groups = bench_hash_fast);
