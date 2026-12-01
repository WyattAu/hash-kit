//! Deterministic counter benchmarks (ADR-0022).
#![allow(missing_docs)]
#![allow(clippy::indexing_slicing)] // fixture slicing is bound (4096 >= 64)

use hash_fast::hash64;
use iai_callgrind::{black_box, library_benchmark, library_benchmark_group, main};

/// 4096-byte hostile-style buffer, built by iterator chain: no RNG.
fn buffer() -> Vec<u8> {
    #[allow(clippy::cast_possible_truncation)] // (i * 7) % 256 is the fixture
    (0..4096u32).map(|i| (i * 7) as u8).collect()
}

#[library_benchmark]
#[benches::fixed(buffer())]
fn bench_hash64_4k(buf: Vec<u8>) -> u64 {
    hash64(black_box(&buf))
}

#[library_benchmark]
#[benches::fixed(buffer())]
fn bench_hash64_64b(buf: Vec<u8>) -> u64 {
    hash64(black_box(&buf[..64]))
}

library_benchmark_group!(
    name = bench_hash_fast;
    benchmarks = bench_hash64_4k, bench_hash64_64b
);
main!(library_benchmark_groups = bench_hash_fast);
