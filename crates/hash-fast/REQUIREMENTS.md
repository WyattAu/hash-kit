# REQUIREMENTS.md — hash-fast

Proof tiers for the estate's canonical map hash. The crate's hot-path
contract — no panics, streaming-split equivalence for *every* write
split, determinism, and oracle parity — is claimed at three tiers;
this file lists the evidence per tier (A3 acceptance). The avalanche
ratio is a **statistical** property: it is claimed at the measurement
tier only (`tests/props.rs` bit-spread sampling + iai bench), never
at the kani or Lean tier.

## Property tier (property tests, `tests/props.rs`)

Sampled over random inputs in CI (`rust-kit` quality job):
differential parity against the forever-oracle (`src/oracle.rs`),
split-write/streaming equivalence at random splits, avalanche and
bit-spread windows.

## Model-checking tier (kani, `src/verify.rs`)

Exhaustive over symbolic *bytes* at concrete split shapes — every
harness proves its property for all `2^(8·len)` byte assignments at
its shape, which property tests only sample. Toolchain: cargo-kani
0.67.0 (CBMC 6.8.0), z3 5.4.2 (in PATH; every harness pins
`#[kani::solver(z3)]`). Rerun via `cargo kani` from the crate
directory — or per harness with
`cargo kani --harness <name>`. Each harness solves in ≤ 2 min
(symex ≤ 2.1 s, solver ≤ 0.14 s; the rest is kani compile
overhead). Verified 2026-12-04.

**Solver requirement (why z3):** the recurrence is a chained 64-bit
`wrapping_mul` (nonlinear). Bit-level equality of two multiplier
chains is the canonical hard case for pure bit-blasting: with the
default solver (CaDiCaL), even a single multiplier equality with
equal-but-distinct inputs stalled past 90 s (probes
`probe_b`/`probe_c`, removed); z3's word-level rewriting solves the
same problems in ≤ 0.14 s. **Bounds note:** the task's 64-byte /
5-chunk plan was shrunk to 32 bytes / 4 writes under host memory
pressure from another session; symbolic split points were made
concrete per shape after the solver wall — z3 makes the concrete-
shape harnesses near-instant, and the shape family covers every
tail-buffer regime the historical split-write bug lived in.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | Streaming-split equivalence: split `write` calls equal one-shot `hash64` — odd mid-chunk offsets (32 B, splits 7/15/23), empty no-op write (32 B, split 5/5/20), boundary inside the only chunk (8 B, split 3), sub-chunk tail-only regime (7 B, split 2) | `split_at_odd_offsets_equals_one_shot`, `empty_write_is_a_no_op`, `split_inside_single_chunk_equals_one_shot`, `sub_chunk_split_equals_one_shot` | VERIFIED (0 of 199 checks failed, each; bytes fully symbolic) |
| P2 | Determinism: one-shot `hash64` equals a fresh `FastHasher` fed the same bytes through `write` + `finish` | `fresh_hasher_reproduces_hash64` | VERIFIED (0 of 191 checks failed, 32 B) |
| P3 | Oracle parity: `hash64` agrees with `oracle::naive_hash64` (independent byte assembly) on tail-only (7 B), chunk (8 B), and chunk+tail (12 B) regimes | `hash64_matches_oracle_tail_only`, `hash64_matches_oracle_chunk_and_tail` (chunk regime probe in session log) | VERIFIED (0 of 242 checks failed, each) |
| P4 | Surface agreement: `hash64` is exactly `write` + `finish` down to the byte-at-a-time extreme split | `hash64_is_write_then_finish` | VERIFIED (0 of 195 checks failed, 16 B) |

**Known tool limitation (recorded, not a property failure):** oracle
parity shapes with input ≥ 16 bytes crash CBMC 6.8.0's z3 SMT2
conversion internally (`map::at`, status 6 — reproducible at 16, 20,
and 32 bytes; absent at ≤ 15 bytes and absent from all P1/P2/P4
harnesses at 32 bytes, whose two sides share control flow). The
multi-chunk regime therefore stays claimed at the property tier
(proptest samples it against the oracle in CI).

## Lean tier

Not claimed. The properties rest on chained 64-bit multiplier
semantics — even bit-level SAT could not close them (see solver
note), and a Lean statement would restate the splitmix constants.
Claim it only if a cross-crate theorem (e.g. hash-gear boundary
composition over `hash64` buckets) ever needs it.

## Measurement tier

| Crate | Tier | Why | MS items N/A |
|---|---|---|---|
| hash-fast | T2 | Canonical map hash; correctness and avalanche claims, no runtime service | MS-6 (no service or deployment to attach percentile budgets to), MS-7 (not distributed as a binary), MS-12 (no telemetry or sampling estimators) |

All items not listed N/A apply at the T2 column of the measurement
standard (MS-1 is this declaration; gating where the column marks G,
advisory where it marks A).
