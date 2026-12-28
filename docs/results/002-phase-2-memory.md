# Phase 2 — memory results

Measured with `cargo run --release --example peak_memory`.

- **What is measured:** peak extra heap allocated during `chunk()`, on top of the input text. It is counted by a global allocator that tallies every allocation.
- **Input:** 11.5 MB of Spanish text with `ñ` and 🦀.
- **Chunking:** size 1000, overlap 200, which gives 12,400 chunks.

| Version | Extra peak heap | × input |
|---|---:|---:|
| Phase 1: `String` chunks + char-offset table | 138.2 MB | 12.00× |
| `&str` chunks, table kept | 138.2 MB | 12.00× |
| `String` chunks, no table | 15.2 MB | 1.32× |
| **Phase 2: `&str` chunks, no table** | **1.0 MB** | **0.09×** |

## Takeaways

- **The table was the real cost.** Phase 1's table cost 8 bytes per character. Its peak comes while `collect()` grows the `Vec`, before any chunk exists, so switching to `&str` alone saved nothing.
- **Zero-copy matters once the table is gone.** Copying chunk text costs about 1.25× the input: the text itself plus the 20% overlap that gets repeated.
- **What's left:** the remaining 1 MB is the `Vec<Chunk>` itself, at 40 bytes per chunk. A lazy iterator could remove that too.
