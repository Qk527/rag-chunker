use std::io::{BufWriter, Write};
use std::{env, fs, process};

const USAGE: &str = "usage: rag-chunker <file> [size=1000] [overlap=200]";

fn main() {
    if let Err(message) = run() {
        eprintln!("error: {message}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let path = args.first().ok_or(USAGE)?;
    let size = parse_arg(args.get(1), 1000, "size")?;
    let overlap = parse_arg(args.get(2), 200, "overlap")?;

    let text = fs::read_to_string(path).map_err(|e| format!("can't read {path}: {e}"))?;
    let chunks = rag_chunker::chunk(&text, size, overlap)?;

    let mut out = BufWriter::new(std::io::stdout().lock());
    for c in &chunks {
        writeln!(out, "{}", c.to_json()).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())
}

/// Reads an optional numeric argument, falling back to `default`.
fn parse_arg(arg: Option<&String>, default: usize, name: &str) -> Result<usize, String> {
    match arg {
        None => Ok(default),
        Some(s) => s
            .parse()
            .map_err(|_| format!("{name} must be a whole number, got {s:?}\n{USAGE}")),
    }
}
