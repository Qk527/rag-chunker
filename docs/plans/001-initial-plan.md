# 001 — Initial plan: a RAG text chunker in Rust

Status: proposed · Date: 2026-12-18 · Amended by: [002](002-stable-ids-and-diff.md)

## Goal

Build a text chunker for Retrieval-Augmented Generation (RAG) pipelines in Rust.
It takes documents and splits them into chunks that are small enough to embed,
with optional overlap, while keeping memory usage low and predictable on large
inputs.

This is also a learning project: each phase is chosen to introduce a specific
part of the Rust language or ecosystem.

## Non-goals (for now)

- Embedding, vector storage, or retrieval. The chunker only produces chunks.
- Parsing PDF/HTML/DOCX. Input is plain text (and later Markdown).

## Output format

One JSON object per line (JSONL), so output can be streamed:

```json
{"id": 0, "start": 0, "end": 812, "text": "..."}
```

`start` and `end` are byte offsets into the source, so any chunk can be traced
back to the original document.

## Phases

| # | Deliverable | Rust topics |
|---|-------------|-------------|
| 1 | CLI that reads a file and splits it into fixed-size chunks with overlap, printing JSONL. UTF-8 safe (never splits inside a character). | `String` vs `&str`, ownership and borrowing, slices, `char_indices`, iterators, `Result` and `?`, unit tests |
| 2 | Zero-copy chunks: `Chunk<'a> { text: &'a str, start, end }` that borrow from the source instead of allocating. Measure memory before and after. | Lifetimes, structs, `impl` blocks, borrow checker errors |
| 3 | Recursive splitting by separators (paragraph → sentence → word) so chunks respect natural boundaries. A `Chunker` trait with two implementations. | Traits, enums, pattern matching, generics vs `dyn` |
| 4 | Size by tokens instead of characters, using an existing tokenizer crate. | Crates, Cargo features, external dependencies, error types |
| 5 | Large inputs: streaming / memory-mapped files and benchmarks against a Python baseline (e.g. LangChain's `RecursiveCharacterTextSplitter`). | `BufRead`, `memmap2`, `criterion`, profiling |
| 6 | Process many files in parallel. | `rayon`, `Send`/`Sync`, data parallelism |
| 7 | (Optional) Python bindings so the chunker can be used from existing Python RAG pipelines. | `pyo3`, `maturin`, FFI boundaries |

Each phase ends with tests and a short write-up of what was measured.

## Candidate crates

- `clap` — CLI arguments
- `serde` / `serde_json` — JSONL output
- `tiktoken-rs` or `tokenizers` — token counting (phase 4)
- `memmap2`, `criterion` — phase 5
- `rayon` — phase 6
- `pyo3` — phase 7

The `text-splitter` crate already solves this problem. We will not depend on it,
but it is a useful reference to compare against once our own version works.

## Success criteria

- Correct: no chunk exceeds the size limit, no text is lost, offsets are exact,
  no invalid UTF-8.
- Efficient: peak memory stays close to the input size (zero-copy), measured
  against the Python baseline in phase 5.
