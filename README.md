# rag-chunker

A text chunker for Retrieval-Augmented Generation (RAG) pipelines, written in Rust.

This is a learning project: the goal is to pick up Rust fundamentals (ownership, lifetimes, traits, memory behavior) by building something small and measurable. See [`docs/plans/`](docs/plans/) for the plan.

## Why Rust?

### Where Rust fits

1. **Predictable memory.** Rust has no garbage collector. Memory is freed at the exact point a value goes out of scope. In Python, every chunk is a new `str` (a copy), and objects live until the GC decides to clean them up.
2. **Zero-copy chunks.** A chunk can be a `&str`: a view into the original text that copies nothing. For a 1 GB document, the chunks do not add another 1 GB on top. The borrow checker guarantees a view never outlives the text it points to.
3. **CPU speed.** Scanning text character by character is slow in interpreted Python and fast in compiled Rust.
4. **Safe parallelism.** With `rayon`, processing many files in parallel is close to swapping `.iter()` for `.par_iter()`, and the compiler rules out data races. Python's GIL limits this.
5. **Easy to ship.** It builds to a dependency-free binary, or can be exposed to Python with `pyo3` (the approach used by Hugging Face `tokenizers`, `polars` and `pydantic-core`).

### Where Rust may not be worth it (to be honest)

1. **Chunking is rarely the bottleneck in a RAG pipeline.** Generating embeddings and calling the LLM take orders of magnitude longer. For a few hundred documents, a Python chunker finishes in milliseconds and nobody notices the difference.
2. **Python options already exist.** LangChain and LlamaIndex ship ready-made splitters. If the goal is just a working RAG, using them is the pragmatic choice.
3. **Rust options already exist.** The [`text-splitter`](https://crates.io/crates/text-splitter) crate solves this problem. We do not depend on it, but it is a useful reference to compare against.
4. **Learning curve.** Ownership, lifetimes and the borrow checker are costly at first. The same code in Python takes an afternoon.

Rust pays off at large volumes (millions of documents, multi-GB files, frequent batch jobs) or when the chunker is used as a fast library from Python. For this project the main reason is learning, and we plan to **measure** the memory and speed difference against a Python baseline rather than assume it.
