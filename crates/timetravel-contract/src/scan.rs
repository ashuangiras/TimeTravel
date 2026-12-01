//! A small iterative reader that checks that a text is exactly one valid JSON
//! document and measures how deeply it nests objects and arrays.
//!
//! It exists because `serde_json` gives up past 128 levels, which would make
//! valid but deeply nested JSON look like invalid JSON, and because a
//! recursive reader on hostile input could overflow the stack (NFR10.8). This
//! reader keeps its own stack on the heap, so no input, however deep, can
//! recurse: the decoder runs it first and only builds a tree for a document it
//! has measured at the nesting limit or less.
//!
//! It accepts the JSON grammar of RFC 8259 and, to agree with how the decoder
//! reads strings afterwards, refuses an unpaired `\u` surrogate escape. Depth
//! counts the objects and arrays open at the same time (see
//! [`limits::JSON_NESTING_DEPTH`](crate::limits::JSON_NESTING_DEPTH)).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Container {
    Array,
    Object,
}

/// What the reader expects next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    /// A value (after a colon, a comma in an array, or at the start).
    Value,
    /// A value or `]`: just after `[`.
    ValueOrEndOfArray,
    /// A key or `}`: just after `{`.
    KeyOrEndOfObject,
    /// A key: after a comma in an object.
    Key,
    /// The colon after a key.
    Colon,
    /// A comma or the end of the enclosing container, or the end of the text.
    AfterValue,
}

const fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

/// The position of the first byte at or after `from` that is not whitespace.
fn skip_whitespace(bytes: &[u8], from: usize) -> usize {
    let mut at = from;
    while bytes.get(at).copied().is_some_and(is_whitespace) {
        at += 1;
    }
    at
}

/// The value of four hexadecimal digits at `at`, if they are there.
fn hex4(bytes: &[u8], at: usize) -> Option<u32> {
    let digits = bytes.get(at..at + 4)?;
    digits.iter().try_fold(0_u32, |value, &digit| {
        let nibble = match digit {
            b'0'..=b'9' => digit - b'0',
            b'a'..=b'f' => digit - b'a' + 10,
            b'A'..=b'F' => digit - b'A' + 10,
            _ => return None,
        };
        Some(value * 16 + u32::from(nibble))
    })
}

/// The position just after the `\u` escape that starts at `at` (the backslash),
/// pairing a high surrogate with the low one that must follow it.
fn skip_unicode_escape(bytes: &[u8], at: usize) -> Option<usize> {
    let first = hex4(bytes, at + 2)?;
    match first {
        0xD800..=0xDBFF => {
            // A high surrogate must be followed at once by a low one.
            if bytes.get(at + 6) != Some(&b'\\') || bytes.get(at + 7) != Some(&b'u') {
                return None;
            }
            let second = hex4(bytes, at + 8)?;
            (0xDC00..=0xDFFF).contains(&second).then_some(at + 12)
        }
        0xDC00..=0xDFFF => None,
        _ => Some(at + 6),
    }
}

/// The position just after the string whose opening quote is at `start`.
fn skip_string(bytes: &[u8], start: usize) -> Option<usize> {
    let mut at = start + 1;
    loop {
        match *bytes.get(at)? {
            b'"' => return Some(at + 1),
            b'\\' => {
                at = match *bytes.get(at + 1)? {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => at + 2,
                    b'u' => skip_unicode_escape(bytes, at)?,
                    _ => return None,
                };
            }
            // A raw control character must be escaped.
            0..=0x1F => return None,
            _ => at += 1,
        }
    }
}

/// The position after the run of ASCII digits at `from`, which must have at
/// least one.
fn skip_digits(bytes: &[u8], from: usize) -> Option<usize> {
    let mut at = from;
    while bytes.get(at).is_some_and(u8::is_ascii_digit) {
        at += 1;
    }
    (at > from).then_some(at)
}

