# 002 — Stable chunk IDs and chunk diff

Status: proposed · Date: 2026-12-18 · Amends: [001](001-initial-plan.md)

## Why

Plan 001 stays the learning path. On its own, though, it would be one more fast
Rust chunker in a crowded space (`text-splitter`, `memchunk`, `text_chipper` and
others). Chunking speed is rarely what hurts in a RAG pipeline. Embedding is the
slow and expensive step.

The cost that does hurt is **re-embedding after an edit**. Change one paragraph
and most chunkers shift every boundary after it, so every chunk ID changes and
the whole document is embedded again.

This plan adds stable, content-addressed chunk IDs and a diff between two
chunkings, so a pipeline re-embeds only the chunks that changed.

## Prior art (be honest)

- [Steadlith](https://pypi.org/project/steadlith/) (Python) already does this:
  content-defined chunking (CDC), content-addressed IDs, and an
  add/keep/move/delete diff.
- [arXiv 2610.31019](https://arxiv.org/pdf/2610.31019) measured re-embedding
  after real revisions. For small English edits, the share of tokens that had to
  be re-embedded was:
  - fixed-size: 46%
  - recursive: 25%
  - CDC: 27%

  So CDC is not a clear win over recursive splitting.

Our angle is therefore not "invent CDC". It is a small, dependency-free Rust CLI
that gives any splitter stable IDs and a diff, plus our own measurement of
churn across fixed, recursive and CDC chunking.

## Revised phases

Phases 1–5 of plan 001 are unchanged. A new phase 6 is inserted, and the old
phases 6 and 7 move down by one.

| # | Deliverable | Rust topics |
|---|-------------|-------------|
| 1–5 | As in plan 001. | — |
| 6 | **Stable IDs and diff.** See the details below. | Hashing, `HashMap`/`HashSet`, rolling hashes, `Ord` and merge-style iteration, subcommands with `clap` |
| 7 | Parallel files (was phase 6). | `rayon` |
| 8 | (Optional) Python bindings exposing `chunk()` and `diff()` (was phase 7). | `pyo3`, `maturin` |

Phase 6 in detail:

- **IDs:** `id` becomes a hash of the chunk text instead of a counter.
- **Diff command:** `rag-chunker diff old.txt new.txt` prints JSONL tagged
  `added`, `removed` or `unchanged`.
- **CDC chunker:** a rolling-hash chunker, added as a third `Chunker`
  implementation.
- **Measurement:** churn of fixed vs recursive vs CDC on real document revisions.

## Output format change

```json
{"id": "9f2c…", "start": 0, "end": 812, "text": "…"}
{"status": "added", "id": "1ab4…", "start": 900, "end": 1650, "text": "…"}
```

- **Chunk lines:** `id` is a hex hash of the chunk bytes.
- **Diff lines:** the same chunk fields, plus `status`.

## Success criteria

- Same text in, same IDs out, on any machine. This is covered by golden tests.
- `diff` never marks an identical chunk as `added` or `removed`.
- **Churn table** (share of chunks re-embedded after one edited paragraph):
  - Measured for fixed, recursive and CDC on at least 20 real revisions, for
    example Wikipedia page histories.
  - Published in the README, whatever the result.
