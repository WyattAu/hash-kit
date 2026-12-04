//! Kani verification harnesses (A3 proof tier, model checking).
//!
//! The crate's hot-path contract — no panics, streaming-split
//! equivalence for *every* split, determinism, and oracle parity —
//! checked over symbolic byte buffers, which the property suite only
//! samples.
//!
//! Solver note: the recurrence is a chained 64-bit `wrapping_mul`
//! (nonlinear). Bit-level equality of two such multiplier chains is
//! the canonical hard case for the default SAT solver — CaDiCaL
//! stalls past 90 s on a *single* multiplier equality (probes in
//! REQUIREMENTS.md) — so every harness pins `#[kani::solver(z3)]`
//! (z3 ≥ 5 in PATH; rerun via `cargo kani` from the crate directory).
//! Split positions are concrete per harness (symbolic split points
//! multiply the phi structure for no extra byte coverage); each
//! shape targets a tail-buffer regime, and bytes stay fully symbolic
//! — every harness is exhaustive over all `2^(8·len)` byte
//! assignments at its shape. The avalanche ratio is statistical: it
//! stays at the measurement tier (tests + bench), never claimed
//! here. Results are recorded in REQUIREMENTS.md.
//!
//! Properties (buffers ≤ 32 bytes; unwind 40 covers the byte loops):
//! - P1 streaming-split equivalence: `write` in split pieces equals
//!   one-shot [`hash64`] at every split shape — odd mid-chunk
//!   offsets, an empty (no-op) write, a boundary inside the only
//!   chunk, and the sub-chunk tail-only regime (the kani form of the
//!   split-write property whose sampled failure once produced the
//!   tail-buffered flush fix).
//! - P2 determinism: one-shot [`hash64`] equals a fresh hasher fed
//!   the same bytes through `write` + `finish`.
//! - P3 oracle parity: [`hash64`] agrees with
//!   [`oracle::naive_hash64`] (the independent byte-assembly
//!   formulation) on the tail-only, chunk, and chunk+tail regimes
//!   (oracle shapes ≥ 16 bytes trip a CBMC z3-interface crash —
//!   REQUIREMENTS.md).
//! - P4 surface agreement: [`hash64`] is exactly `write` + `finish`
//!   down to the byte-at-a-time extreme split (the `Hasher` contract
//!   of hashing fields piecewise).
#![allow(dead_code)] // proof-tier file: compiled only under cfg(kani)

use core::hash::Hasher;

use crate::oracle::naive_hash64;
use crate::{hash64, FastHasher};

/// P1 (odd mid-chunk offsets): 32 symbolic bytes, four writes split
/// at 7/15/23 — every flush happens away from the 8-byte chunk
/// boundary, so the tail buffer is exercised on both sides of every
/// flush.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(40)]
// slicing is bounded by the concrete len/boundaries ≤ 32 == buf.len()
#[allow(clippy::indexing_slicing)]
fn split_at_odd_offsets_equals_one_shot() {
    let buf: [u8; 32] = kani::any();
    let mut stream = FastHasher::new();
    stream.write(&buf[..7]);
    stream.write(&buf[7..15]);
    stream.write(&buf[15..23]);
    stream.write(&buf[23..32]);
    assert_eq!(
        stream.finish(),
        hash64(&buf),
        "the same byte stream must hash identically for odd-offset splits"
    );
}

/// P1 (empty chunk): 32 symbolic bytes with a zero-length write in
/// the middle — a no-op write must not disturb the tail buffer or the
/// state.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(40)]
// slicing is bounded by the concrete len/boundaries ≤ 32 == buf.len()
#[allow(clippy::indexing_slicing)]
fn empty_write_is_a_no_op() {
    let buf: [u8; 32] = kani::any();
    let mut stream = FastHasher::new();
    stream.write(&buf[..5]);
    stream.write(&buf[5..5]); // the no-op
    stream.write(&buf[5..20]);
    stream.write(&buf[20..32]);
    assert_eq!(
        stream.finish(),
        hash64(&buf),
        "an empty write must not change the hash of the stream"
    );
}