/// The position just after the number that starts at `start`.
fn skip_number(bytes: &[u8], start: usize) -> Option<usize> {
    let mut at = start;
    if bytes.get(at) == Some(&b'-') {
        at += 1;
    }
    // A zero stands alone; any other digit starts a run.
    at = match bytes.get(at)? {
        b'0' => at + 1,
        b'1'..=b'9' => skip_digits(bytes, at)?,
        _ => return None,
    };
    if bytes.get(at) == Some(&b'.') {
        at = skip_digits(bytes, at + 1)?;
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at += 1;
        if matches!(bytes.get(at), Some(b'+' | b'-')) {
            at += 1;
        }
        at = skip_digits(bytes, at)?;
    }
    Some(at)
}

/// The position just after `word` if it is at `at`.
fn skip_literal(bytes: &[u8], at: usize, word: &[u8]) -> Option<usize> {
    (bytes.get(at..at + word.len())? == word).then_some(at + word.len())
}

/// Reads `text` as one JSON document.
///
/// Returns the greatest number of objects and arrays open at the same time
/// (0 for a document that is a single string, number or literal) when the text
/// is exactly one valid JSON value, and `None` when it is not. It never
/// recurses and never panics, whatever the input.
pub(crate) fn nesting_depth(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut stack: Vec<Container> = Vec::new();
    let mut deepest = 0;
    let mut expect = Expect::Value;
    let mut at = 0;
    loop {
        at = skip_whitespace(bytes, at);
        let next = bytes.get(at).copied();
        match expect {
            Expect::Value | Expect::ValueOrEndOfArray => match next? {
                b'{' => {
                    stack.push(Container::Object);
                    deepest = deepest.max(stack.len());
                    expect = Expect::KeyOrEndOfObject;
                    at += 1;
                }
                b'[' => {
                    stack.push(Container::Array);
                    deepest = deepest.max(stack.len());
                    expect = Expect::ValueOrEndOfArray;
                    at += 1;
                }
                b']' if expect == Expect::ValueOrEndOfArray => {
                    stack.pop();
                    expect = Expect::AfterValue;
                    at += 1;
                }
                b'"' => {
                    at = skip_string(bytes, at)?;
                    expect = Expect::AfterValue;
                }
                b'-' | b'0'..=b'9' => {
                    at = skip_number(bytes, at)?;
                    expect = Expect::AfterValue;
                }
                b't' => {
                    at = skip_literal(bytes, at, b"true")?;
                    expect = Expect::AfterValue;
                }
                b'f' => {
                    at = skip_literal(bytes, at, b"false")?;
                    expect = Expect::AfterValue;
                }
                b'n' => {
                    at = skip_literal(bytes, at, b"null")?;
                    expect = Expect::AfterValue;
                }
                _ => return None,
            },
            Expect::KeyOrEndOfObject | Expect::Key => match next? {
                b'}' if expect == Expect::KeyOrEndOfObject => {
                    stack.pop();
                    expect = Expect::AfterValue;
                    at += 1;
                }
                b'"' => {
                    at = skip_string(bytes, at)?;
                    expect = Expect::Colon;
                }
                _ => return None,
            },
            Expect::Colon => {
                if next? != b':' {
                    return None;
                }
                expect = Expect::Value;
                at += 1;
            }
            Expect::AfterValue => match (stack.last(), next) {
                // The document is complete: nothing may follow it.
                (None, None) => return Some(deepest),
                (None, Some(_)) => return None,
                (Some(Container::Array), Some(b',')) => {
                    expect = Expect::Value;
                    at += 1;
                }
                (Some(Container::Array), Some(b']')) | (Some(Container::Object), Some(b'}')) => {
                    stack.pop();
                    at += 1;
                }
                (Some(Container::Object), Some(b',')) => {
                    expect = Expect::Key;
                    at += 1;
                }
                _ => return None,
            },
        }
    }
}
