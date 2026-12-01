# AGENTS.md

The estate's hashing kit: non-cryptographic hashes for maps, dedup
tables, and CDC chunk boundaries.

## The contract
- **Non-cryptographic only.** These hashes have no collision-resistance
  claims; anything security-adjacent uses a keyed MAC (tokenkit/salting
  domain), never this kit.
- L0 leaf: zero estate dependencies. no_std, tier-A lints, no unsafe.
- Every crate ships src/oracle.rs (an independent formulation of the
  hash), proptest differential tests (including streaming/split-write
  equivalence), avalanche/bit-spread properties, and an iai bench.
- A hash whose bit-spread fails the avalanche window does not merge.