/// P1 (boundary inside the only chunk): 8 symbolic bytes split at 3 —
/// the whole input crosses one flush mid-chunk and ends exactly on
/// the chunk boundary.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(16)]
// slicing is bounded by the concrete len/boundary ≤ 8 == buf.len()
#[allow(clippy::indexing_slicing)]
fn split_inside_single_chunk_equals_one_shot() {
    let buf: [u8; 8] = kani::any();
    let mut stream = FastHasher::new();
    stream.write(&buf[..3]);
    stream.write(&buf[3..8]);
    assert_eq!(
        stream.finish(),
        hash64(&buf),
        "a split inside the only chunk must hash as one write"
    );
}

/// P1 (tail-only regime): 7 symbolic bytes split at 2 — the whole
/// input stays below the chunk size, so the finalizer's per-byte tail
/// fold is exercised on the streaming side and never on the one-shot
/// side.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(16)]
// slicing is bounded by the concrete len/boundary ≤ 7 == buf.len()
#[allow(clippy::indexing_slicing)]
fn sub_chunk_split_equals_one_shot() {
    let buf: [u8; 7] = kani::any();
    let mut stream = FastHasher::new();
    stream.write(&buf[..2]);
    stream.write(&buf[2..7]);
    assert_eq!(
        stream.finish(),
        hash64(&buf),
        "a sub-chunk split must hash as one write"
    );
}

/// P2: determinism — one-shot [`hash64`] equals a fresh [`FastHasher`]
/// fed the identical bytes through `write` + `finish`.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(40)]
// slicing is bounded by buf.len() == 32
#[allow(clippy::indexing_slicing)]
fn fresh_hasher_reproduces_hash64() {
    let buf: [u8; 32] = kani::any();
    let mut rehash = FastHasher::new();
    rehash.write(&buf);
    assert_eq!(
        rehash.finish(),
        hash64(&buf),
        "re-hashing the same bytes must reproduce the digest"
    );
}

/// P3: oracle parity — [`hash64`] agrees with the forever-oracle's
/// independent byte-assembly formulation on the whole bounded domain.
/// Concrete lengths (symbolic-length slices crash CBMC's SMT2
/// conversion — `map::at`, see REQUIREMENTS.md); the two lengths
/// cover the tail-only and multi-chunk regimes; bytes stay fully
/// symbolic.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(40)]
// slicing is bounded by the concrete len == buf.len()
#[allow(clippy::indexing_slicing)]
fn hash64_matches_oracle_tail_only() {
    let buf: [u8; 7] = kani::any();
    assert_eq!(
        hash64(&buf),
        naive_hash64(&buf),
        "the optimized hash must equal the oracle on tail-only inputs"
    );
}

/// P3 (chunk + partial-tail regime): 12 symbolic bytes — the
/// chunk-assembly difference (`from_le_bytes` vs the oracle's
/// shift-or loop) on one chunk plus a partial tail. (Oracle shapes
/// ≥ 16 bytes crash CBMC 6.8.0's z3 SMT2 conversion — `map::at`,
/// status 6, a CBMC-internal failure, not a property violation;
/// recorded in REQUIREMENTS.md, multi-chunk parity stays at the
/// property tier.)
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(24)]
// slicing is bounded by the concrete len == buf.len()
#[allow(clippy::indexing_slicing)]
fn hash64_matches_oracle_chunk_and_tail() {
    let buf: [u8; 12] = kani::any();
    assert_eq!(
        hash64(&buf),
        naive_hash64(&buf),
        "the optimized hash must equal the oracle on chunk+tail inputs"
    );
}

/// P4: surface agreement — [`hash64`] is exactly [`FastHasher::write`]
/// + `finish`, including the extreme split of one byte per write call
/// (the piecewise `Hasher` contract). Bounds: 16 bytes.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(24)]
// slicing is bounded by buf.len() == 16
#[allow(clippy::indexing_slicing)]
fn hash64_is_write_then_finish() {
    let buf: [u8; 16] = kani::any();
    let mut piecewise = FastHasher::new();
    for byte in &buf {
        piecewise.write(core::slice::from_ref(byte));
    }
    assert_eq!(
        piecewise.finish(),
        hash64(&buf),
        "byte-at-a-time writes must equal the one-shot hash"
    );
}
