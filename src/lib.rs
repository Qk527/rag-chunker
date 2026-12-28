//! Phase 1: fixed-size chunks with overlap, measured in characters.
//!
//! Phase 2: chunks borrow their text from the source (`&'a str`) instead of
//! copying it, and chunk boundaries are found without a lookup table.

/// One piece of the source text.
///
/// `start` and `end` are byte offsets into the source, so
/// `&source[start..end] == text` always holds.
///
/// The lifetime `'a` says a chunk can't outlive the text it points into.
/// The compiler rejects this, because `text` is freed while `chunks` is still
/// in use:
///
/// ```compile_fail
/// let chunks = {
///     let text = String::from("hola mundo");
///     rag_chunker::chunk(&text, 4, 0).unwrap()
/// }; // `text` is dropped here...
/// println!("{}", chunks[0].text); // ...so this would read freed memory.
/// ```
#[derive(Debug, PartialEq)]
pub struct Chunk<'a> {
    pub id: usize,
    pub start: usize,
    pub end: usize,
    pub text: &'a str,
}

/// Splits `text` into chunks of at most `size` characters, where each chunk
/// repeats the last `overlap` characters of the previous one.
///
/// Sizes count `char`s (Unicode scalar values), never bytes, so a chunk never
/// cuts a multi-byte character such as `ñ` or an emoji in half.
pub fn chunk(text: &str, size: usize, overlap: usize) -> Result<Vec<Chunk<'_>>, String> {
    if size == 0 {
        return Err("size must be greater than 0".to_string());
    }
    if overlap >= size {
        return Err(format!(
            "overlap ({overlap}) must be smaller than size ({size})"
        ));
    }

    let step = size - overlap;
    let mut chunks = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let end = skip_chars(text, start, size);
        chunks.push(Chunk {
            id: chunks.len(),
            start,
            end,
            text: &text[start..end],
        });
        if end == text.len() {
            break; // this chunk reached the end; another would only repeat overlap
        }
        start = skip_chars(text, start, step);
    }
    Ok(chunks)
}

/// Byte offset reached after moving `n` characters forward from byte `from`,
/// or the end of the text if it has fewer than `n` characters left.
fn skip_chars(text: &str, from: usize, n: usize) -> usize {
    text[from..]
        .char_indices()
        .nth(n)
        .map_or(text.len(), |(offset, _)| from + offset)
}

impl Chunk<'_> {
    /// One JSONL line: `{"id":0,"start":0,"end":12,"text":"..."}`.
    pub fn to_json(&self) -> String {
        format!(
            r#"{{"id":{},"start":{},"end":{},"text":"{}"}}"#,
            self.id,
            self.start,
            self.end,
            escape_json(self.text)
        )
    }
}

/// Escapes a string for use inside JSON double quotes.
// ponytail: hand-written to stay dependency-free in phase 1; switch to
// serde_json when phase 4 introduces crates.
fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The invariants from the plan's success criteria, checked on any input.
    fn check_invariants(text: &str, size: usize, overlap: usize) {
        let chunks = chunk(text, size, overlap).unwrap();
        for c in &chunks {
            assert!(c.text.chars().count() <= size, "chunk too big: {c:?}");
            assert_eq!(&text[c.start..c.end], c.text, "offsets don't match");
        }
        // No text lost: first chunk starts at 0, last ends at the end, and
        // each chunk starts before (or where) the previous one ended.
        if text.is_empty() {
            assert!(chunks.is_empty());
            return;
        }
        assert_eq!(chunks.first().unwrap().start, 0);
        assert_eq!(chunks.last().unwrap().end, text.len());
        for pair in chunks.windows(2) {
            assert!(pair[1].start <= pair[0].end, "gap between chunks");
        }
    }

    #[test]
    fn ascii_with_overlap() {
        let chunks = chunk("abcdefghij", 4, 1).unwrap();
        let texts: Vec<&str> = chunks.iter().map(|c| c.text).collect();
        assert_eq!(texts, ["abcd", "defg", "ghij"]);
    }

    #[test]
    fn no_overlap() {
        let chunks = chunk("abcdefghij", 4, 0).unwrap();
        let texts: Vec<&str> = chunks.iter().map(|c| c.text).collect();
        assert_eq!(texts, ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn multibyte_never_split() {
        // ñ is 2 bytes, 🦀 is 4 bytes: byte offsets differ from char counts.
        let text = "año🦀ñandú🦀🦀x";
        let chunks = chunk(text, 3, 1).unwrap();
        assert_eq!(chunks[0].text, "año");
        assert_eq!((chunks[0].start, chunks[0].end), (0, 4));
        assert_eq!(chunks[1].text, "o🦀ñ");
        for size in 1..6 {
            for overlap in 0..size {
                check_invariants(text, size, overlap);
            }
        }
    }

    #[test]
    fn text_shorter_than_size() {
        let chunks = chunk("hola", 100, 10).unwrap();
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0].text, "hola");
    }

    #[test]
    fn empty_text_gives_no_chunks() {
        assert!(chunk("", 10, 2).unwrap().is_empty());
    }

    #[test]
    fn rejects_bad_sizes() {
        assert!(chunk("abc", 0, 0).is_err());
        assert!(chunk("abc", 3, 3).is_err());
    }

    #[test]
    fn json_escapes_special_characters() {
        let c = Chunk {
            id: 7,
            start: 0,
            end: 1,
            text: "a\"b\\c\nd\u{1}é",
        };
        assert_eq!(
            c.to_json(),
            r#"{"id":7,"start":0,"end":1,"text":"a\"b\\c\nd\u0001é"}"#
        );
    }
}
