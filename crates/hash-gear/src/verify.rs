//! Kani verification harnesses (A3 proof tier, model checking).
//!
//! The CDC contract — same content+state decides the same boundary,
//! the cut depends only on the trailing ≤ 64-byte window, and
//! consumption covers every byte exactly once — checked over
//! symbolic content, which the property suite only samples.
//!
//! Bounds note: content lengths and split positions are concrete
//! per harness. Symbolic lengths force kani's symex to unroll every
//! loop to the unwind cap (300, sized for the concrete 256-entry
//! table generation) with a 256-way symbolic table read per
//! iteration — that stalls past 8 min; concrete lengths let each
//! loop stop at its real trip count. Bytes and the boundary `mask`
//! stay fully symbolic, so every harness is exhaustive over all
//! `2^(8·len)` byte assignments (and all mask bits) at its shape.
//! Solving still exceeded CaDiCaL's patience (barrel-shifted mux
//! sums over the 256-entry table), so every harness additionally
//! pins `#[kani::solver(z3)]` (z3 ≥ 5 in PATH). Boundary
//! *density* and chunk-interval statistics are probabilistic: they
//! stay at the measurement tier (tests + bench), never claimed
//! here. Run with `cargo kani` from the crate directory; results
//! are recorded in REQUIREMENTS.md.
//!
//! Properties:
//! - P1 boundary determinism: the same content pushed through the
//!   same table state yields the same fingerprint and the same
//!   `boundary(mask)` decision for a symbolic mask — across push
//!   surfaces and across a `reset`.
//! - P2 window purity: for content inside the window the
//!   incremental fingerprint equals the oracle's direct window
//!   recompute — the cut is a pure function of (window, table), not
//!   of push history (verified at 8 bytes; larger lengths need the
//!   solver budget P3 avoids — see REQUIREMENTS.md).
//! - P3 prefix washout (counterfactual): two different prefixes
//!   before the same 64-byte symbolic window must reach identical
//!   fingerprints and cut decisions — bytes shifted out of the `u64`
//!   cannot move a boundary (the claim CDC correctness rests on).
//! - P4 monotone consumption: split `push_slice` calls consume every
//!   byte exactly once — the fingerprint equals a one-shot push of
//!   the whole buffer and cut decisions agree. (No scan iterator is
//!   exposed; `push_slice` + `pushed()` is the consumption surface.)
#![allow(dead_code)] // proof-tier file: compiled only under cfg(kani)

use crate::oracle::naive_window_fp;
use crate::{GearHash, GearTable};

/// P1: two independent hashers fed the same 24 symbolic bytes
/// through different surfaces (`push_slice` vs per-byte `push`)
/// reach the same fingerprint and decide the same cut under a
/// symbolic mask; a `reset` in between reproduces both.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(300)]
// slicing is bounded by the concrete len == buf.len()
#[allow(clippy::indexing_slicing)]
fn same_content_and_state_same_boundary() {
    let table = GearTable::default_table();
    let buf: [u8; 24] = kani::any();
    let mask: u64 = kani::any();

    let mut slice_push = GearHash::new();
    slice_push.push_slice(&table, &buf);
    let mut per_byte = GearHash::new();
    for &byte in &buf {
        per_byte.push(&table, byte);
    }
    assert_eq!(
        slice_push.fp(),
        per_byte.fp(),
        "push surfaces must agree on the fingerprint"
    );
    assert_eq!(
        slice_push.boundary(mask),
        per_byte.boundary(mask),
        "the same state must decide the same cut under the same mask"
    );

    slice_push.reset();
    assert_eq!(slice_push.fp(), 0, "reset must clear the fingerprint");
    assert_eq!(slice_push.pushed(), 0, "reset must clear the count");
    slice_push.push_slice(&table, &buf);
    assert_eq!(
        slice_push.fp(),
        per_byte.fp(),
        "a reset must reproduce a fresh push's state"
    );
    assert_eq!(
        slice_push.boundary(mask),
        per_byte.boundary(mask),
        "a reset must reproduce the cut decision"
    );
}

