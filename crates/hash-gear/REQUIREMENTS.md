# REQUIREMENTS.md — hash-gear

Proof tiers for the Gear rolling-window fingerprint and its CDC
chunk boundaries. The contract — same content+state decides the same
boundary, the cut depends only on the trailing 64-byte window, and
consumption covers every byte exactly once — is claimed at three
tiers; this file lists the evidence per tier (A3 acceptance).
Boundary *density* (`1 / (mask+1)`) and chunk-interval statistics
are **probabilistic**: claimed at the measurement tier only
(`tests/props.rs` + iai bench), never at the kani or Lean tier. The
table construction is deterministic by definition (pure function of
the seed); every harness below runs against the reference
`default_table()`.

## Property tier (property tests, `tests/props.rs`)

Sampled over random inputs in CI (`rust-kit` quality job):
differential parity of the incremental fingerprint against the
direct-window oracle (`src/oracle.rs`) past many laps, boundary
density windows, locality statistics.

## Model-checking tier (kani, `src/verify.rs`)

Exhaustive over symbolic *bytes* (and a symbolic boundary `mask`) at
concrete content shapes. Toolchain: cargo-kani 0.67.0 (CBMC 6.8.0),
z3 5.4.2 (in PATH; every harness pins `#[kani::solver(z3)]`). Rerun
via `cargo kani` from the crate directory — or per harness with
`cargo kani --harness <name>`. Verified 2026-12-04.

**Bounds notes (measured, recorded honestly):**
- Content lengths and split positions are concrete per harness.
  Symbolic lengths force kani's symex to unroll every loop to the
  unwind cap (300, sized for the concrete 256-entry table
  generation) with a 256-way symbolic table read per iteration —
  that stalls past 8 min; concrete lengths let each loop stop at its
  real trip count.
- The default solver (CaDiCaL) clears symex but stalls in solving on
  the barrel-shifted mux sums over the 256-entry table; z3 solves
  every harness except P2's two-sided sum-structure equality
  instantly, and P2 in ≈ 3 min of solving.
- P2 (oracle parity) at 16 bytes and the oracle-based 72-push
  washout variant exceed the solver budget (> 480 s) and were
  replaced: the counterfactual P3 below carries the washout claim
  without the oracle in the formula.

| ID | Property | Harness | Result |
|---|---|---|---|
| P1 | Boundary determinism: same content + state → same fingerprint and same `boundary(mask)` decision (symbolic mask), across push surfaces (`push_slice` vs per-byte `push`) and across `reset` | `same_content_and_state_same_boundary` | VERIFIED (0 of 274 checks failed; 24 B, solver 7.9 s) |
| P2 | Window purity: incremental fingerprint equals the oracle's direct window recompute; the cut follows from (window, table) alone | `fingerprint_is_the_window_recompute` | VERIFIED (0 of 256 checks failed; 8 B, solver 185 s) |
| P3 | Prefix washout (counterfactual): two different symbolic prefixes before the same 64-byte symbolic window reach identical fingerprints and cut decisions — bytes shifted out of the `u64` cannot move a boundary | `bytes_older_than_the_window_cannot_move_the_cut` | VERIFIED (0 of 200 checks failed; 8-byte prefixes + 64-byte window, solver 0.6 s) |
| P4 | Monotone consumption: split `push_slice` calls (empty slice included) reach the same fingerprint and cut decision as a one-shot push of the whole buffer, with `pushed` counting every byte exactly once — no skips, no double-reads, no reordering | `split_pushes_consume_every_byte_exactly_once` | VERIFIED (0 of 226 checks failed; 20 B, solver 0.7 s) |

Scope note: the API exposes no scan iterator, so the
monotone-consumption property is verified over the `push_slice`
consumption surface with the `pushed()` ledger as the offset tracker.

## Lean tier

Not claimed. The verified properties are linear shift/add identities
over a concrete table that z3 discharges in seconds; a Lean statement
would restate the Gear recurrence `fp' = (fp << 1) + table[byte]`.
Claim it only if a cross-crate theorem (e.g. chunk-boundary
composition with `hash-fast` bucketing downstream) ever needs it.

## Measurement tier

| Crate | Tier | Why | MS items N/A |
|---|---|---|---|
| hash-gear | T2 | Rolling fingerprint for content-defined chunking; parser-side math | MS-6 (no service or deployment to attach percentile budgets to), MS-7 (not distributed as a binary), MS-12 (no telemetry or sampling estimators) |

All items not listed N/A apply at the T2 column of the measurement
standard (MS-1 is this declaration; gating where the column marks G,
advisory where it marks A).
