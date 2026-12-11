//! Allocation budget for the hashing hot path (measurement standard MS-4,
//! audit 2026-12-09 wave 2): a 1KB buffer is built and hashed inside the
//! measured window; the committed `alloc_budget.budget` is the ceiling.
//!
//! alloc-kit carries the counting allocator's unsafe impl; this test
//! installs it with no unsafe code of its own (the workspace forbids it).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use hash_fast::hash64;

#[global_allocator]
static TRACKING: alloc_kit::Tracking = alloc_kit::Tracking;

#[test]
fn alloc_budget() {
    alloc_kit::reset();

    // measured window: 1KB input buffer + the hash
    let buf = vec![0xA5_u8; 1024];
    let h = hash64(&buf);
    std::hint::black_box(h);

    let snap = alloc_kit::snapshot();
    let path = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/alloc_budget.budget"
    ));
    let budgets = alloc_kit::load_budget_file(path).expect("budget file loads");
    let (name, budget) = budgets
        .iter()
        .find(|(n, _)| n == "hash-fast-1k")
        .expect("hash-fast-1k entry");
    budget
        .check(name, snap)
        .unwrap_or_else(|v| panic!("{v}; snapshot {snap:?}"));
}
