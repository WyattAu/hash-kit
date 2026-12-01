//! Differential and statistical properties: incremental vs direct
//! window recompute, 64-byte locality, boundary determinism, and the
//! window-locality property that makes Gear usable for CDC.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Fixture slicing/casts are bound by construction (lens and starts are
// provably in range); the crate lints stay strict on the lib target.
#![allow(clippy::indexing_slicing, clippy::cast_possible_truncation)]

use hash_roll::oracle::naive_window_fp;
use hash_roll::{GearHash, GearTable, DEFAULT_SEED};

fn rng_bytes(seed: u64, len: usize) -> Vec<u8> {
    let mut s = seed | 1;

    (0..len)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 32) as u8
        })
        .collect()
}

/// The incremental fingerprint agrees with the direct-window recompute
/// for every suffix length of a random stream.
#[test]
fn incremental_matches_direct_window() {
    let table = GearTable::default_table();
    let stream = rng_bytes(0x6EA1, 200);
    for suffix_len in 1..=64usize {
        let mut g = GearHash::new();
        let start = stream.len() - suffix_len;
        g.push_slice(&table, &stream[start..]);
        assert_eq!(
            g.fp(),
            naive_window_fp(&stream[start..], table.table()),
            "suffix {suffix_len}"
        );
    }
}

/// Window locality: the fingerprint after >= 64 pushes depends only on
/// the trailing 64 bytes - pushing a 100-byte stream and pushing just
/// its last 64 bytes into fresh hashes produce identical fingerprints.
/// This is the property that makes chunk boundaries resynchronize.
#[test]
fn window_locality_beyond_64_bytes() {
    let table = GearTable::default_table();
    let stream = rng_bytes(0x10CA1, 300);
    let mut full = GearHash::new();
    full.push_slice(&table, &stream);

    let mut tail_only = GearHash::new();
    tail_only.push_slice(&table, &stream[stream.len() - 64..]);

    assert_eq!(
        full.fp(),
        tail_only.fp(),
        "64-byte window is the whole state"
    );
}

/// Boundary determinism: the same stream and mask give the same
/// boundary positions across instances; the default table is
/// deterministic across calls (documented seed).
#[test]
fn boundaries_are_deterministic() {
    let stream = rng_bytes(0xB0B, 512);
    let mask = (1u64 << 6) - 1; // 1/64 boundary density: ~8 in 512 bytes
    let positions_a: Vec<usize> = {
        let table = GearTable::default_table();
        let mut g = GearHash::new();
        (0..512usize)
            .filter(|i| {
                g.push(&table, stream[*i]);
                g.boundary(mask)
            })
            .collect()
    };
    let positions_b: Vec<usize> = {
        let table = GearTable::seeded(DEFAULT_SEED);
        let mut g = GearHash::new();
        (0..512usize)
            .filter(|i| {
                g.push(&table, stream[*i]);
                g.boundary(mask)
            })
            .collect()
    };
    assert_eq!(positions_a, positions_b, "deterministic boundaries");
    assert!(
        !positions_a.is_empty(),
        "512 bytes / 4096 mask: at least one boundary"
    );
}

/// Reset returns to the zero fingerprint (the CDC chunk-emission path).
#[test]
fn reset_returns_to_zero() {
    let table = GearTable::default_table();
    let stream = rng_bytes(0xE5E5, 70);
    let mut g = GearHash::new();
    g.push_slice(&table, &stream);
    assert_ne!(g.fp(), 0);
    g.reset();
    assert_eq!(g.fp(), 0);
    assert_eq!(g.pushed(), 0);
}

/// Distinct tables give distinct fingerprints (the seed is
/// load-bearing for the table construction).
#[test]
fn distinct_seeds_distinct_fingerprints() {
    let stream = rng_bytes(0x5EED, 100);
    let a = GearTable::seeded(1);
    let b = GearTable::seeded(2);
    let mut ga = GearHash::new();
    let mut gb = GearHash::new();
    ga.push_slice(&a, &stream);
    gb.push_slice(&b, &stream);
    assert_ne!(ga.fp(), gb.fp(), "distinct seeds must diverge");
}
