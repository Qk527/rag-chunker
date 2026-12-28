//! Measures how much extra heap memory `chunk()` needs, on top of the input.
//!
//!     cargo run --release --example peak_memory [file] [size] [overlap]
//!
//! Without a file it builds ~10 MB of Spanish-like text with multi-byte chars.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Wraps the system allocator and keeps count of live and peak heap bytes.
struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is forwarded unchanged to `System`; we only add counters.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let live = LIVE.fetch_add(layout.size(), Relaxed) + layout.size();
            PEAK.fetch_max(live, Relaxed);
        }
        ptr
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = match args.first() {
        Some(path) => std::fs::read_to_string(path).expect("can't read file"),
        None => "El ñandú corre por la pampa 🦀. ".repeat(320_000),
    };
    let size = args.get(1).map_or(1000, |s| s.parse().expect("size"));
    let overlap = args.get(2).map_or(200, |s| s.parse().expect("overlap"));

    // Only count what happens from here on: the input is already in memory.
    let before = LIVE.load(Relaxed);
    PEAK.store(before, Relaxed);

    let chunks = rag_chunker::chunk(&text, size, overlap).unwrap();
    let extra = PEAK.load(Relaxed) - before;

    let mb = |b: usize| b as f64 / 1_000_000.0;
    println!(
        "input:  {:>8.1} MB ({} chunks)",
        mb(text.len()),
        chunks.len()
    );
    println!("extra:  {:>8.1} MB peak heap during chunk()", mb(extra));
    println!(
        "ratio:  {:>8.2}x the input",
        extra as f64 / text.len() as f64
    );
}
