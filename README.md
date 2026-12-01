# hash-kit

Non-cryptographic hashing for the estate: fast map hashes and rolling
window hashes for content-defined chunking. Every hash ships an
independent oracle, avalanche properties, and iai-gated benches.

| Crate | Purpose |
|-------|---------|
| `hash-fast` | FxHash-family hasher (`Hasher` impl + standalone `hash64`), for HashMap keys and dedup tables |
| `hash-roll` | Gear rolling-window fingerprint with seeded tables, for content-defined chunk boundaries |

Non-cryptographic by design: no collision-resistance claims. Security-
adjacent uses go through tokenkit/salting.
