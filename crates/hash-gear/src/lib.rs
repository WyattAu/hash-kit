//! Gear rolling-window fingerprint for content-defined chunking.
//!
//! The Gear construction (ATC'16 §Gear-based CDC): a 64-bit
//! fingerprint updated per byte as `fp' = (fp << 1) + table[byte]`.
//! The window is naturally bounded by `u64` overflow: a byte's
//! contribution shifts out after 64 pushes, so the fingerprint is a
//! pure function of the trailing 64 bytes (property-tested against a
//! direct window recompute - the independent oracle).
//!
//! Content-defined chunk boundaries derive from the fingerprint:
//! `boundary(mask)` is true when `(fp & mask) == 0`, giving the
//! expected-interval chunking CDC relies on.
//!
//! The table is generated from a caller-chosen seed through the
//! `FastCDC` reference construction (Knuth MMIX LCG + mixes), so a
//! consumer that needs bit-identical tables with an external
//! implementation passes the same seed - and the kit's default seed
//! is documented for the estate.
//!
//! Hot path contract: no panics, no allocation, no syscalls, `no_std`.
//! Table construction is O(256) at startup.

#![no_std]

/// The forever-oracle: a direct-window recompute formulation of the
/// fingerprint, independent of the incremental shift-in. Never
/// optimized, never deleted (kit AGENTS.md).
pub mod oracle;

/// The default table seed: the `FastCDC` reference's golden-ratio
/// start (`0x9E3779B97F4A7C15`). Consumers needing bit-identical
/// tables with the ATC'16 reference implementation pass this seed.
pub const DEFAULT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

/// A Gear table: 256 precomputed per-byte contributions.
#[derive(Debug, Clone)]
pub struct GearTable {
    table: [u64; 256],
}

impl GearTable {
    /// Generate a table from `seed` through the `FastCDC` reference
    /// construction (Knuth MMIX LCG, then two multiplies and two
    /// shifts per entry). Deterministic: same seed, same table.
    #[must_use]
    pub fn seeded(seed: u64) -> Self {
        let mut s = seed;
        let mut table = [0u64; 256];
        for slot in &mut table {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            s ^= s >> 17;
            s = s.wrapping_mul(0x2545_F491_4F6C_DD1D);
            s ^= s << 31;
            *slot = s;
        }
        Self { table }
    }

    /// The estate's default table (the `FastCDC` reference seed).
    #[must_use]
    pub fn default_table() -> Self {
        Self::seeded(DEFAULT_SEED)
    }

    /// The raw table (for consumers embedding it in const storage).
    #[must_use]
    pub const fn table(&self) -> &[u64; 256] {
        &self.table
    }
}

/// A Gear rolling fingerprint: push bytes, read the fingerprint, ask
/// for chunk boundaries. `push` never fails and never allocates; the
/// 64-byte window is maintained by natural `u64` shift-out.
#[derive(Debug, Clone, Copy, Default)]
pub struct GearHash {
    fp: u64,
    /// Bytes pushed since the last reset (saturating; diagnostics).
    pushed: u64,
}

impl GearHash {
    /// New zero fingerprint.
    #[must_use]
    pub const fn new() -> Self {
        Self { fp: 0, pushed: 0 }
    }

    /// Push one byte through the table. The table index is the byte
    /// value itself (always < 256).
    // indexing_slicing: a u8 index into a [u64; 256] table is in
    // bounds by type
    #[allow(clippy::indexing_slicing)]
    pub fn push(&mut self, table: &GearTable, byte: u8) {
        self.fp = self
            .fp
            .wrapping_shl(1)
            .wrapping_add(table.table[byte as usize]);
        self.pushed = self.pushed.saturating_add(1);
    }

    /// Push a slice (order-preserving, first byte first).
    pub fn push_slice(&mut self, table: &GearTable, bytes: &[u8]) {
        for &b in bytes {
            self.push(table, b);
        }
    }

    /// The current fingerprint.
    #[must_use]
    pub const fn fp(&self) -> u64 {
        self.fp
    }

    /// Bytes pushed since construction/reset (saturating diagnostic).
    #[must_use]
    pub const fn pushed(&self) -> u64 {
        self.pushed
    }

    /// Whether the current fingerprint marks a chunk boundary under
    /// `mask` (`(fp & mask) == 0`). Boundary density is `1 / (mask+1)`;
    /// callers choose the mask for their target average chunk size.
    #[must_use]
    pub const fn boundary(&self, mask: u64) -> bool {
        self.fp & mask == 0
    }

    /// Reset to the zero fingerprint (e.g. after emitting a chunk).
    pub fn reset(&mut self) {
        self.fp = 0;
        self.pushed = 0;
    }
}

#[cfg(kani)]
mod verify;
