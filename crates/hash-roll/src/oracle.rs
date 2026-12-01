//! Naive reference forms: the forever-oracle. The direct-window
//! recompute builds the fingerprint from the trailing 64 bytes with an
//! explicit shift-per-position loop - an independent formulation of
//! the incremental shift-in (a mistake in the recurrence's shift,
//! table index, or window truncation cannot be mirrored because the
//! oracle never shifts; it reconstructs from scratch). Do not
//! optimize this module; do not delete it.

/// The Direct-window fingerprint of `window` (the trailing bytes, in
/// push order): each byte at window position `i` (0-based from the
/// oldest) contributes `table[byte] << (len - 1 - i)`.
#[must_use]
// the shifts are bounded by 64 (len <= 64) and the table index by 256
// (u8): the truncating casts are guarded by those bounds
#[allow(clippy::cast_possible_truncation, clippy::indexing_slicing)]
pub fn naive_window_fp(window: &[u8], table: &[u64; 256]) -> u64 {
    let len = window.len().min(64);
    let Some(tail) = window.get(window.len() - len..) else {
        return 0; // unreachable: len <= window.len() by construction
    };
    let mut fp: u64 = 0;
    for (i, &b) in tail.iter().enumerate() {
        let shift = (len - 1 - i) as u32;
        fp = fp.wrapping_add(table[b as usize].wrapping_shl(shift));
    }
    fp
}