/// P2: for 8 symbolic bytes (inside the 64-byte window) the
/// incremental fingerprint equals the forever-oracle's direct window
/// recompute — the cut is a pure function of (window, table), under
/// a symbolic mask. (At 16 bytes this two-sided sum-structure
/// equality already exceeds the solver budget — see
/// REQUIREMENTS.md; larger lengths are covered by the
/// prefix-independence harness below, which needs no oracle.)
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(300)]
// slicing is bounded by the concrete len == buf.len()
#[allow(clippy::indexing_slicing)]
fn fingerprint_is_the_window_recompute() {
    let table = GearTable::default_table();
    let buf: [u8; 8] = kani::any();
    let mut g = GearHash::new();
    g.push_slice(&table, &buf);
    let recomputed = naive_window_fp(&buf, table.table());
    assert_eq!(
        g.fp(),
        recomputed,
        "the incremental fingerprint must equal the direct window recompute"
    );
    let mask: u64 = kani::any();
    assert_eq!(
        g.boundary(mask),
        recomputed & mask == 0,
        "the cut decision must follow from the window fingerprint"
    );
}

/// P3: prefix washout, as a counterfactual — two hashers push
/// *different* symbolic 8-byte prefixes and then the same symbolic
/// 64-byte window: fingerprints and cut decisions (under a symbolic
/// mask) must come out identical, i.e. bytes shifted out of the
/// `u64` cannot move a boundary. This is the CDC cut-point property:
/// the boundary is a pure function of the trailing 64-byte window.
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(300)]
// arrays are concrete 8-byte prefixes and a concrete 64-byte window
#[allow(clippy::indexing_slicing)]
fn bytes_older_than_the_window_cannot_move_the_cut() {
    let table = GearTable::default_table();
    let stale_a: [u8; 8] = kani::any();
    let stale_b: [u8; 8] = kani::any();
    let window: [u8; 64] = kani::any();
    let mut a = GearHash::new();
    a.push_slice(&table, &stale_a);
    a.push_slice(&table, &window);
    let mut b = GearHash::new();
    b.push_slice(&table, &stale_b);
    b.push_slice(&table, &window);
    assert_eq!(
        a.fp(),
        b.fp(),
        "different prefixes before the same window must reach the same fingerprint"
    );
    let mask: u64 = kani::any();
    assert_eq!(
        a.boundary(mask),
        b.boundary(mask),
        "the cut decision must depend only on the window"
    );
}

/// P4: monotone consumption — three `push_slice` calls split at
/// concrete boundaries (an empty middle slice included) reach the
/// same fingerprint as a one-shot push of the whole 20-byte symbolic
/// buffer and decide the same cut under a symbolic mask: no skips,
/// no double-reads, no reordering. (No scan iterator is exposed;
/// `push_slice` + `pushed()` is the consumption surface.)
#[kani::proof]
#[kani::solver(z3)]
#[kani::unwind(300)]
// slicing is bounded by the concrete boundaries ≤ buf.len()
#[allow(clippy::indexing_slicing)]
fn split_pushes_consume_every_byte_exactly_once() {
    let table = GearTable::default_table();
    let buf: [u8; 20] = kani::any();

    let mut split = GearHash::new();
    split.push_slice(&table, &buf[..5]);
    split.push_slice(&table, &buf[5..5]); // the empty no-op slice
    split.push_slice(&table, &buf[5..11]);
    split.push_slice(&table, &buf[11..20]);
    assert_eq!(
        split.pushed(),
        20,
        "the consumption ledger must count every byte exactly once"
    );
    let mut whole = GearHash::new();
    whole.push_slice(&table, &buf);
    assert_eq!(
        split.fp(),
        whole.fp(),
        "split pushes must consume exactly what one push consumes"
    );
    let mask: u64 = kani::any();
    assert_eq!(
        split.boundary(mask),
        whole.boundary(mask),
        "split pushes must yield the same cut decision"
    );
}
