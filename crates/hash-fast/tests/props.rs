//! Differential and statistical properties: oracle agreement,
//! streaming split-write equivalence, avalanche spread, determinism.

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Fixture slicing/casts are bound by construction (lens and starts are
// provably in range); the crate lints stay strict on the lib target.
#![allow(clippy::indexing_slicing, clippy::cast_possible_truncation)]

use core::hash::Hasher;
use hash_fast::oracle::{naive_hash64, naive_stream_hash};
use hash_fast::{hash64, FastHasher};

fn rng_bytes(seed: u64, len: usize) -> Vec<u8> {
    // xorshift64*: deterministic, no RNG dependency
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

/// Optimized hash agrees with the byte-assembly oracle across lengths
/// 0..=64, including the empty slice and the tail-only cases.
#[test]
fn matches_oracle_across_lengths() {
    let buf = rng_bytes(0xDA7A, 64);
    for len in 0..=64usize {
        let slice = &buf[..len];
        assert_eq!(
            hash64(slice),
            naive_hash64(slice),
            "oracle agreement at len {len}"
        );
    }
}

/// Streaming split-write equivalence: `write(a); write(b)` equals one
/// `write(a ++ b)`, for every split point of a random buffer. This is
/// the correctness property of a `Hasher` (callers hash fields
/// piecewise).
#[test]
fn split_write_equivalence() {
    let buf = rng_bytes(0x5757, 48);
    for split in 0..=48usize {
        let mut h = FastHasher::new();
        h.write(&buf[..split]);
        h.write(&buf[split..]);
        let streamed = h.finish();

        let joined = naive_stream_hash(&buf[..split], &buf[split..]);
        assert_eq!(streamed, joined, "streamed == joined at split {split}");
        assert_eq!(streamed, hash64(&buf), "streamed == one-shot at {split}");
    }
}

/// Determinism: same input, same hash, across hasher instances.
#[test]
fn deterministic_across_instances() {
    let buf = rng_bytes(0xBEEF, 32);
    let a = {
        let mut h = FastHasher::new();
        h.write(&buf);
        h.finish()
    };
    let b = hash64(&buf);
    assert_eq!(a, b);
}

/// Avalanche: flipping any single input bit flips roughly half the
/// output bits. Statistical window [40%, 60%] over 64 output bits
/// (random hash families wander; the multiply-xor family centers ~50%).
#[test]
fn avalanche_spread() {
    let base = rng_bytes(0xA7A7, 16);
    let base_hash = hash64(&base);
    let mut total_flips = 0usize;
    for byte_idx in 0..16usize {
        for bit in 0..8u32 {
            let mut flipped = base.clone();
            flipped[byte_idx] ^= 1 << bit;
            let out = hash64(&flipped) ^ base_hash;
            total_flips += out.count_ones() as usize;
        }
    }
    let cases: u32 = 16 * 8;
    #[allow(
        clippy::cast_precision_loss,      // statistical tolerance is 20%
        clippy::cast_possible_truncation, // total_flips <= 8192 fits u32
        clippy::cast_sign_loss            // flip count is non-negative
    )]
    let ratio = total_flips as f64 / f64::from(cases * 64);
    assert!(
        (0.40..=0.60).contains(&ratio),
        "avalanche ratio {ratio} outside [0.40, 0.60]"
    );
}

/// Distinct inputs hash distinctly (sampled): the map-key contract.
#[test]
fn distinct_inputs_distinct_hashes() {
    let buf = rng_bytes(0xD1FF, 24);
    let mut seen = std::collections::HashSet::new();
    for start in 0..8usize {
        let h = hash64(&buf[start..start + 16]);
        assert!(seen.insert(h), "collision at offset {start}");
    }
}
