//! The seeded no-panic and boundary tests (NFR10.1, NFR10.2).
//!
//! Every request, however it arrives, ends in exactly one outcome: one result
//! or one structured error. Neither the decoder nor the engine panics. The
//! inputs are:
//!
//! * seeded valid requests, which must be answered with a result;
//! * seeded invalid requests (one field replaced by a wrong value, a field
//!   removed, a byte changed, every prefix of a valid request, random bytes);
//! * malformed, truncated, oversized and deeply nested text;
//! * every limit at the limit and one beyond;
//! * the same on the typed path, including the extreme values a typed request
//!   can hold (zero and the largest 64-bit value in every field).
//!
//! Each case runs inside `catch_unwind`, so a panic names the input instead of
//! only failing the test. The seeds are printed in every failure message and
//! fixed in the file, so a run is reproducible.

use std::panic::{AssertUnwindSafe, catch_unwind};

use timetravel_contract::{
    ContractError, ErrorCode, GridResult, Outcome, decode_outcome, encode_error, encode_result,
    limits,
};
use timetravel_engine::api::{
    TypedGridRequest, TypedMeter, TypedTempo, answer_encoded, answer_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

const SEED: u64 = 0x4E4F_5041_4E49_4321; // "NOPANIC!"

// ---------------------------------------------------------------------------
// A seeded generator (SplitMix64)
// ---------------------------------------------------------------------------

struct Rng(u64);

impl Rng {
    const fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next_u64() % bound as u64).expect("small")
    }

    fn between(&mut self, low: u64, high: u64) -> u64 {
        low + self.next_u64() % (high - low + 1)
    }

    fn pick<T: Clone>(&mut self, items: &[T]) -> T {
        items[self.below(items.len())].clone()
    }

    fn coin(&mut self) -> bool {
        self.next_u64() & 1 == 1
    }

    fn byte(&mut self) -> u8 {
        u8::try_from(self.next_u64() & 0xFF).expect("a byte")
    }
}

// ---------------------------------------------------------------------------
// The one-outcome check
// ---------------------------------------------------------------------------

/// Checks that an outcome is exactly one well-formed result or one well-formed
/// error, as the contract writes it.
fn assert_one_outcome(label: &str, outcome: &Result<GridResult, ContractError>) {
    match outcome {
        Ok(result) => {
            let text = encode_result(result);
            assert!(
                text.starts_with(r#"{"kind":"grid-result""#),
                "{label}: {text}"
            );
            assert_eq!(
                decode_outcome(&text).as_ref(),
                Ok(&Outcome::GridResult(result.clone())),
                "{label}: the result does not round-trip"
            );
            assert_eq!(
                u64::try_from(result.bars.len()).ok(),
                Some(result.range.bar_count),
                "{label}: one ruler bar per bar of the range"
            );
        }
        Err(error) => {
            let text = encode_error(error);
            assert!(text.starts_with(r#"{"kind":"error""#), "{label}: {text}");
            assert_eq!(
                decode_outcome(&text).as_ref(),
                Ok(&Outcome::Error(error.clone())),
                "{label}: the error does not round-trip"
            );
            assert!(!error.message.is_empty(), "{label}: an empty message");
            assert_eq!(error.version, "0.1", "{label}: error version");
            // The reserved first-slice code is never returned from U2, and no
            // valid-field input may reach an internal failure.
            assert_ne!(error.code, ErrorCode::NotYetSupported, "{label}");
            assert_ne!(error.code, ErrorCode::InternalFailure, "{label}");
            assert_ne!(error.code, ErrorCode::UnrepresentableValue, "{label}");
        }
    }
}

fn describe(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    if text.len() > 300 {
        format!(
            "{}... ({} bytes)",
            text.chars().take(300).collect::<String>(),
            bytes.len()
        )
    } else {
        text.into_owned()
    }
}

/// Runs raw bytes through the decoded path without letting a panic escape.
fn run_decoded(label: &str, bytes: &[u8]) -> Result<GridResult, ContractError> {
    let outcome = catch_unwind(AssertUnwindSafe(|| answer_encoded(bytes)))
        .unwrap_or_else(|_| panic!("{label}: the decoded path panicked on {}", describe(bytes)));
    assert_one_outcome(&format!("{label}: {}", describe(bytes)), &outcome);
    outcome
}

fn run_typed(label: &str, request: &TypedGridRequest) -> Result<GridResult, ContractError> {
    let outcome = catch_unwind(AssertUnwindSafe(|| answer_typed(request)))
        .unwrap_or_else(|_| panic!("{label}: the typed path panicked on {request:?}"));
    assert_one_outcome(&format!("{label}: {request:?}"), &outcome);
    outcome
}

fn error_of(outcome: &Result<GridResult, ContractError>) -> &ContractError {
    match outcome {
        Err(error) => error,
        Ok(result) => panic!(
            "an error was expected but the request got a result of {} positions",
            result.positions.len()
        ),
    }
}

fn limit_name(error: &ContractError) -> Option<&str> {
    error.limit.as_ref().map(|limit| limit.name.as_str())
}

// ---------------------------------------------------------------------------
// A request document with every member replaceable
// ---------------------------------------------------------------------------

/// The members of a request as raw JSON text; `None` leaves a member out.
#[derive(Clone)]
struct Doc {
    version: Option<String>,
    tempo_value: Option<String>,
    tempo_note: Option<String>,
    tempo_dotted: Option<String>,
    numerator: Option<String>,
    denominator: Option<String>,
    beat_grouping: Option<String>,
    sample_rate: Option<String>,
    start_bar: Option<String>,
    bar_count: Option<String>,
    divisions: Option<String>,
    frame_rounding: Option<String>,
}

const FIELDS: [&str; 12] = [
    "version",
    "tempo.value",
    "tempo.note",
    "tempo.dotted",
    "meter.numerator",
    "meter.denominator",
    "beatGrouping",
    "sampleRate",
    "startBar",
    "barCount",
    "divisions",
    "frameRounding",
];

impl Doc {
    /// 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48 kHz, bar 1, divisions 2 and 3.
    fn standard() -> Self {
        let some = |text: &str| Some(text.to_owned());
        Self {
            version: some("\"0.1\""),
            tempo_value: some("\"120\""),
            tempo_note: some("\"quarter\""),
            tempo_dotted: None,
            numerator: some("4"),
            denominator: some("4"),
            beat_grouping: some("[1,1,1,1]"),
            sample_rate: some("48000"),
            start_bar: some("1"),
            bar_count: some("1"),
            divisions: some("[2,3]"),
            frame_rounding: None,
        }
    }

    fn slot(&mut self, field: &str) -> &mut Option<String> {
        match field {
            "version" => &mut self.version,
            "tempo.value" => &mut self.tempo_value,
            "tempo.note" => &mut self.tempo_note,
            "tempo.dotted" => &mut self.tempo_dotted,
            "meter.numerator" => &mut self.numerator,
            "meter.denominator" => &mut self.denominator,
            "beatGrouping" => &mut self.beat_grouping,
            "sampleRate" => &mut self.sample_rate,
            "startBar" => &mut self.start_bar,
            "barCount" => &mut self.bar_count,
            "divisions" => &mut self.divisions,
            "frameRounding" => &mut self.frame_rounding,
            other => panic!("no field {other}"),
        }
    }

    fn with(mut self, field: &str, raw: &str) -> Self {
        *self.slot(field) = Some(raw.to_owned());
        self
    }

    fn without(mut self, field: &str) -> Self {
        *self.slot(field) = None;
        self
    }

    fn json(&self) -> String {
        let object = |members: Vec<(&str, &Option<String>)>| {
            let parts: Vec<String> = members
                .into_iter()
                .filter_map(|(name, raw)| raw.as_ref().map(|raw| format!("\"{name}\":{raw}")))
                .collect();
            format!("{{{}}}", parts.join(","))
        };
        let tempo = object(vec![
            ("value", &self.tempo_value),
            ("note", &self.tempo_note),
            ("dotted", &self.tempo_dotted),
        ]);
        let meter = object(vec![
            ("numerator", &self.numerator),
            ("denominator", &self.denominator),
        ]);
        let tempo = Some(tempo);
        let meter = Some(meter);
        object(vec![
            ("version", &self.version),
            ("tempo", &tempo),
            ("meter", &meter),
            ("beatGrouping", &self.beat_grouping),
            ("sampleRate", &self.sample_rate),
            ("startBar", &self.start_bar),
            ("barCount", &self.bar_count),
            ("divisions", &self.divisions),
            ("frameRounding", &self.frame_rounding),
        ])
    }
}

// ---------------------------------------------------------------------------
// Seeded valid requests
// ---------------------------------------------------------------------------

fn divisions_text(values: &[u64]) -> String {
    let parts: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", parts.join(","))
}

/// A small valid request (a few hundred positions at most), seeded.
fn valid_doc(rng: &mut Rng) -> Doc {
    const TEMPOS: [&str; 8] = [
        "120",
        "0120",
        "90.5",
        "133.3",
        "60",
        "240.25",
        "20",
        "399.999999",
    ];
    const NOTES: [&str; 6] = [
        "whole",
        "half",
        "quarter",
        "eighth",
        "sixteenth",
        "thirty-second",
    ];
    const METERS: [(u64, u64, &str); 8] = [
        (4, 4, "[1,1,1,1]"),
        (3, 4, "[1,1,1]"),
        (6, 8, "[3,3]"),
        (7, 8, "[2,2,3]"),
        (1, 1, "[1]"),
        (5, 16, "[3,2]"),
        (12, 8, "[3,3,3,3]"),
        (32, 32, "[16,16]"),
    ];
    const RATES: [u64; 7] = [1, 8_000, 44_100, 48_000, 96_000, 192_000, 1_000_000];
    let (numerator, denominator, grouping) = rng.pick(&METERS);
    let count = rng.below(7);
    let divisions: Vec<u64> = (0..count).map(|_| rng.between(1, 30)).collect();
    let mut doc = Doc::standard()
        .with("tempo.value", &format!("\"{}\"", rng.pick(&TEMPOS)))
        .with("tempo.note", &format!("\"{}\"", rng.pick(&NOTES)))
        .with("meter.numerator", &numerator.to_string())
        .with("meter.denominator", &denominator.to_string())
        .with("beatGrouping", grouping)
        .with("sampleRate", &rng.pick(&RATES).to_string())
        .with("startBar", &rng.between(1, 60).to_string())
        .with("barCount", &rng.between(1, 3).to_string())
        .with("divisions", &divisions_text(&divisions));
    if rng.coin() {
        doc = doc.with("tempo.dotted", if rng.coin() { "true" } else { "false" });
    }
    if rng.coin() {
        doc = doc.with("frameRounding", "\"nearest\"");
    }
    doc
}

#[test]
fn no_panic_seeded_valid_requests_decoded_each_get_a_result() {
    let mut rng = Rng::new(SEED);
    for case in 0..600 {
        let json = valid_doc(&mut rng).json();
        let outcome = run_decoded(
            &format!("valid #{case} (seed 0x{SEED:016x})"),
            json.as_bytes(),
        );
        assert!(outcome.is_ok(), "valid #{case} was refused: {json}");
    }
}

// ---------------------------------------------------------------------------
// Seeded invalid requests
// ---------------------------------------------------------------------------

const BAD_VALUES: [&str; 26] = [
    "null",
    "true",
    "false",
    "\"\"",
    "\"x\"",
    "0",
    "-1",
    "1.5",
    "1e3",
    "-0",
    "00",
    "1.0",
    "[]",
    "{}",
    "[1]",
    "[0,3]",
    "{\"a\":1}",
    "\"120\"",
    "\"-120\"",
    "\"1e2\"",
    "\"120.\"",
    "18446744073709551615",
    "18446744073709551616",
    "9223372036854775808",
    "340282366920938463463374607431768211456",
    "99999999999999999999999999999999999999999999999999",
];

#[test]
fn no_panic_seeded_field_replacements_and_removals_give_one_outcome() {
    let mut rng = Rng::new(SEED ^ 1);
    let (mut errors, total) = (0_usize, 800_usize);
    for case in 0..total {
        let mut doc = valid_doc(&mut rng);
        // One or two members replaced or removed.
        for _ in 0..=rng.below(2) {
            let field = rng.pick(&FIELDS);
            doc = if rng.below(4) == 0 {
                doc.without(field)
            } else {
                doc.with(field, rng.pick(&BAD_VALUES))
            };
        }
        let json = doc.json();
        let outcome = run_decoded(
            &format!("replacement #{case} (seed 0x{:016x})", SEED ^ 1),
            json.as_bytes(),
        );
        if let Err(error) = &outcome {
            errors += 1;
            assert!(
                matches!(
                    error.code,
                    ErrorCode::MalformedRequest
                        | ErrorCode::InvalidField
                        | ErrorCode::LimitExceeded
                        | ErrorCode::UnsupportedVersion
                ),
                "replacement #{case}: {:?} for {json}",
                error.code
            );
        }
    }
    // The replacements really do break most requests.
    assert!(errors * 10 > total * 7, "only {errors} of {total} refused");
}

#[test]
fn no_panic_every_prefix_of_a_valid_request_is_refused_and_never_panics() {
    let mut rng = Rng::new(SEED ^ 2);
    for case in 0..6 {
        let json = valid_doc(&mut rng)
            .with("frameRounding", "\"nearest\"")
            .json();
        let bytes = json.as_bytes();
        for length in 0..bytes.len() {
            let outcome = run_decoded(
                &format!("prefix of #{case}, {length} bytes"),
                &bytes[..length],
            );
            assert!(outcome.is_err(), "a prefix of {length} bytes was accepted");
        }
        assert!(run_decoded("the whole request", bytes).is_ok());
    }
}

#[test]
fn no_panic_random_byte_changes_to_a_valid_request() {
    let mut rng = Rng::new(SEED ^ 3);
    for case in 0..3_000 {
        let mut bytes = valid_doc(&mut rng).json().into_bytes();
        for _ in 0..=rng.below(3) {
            if bytes.is_empty() {
                break;
            }
            let at = rng.below(bytes.len());
            match rng.below(5) {
                0 => bytes[at] = rng.byte(),
                1 => {
                    bytes.remove(at);
                }
                2 => bytes.insert(at, rng.byte()),
                3 => {
                    let end = (at + rng.below(8)).min(bytes.len());
                    bytes.drain(at..end);
                }
                _ => {
                    let end = (at + rng.below(12)).min(bytes.len());
                    let slice = bytes[at..end].to_vec();
                    for (offset, byte) in slice.into_iter().enumerate() {
                        bytes.insert(at + offset, byte);
                    }
                }
            }
        }
        let _ = run_decoded(
            &format!("byte change #{case} (seed 0x{:016x})", SEED ^ 3),
            &bytes,
        );
    }
}

#[test]
fn no_panic_random_bytes_and_random_json_tokens() {
    const TOKENS: [&str; 28] = [
        "{",
        "}",
        "[",
        "]",
        "\"",
        ",",
        ":",
        "null",
        "true",
        "0",
        "-",
        "1e999",
        ".5",
        "\\u00",
        "\\ud800",
        "\\",
        " ",
        "\n",
        "\"version\"",
        "\"0.1\"",
        "\"tempo\"",
        "\"divisions\"",
        "{\"version\":\"0.1\"",
        "[[",
        "]]",
        "\u{feff}",
        "\u{0}",
        "é",
    ];
    let mut rng = Rng::new(SEED ^ 4);
    for case in 0..3_000 {
        let bytes: Vec<u8> = if rng.coin() {
            (0..rng.below(80)).map(|_| rng.byte()).collect()
        } else {
            (0..rng.below(30))
                .map(|_| rng.pick(&TOKENS))
                .collect::<String>()
                .into_bytes()
        };
        let outcome = run_decoded(
            &format!("garbage #{case} (seed 0x{:016x})", SEED ^ 4),
            &bytes,
        );
        assert!(outcome.is_err());
    }
}

// ---------------------------------------------------------------------------
// Oversized, deeply nested and strangely spelled text
// ---------------------------------------------------------------------------

fn nested_array_request(levels: usize) -> String {
    // The request object is level 1; the arrays inside it add the rest.
    format!(
        "{{\"version\":\"0.1\",\"x\":{}{}}}",
        "[".repeat(levels - 1),
        "]".repeat(levels - 1)
    )
}

#[test]
fn no_panic_deeply_nested_text_is_refused_without_overflowing_the_stack() {
    for levels in [2, 63, 64, 65, 66, 200, 5_000, 100_000] {
        let text = nested_array_request(levels);
        let outcome = run_decoded(&format!("{levels} levels"), text.as_bytes());
        let error = error_of(&outcome);
        if levels <= limits::JSON_NESTING_DEPTH {
            // Within the limit the decoder goes on and refuses the unknown member.
            assert_eq!(error.code, ErrorCode::InvalidField, "{levels} levels");
        } else {
            assert_eq!(error.code, ErrorCode::LimitExceeded, "{levels} levels");
            assert_eq!(limit_name(error), Some("json-nesting-depth"));
        }
    }
    // Nested objects, and nesting that is not valid JSON at all.
    for levels in [64, 65, 1_000, 50_000] {
        let text = format!("{}1{}", "{\"a\":".repeat(levels), "}".repeat(levels));
        let _ = run_decoded(&format!("{levels} object levels"), text.as_bytes());
    }
    for levels in [10, 100, 100_000, 1_000_000] {
        let _ = run_decoded(
            &format!("{levels} unclosed brackets"),
            "[".repeat(levels).as_bytes(),
        );
        let _ = run_decoded(
            &format!("{levels} unopened brackets"),
            "]".repeat(levels).as_bytes(),
        );
    }
}

#[test]
fn no_panic_oversized_input_is_refused_at_the_byte_limit_and_one_beyond() {
    let valid = Doc::standard().json();
    let pad_to = |length: usize| {
        let mut bytes = valid.clone().into_bytes();
        bytes.resize(length, b' ');
        bytes
    };
    // Exactly at the limit: the request is answered.
    let at = run_decoded("at the byte limit", &pad_to(limits::REQUEST_BYTES));
    assert!(at.is_ok(), "{:?}", at.err());
    // One beyond: refused by the byte limit, before anything is read.
    let beyond = run_decoded("beyond the byte limit", &pad_to(limits::REQUEST_BYTES + 1));
    let error = error_of(&beyond);
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(limit_name(error), Some("request-bytes"));
    // Far beyond, of several shapes.
    for (label, bytes) in [
        ("5 MiB of spaces", vec![b' '; 5 << 20]),
        ("5 MiB of braces", vec![b'{'; 5 << 20]),
        ("5 MiB of zero bytes", vec![0_u8; 5 << 20]),
        ("5 MiB of digits", vec![b'7'; 5 << 20]),
    ] {
        let outcome = run_decoded(label, &bytes);
        assert_eq!(error_of(&outcome).code, ErrorCode::LimitExceeded, "{label}");
    }
}

#[test]
fn no_panic_enormous_numbers_and_strings_inside_the_byte_limit() {
    let giant_digits = "9".repeat(900_000);
    for (label, doc) in [
        (
            "a 900,000-digit sample rate",
            Doc::standard().with("sampleRate", &giant_digits),
        ),
        (
            "a 900,000-digit numerator",
            Doc::standard().with("meter.numerator", &giant_digits),
        ),
        (
            "a 900,000-digit start bar",
            Doc::standard().with("startBar", &giant_digits),
        ),
        (
            "a 900,000-digit division",
            Doc::standard().with("divisions", &format!("[{giant_digits}]")),
        ),
        (
            "a 900,000-digit grouping entry",
            Doc::standard().with("beatGrouping", &format!("[{giant_digits},1]")),
        ),
        (
            "a 900,000-digit tempo",
            Doc::standard().with("tempo.value", &format!("\"{giant_digits}\"")),
        ),
        (
            "a 900,000-character note",
            Doc::standard().with("tempo.note", &format!("\"{}\"", "q".repeat(900_000))),
        ),
        (
            "a 900,000-character version",
            Doc::standard().with("version", &format!("\"{}\"", "9".repeat(900_000))),
        ),
        (
            "a 900,000-character rounding",
            Doc::standard().with("frameRounding", &format!("\"{}\"", "n".repeat(900_000))),
        ),
        (
            "300,000 divisions",
            Doc::standard().with("divisions", &format!("[{}]", "1,".repeat(300_000) + "1")),
        ),
        (
            "300,000 grouping entries",
            Doc::standard().with("beatGrouping", &format!("[{}]", "1,".repeat(300_000) + "1")),
        ),
    ] {
        let json = doc.json();
        assert!(json.len() <= limits::REQUEST_BYTES, "{label} is too big");
        let outcome = run_decoded(label, json.as_bytes());
        assert!(outcome.is_err(), "{label} was accepted");
    }
}

#[test]
fn no_panic_unusual_utf8_and_escapes_are_one_outcome() {
    for (label, bytes) in [
        ("a lone continuation byte", vec![b'{', 0x80, b'}']),
        ("an overlong encoding", vec![0xC0, 0xAF]),
        ("a surrogate half in UTF-8", vec![0xED, 0xA0, 0x80]),
        ("a byte order mark and a request", {
            let mut bytes = vec![0xEF, 0xBB, 0xBF];
            bytes.extend(Doc::standard().json().into_bytes());
            bytes
        }),
        ("a NUL inside a tempo", {
            Doc::standard()
                .with("tempo.value", "\"1\\u00002\"")
                .json()
                .into_bytes()
        }),
        ("an escaped lone surrogate", {
            Doc::standard()
                .with("tempo.value", "\"\\ud800\"")
                .json()
                .into_bytes()
        }),
        ("an escaped digit tempo", {
            Doc::standard()
                .with("tempo.value", "\"\\u0031\\u0032\\u0030\"")
                .json()
                .into_bytes()
        }),
        ("a request with a tab and form feed", {
            "{\t\"version\"\u{c}:\"0.1\"}".as_bytes().to_vec()
        }),
    ] {
        let _ = run_decoded(label, &bytes);
    }
}

// ---------------------------------------------------------------------------
// Every limit at the limit and one beyond (decoded path)
// ---------------------------------------------------------------------------

enum Expect {
    Accepted,
    Limit(&'static str),
    Rule(ErrorCode, &'static str),
}

fn check_expectation(label: &str, doc: &Doc, expect: &Expect) {
    let json = doc.json();
    let outcome = run_decoded(label, json.as_bytes());
    match expect {
        Expect::Accepted => assert!(outcome.is_ok(), "{label}: {:?}", outcome.err()),
        Expect::Limit(name) => {
            let error = error_of(&outcome);
            assert_eq!(error.code, ErrorCode::LimitExceeded, "{label}: {error:?}");
            assert_eq!(limit_name(error), Some(*name), "{label}");
        }
        Expect::Rule(code, rule) => {
            let error = error_of(&outcome);
            assert_eq!(error.code, *code, "{label}: {error:?}");
            assert_eq!(error.rule.as_deref(), Some(*rule), "{label}");
        }
    }
}

#[test]
fn no_panic_boundary_table_tempo_digits() {
    let cases = [
        ("6 whole digits", "\"123456\"", Expect::Accepted),
        (
            "7 whole digits",
            "\"1234567\"",
            Expect::Limit("tempo-whole-digits"),
        ),
        ("6 decimal digits", "\"1.123456\"", Expect::Accepted),
        (
            "7 decimal digits",
            "\"1.1234567\"",
            Expect::Limit("tempo-decimal-digits"),
        ),
        ("6 + 6 digits", "\"999999.999999\"", Expect::Accepted),
        (
            "leading zeros counted as supplied",
            "\"0000000120\"",
            Expect::Limit("tempo-whole-digits"),
        ),
        (
            "zero",
            "\"0\"",
            Expect::Rule(ErrorCode::InvalidField, "greater-than-zero"),
        ),
        (
            "zero with 6 decimals",
            "\"0.000000\"",
            Expect::Rule(ErrorCode::InvalidField, "greater-than-zero"),
        ),
        (
            "zero with 7 decimals",
            "\"0.0000000\"",
            Expect::Limit("tempo-decimal-digits"),
        ),
        (
            "a sign",
            "\"+120\"",
            Expect::Rule(ErrorCode::InvalidField, "tempo-text"),
        ),
        (
            "a leading point",
            "\".5\"",
            Expect::Rule(ErrorCode::InvalidField, "tempo-text"),
        ),
        (
            "a trailing point",
            "\"5.\"",
            Expect::Rule(ErrorCode::InvalidField, "tempo-text"),
        ),
        (
            "an exponent",
            "\"1e2\"",
            Expect::Rule(ErrorCode::InvalidField, "tempo-text"),
        ),
        (
            "a space",
            "\" 120\"",
            Expect::Rule(ErrorCode::InvalidField, "tempo-text"),
        ),
        (
            "empty",
            "\"\"",
            Expect::Rule(ErrorCode::InvalidField, "tempo-text"),
        ),
    ];
    for (label, raw, expect) in &cases {
        check_expectation(label, &Doc::standard().with("tempo.value", raw), expect);
    }
}

#[test]
fn no_panic_boundary_table_meter_and_grouping() {
    let at = |field: &str, raw: &str| Doc::standard().with(field, raw);
    let cases = [
        (
            "numerator 32",
            at("meter.numerator", "32").with("beatGrouping", "[32]"),
            Expect::Accepted,
        ),
        (
            "numerator 33",
            at("meter.numerator", "33").with("beatGrouping", "[33]"),
            Expect::Rule(ErrorCode::InvalidField, "allowed-range"),
        ),
        (
            "numerator 0",
            at("meter.numerator", "0"),
            Expect::Rule(ErrorCode::InvalidField, "allowed-range"),
        ),
        (
            "denominator 32",
            at("meter.denominator", "32"),
            Expect::Accepted,
        ),
        (
            "denominator 3",
            at("meter.denominator", "3"),
            Expect::Rule(ErrorCode::InvalidField, "allowed-value"),
        ),
        (
            "denominator 64",
            at("meter.denominator", "64"),
            Expect::Rule(ErrorCode::InvalidField, "allowed-value"),
        ),
        (
            "grouping entry zero",
            at("beatGrouping", "[0,4]"),
            Expect::Rule(ErrorCode::InvalidField, "positive-whole-number"),
        ),
        (
            "grouping sum short",
            at("beatGrouping", "[1,1,1]"),
            Expect::Rule(ErrorCode::InvalidField, "grouping-sum"),
        ),
        (
            "grouping sum long",
            at("beatGrouping", "[1,1,1,1,1]"),
            Expect::Rule(ErrorCode::InvalidField, "grouping-sum"),
        ),
        (
            "grouping empty",
            at("beatGrouping", "[]"),
            Expect::Rule(ErrorCode::InvalidField, "grouping-sum"),
        ),
        (
            "grouping entries beyond 64 bits",
            at(
                "beatGrouping",
                "[18446744073709551616,18446744073709551616]",
            ),
            Expect::Rule(ErrorCode::InvalidField, "grouping-sum"),
        ),
    ];
    for (label, doc, expect) in &cases {
        check_expectation(label, doc, expect);
    }
}

#[test]
fn no_panic_boundary_table_sample_rate_start_bar_and_bar_count() {
    let at = |field: &str, raw: &str| Doc::standard().with(field, raw);
    let cases = [
        (
            "sample rate 1000000",
            at("sampleRate", "1000000"),
            Expect::Accepted,
        ),
        (
            "sample rate 1000001",
            at("sampleRate", "1000001"),
            Expect::Limit("sample-rate"),
        ),
        (
            "sample rate 0",
            at("sampleRate", "0"),
            Expect::Rule(ErrorCode::InvalidField, "positive-whole-number"),
        ),
        (
            "sample rate beyond 128 bits",
            at("sampleRate", "340282366920938463463374607431768211456"),
            Expect::Limit("sample-rate"),
        ),
        (
            "start bar 1000000",
            at("startBar", "1000000"),
            Expect::Accepted,
        ),
        (
            "start bar 1000001",
            at("startBar", "1000001"),
            Expect::Limit("start-bar"),
        ),
        (
            "start bar 0",
            at("startBar", "0"),
            Expect::Rule(ErrorCode::InvalidField, "positive-whole-number"),
        ),
        (
            "bar count 10000 with no divisions",
            at("barCount", "10000").with("divisions", "[]"),
            Expect::Accepted,
        ),
        (
            "bar count 10001",
            at("barCount", "10001"),
            Expect::Limit("bar-count"),
        ),
        (
            "bar count 0",
            at("barCount", "0"),
            Expect::Rule(ErrorCode::InvalidField, "positive-whole-number"),
        ),
        (
            "the largest request: start bar 1000000, 10000 bars, no divisions",
            at("startBar", "1000000")
                .with("barCount", "10000")
                .with("divisions", "[]"),
            Expect::Accepted,
        ),
    ];
    for (label, doc, expect) in &cases {
        check_expectation(label, doc, expect);
    }
}

#[test]
fn no_panic_boundary_table_divisions() {
    let sixty_four = divisions_text(&[2; 64]);
    let sixty_five = divisions_text(&[2; 65]);
    let cases = [
        (
            "64 divisions as supplied",
            Doc::standard().with("divisions", &sixty_four),
            Expect::Accepted,
        ),
        (
            "65 divisions as supplied",
            Doc::standard().with("divisions", &sixty_five),
            Expect::Limit("divisions-per-request"),
        ),
        (
            "division 1000000",
            Doc::standard().with("divisions", "[1000000]"),
            Expect::Accepted,
        ),
        (
            "division 1000001",
            Doc::standard().with("divisions", "[2,1000001]"),
            Expect::Limit("division"),
        ),
        (
            "division beyond 128 bits",
            Doc::standard().with("divisions", "[340282366920938463463374607431768211456]"),
            Expect::Limit("division"),
        ),
        (
            "division 0",
            Doc::standard().with("divisions", "[2,0]"),
            Expect::Rule(ErrorCode::InvalidField, "positive-whole-number"),
        ),
        (
            "empty divisions",
            Doc::standard().with("divisions", "[]"),
            Expect::Accepted,
        ),
        (
            "65 entries are refused before a bad entry is looked at",
            Doc::standard().with("divisions", &format!("[0,{}]", "2,".repeat(63) + "2")),
            Expect::Limit("divisions-per-request"),
        ),
    ];
    for (label, doc, expect) in &cases {
        check_expectation(label, doc, expect);
    }
}

#[test]
fn no_panic_boundary_table_positions_just_beyond_the_limit() {
    // One bar of 4/4 at 192 kHz and 120 BPM: each of the four spans is 96,000
    // frames, and a single division d gives d positions a span, so every total
    // is a multiple of four.
    let at = |division: u64, bars: u64| {
        Doc::standard()
            .with("sampleRate", "192000")
            .with("barCount", &bars.to_string())
            .with("divisions", &divisions_text(&[division]))
    };
    // 4 x 50,001 = 200,004: the first total beyond 200,000 with four equal spans.
    check_expectation(
        "200,004 positions",
        &at(50_001, 1),
        &Expect::Limit("positions"),
    );
    // The combined pair: 10,000 bars of 4/4 with division 6 is 240,000.
    check_expectation(
        "10,000 bars, division 6",
        &Doc::standard()
            .with("barCount", "10000")
            .with("divisions", "[6]"),
        &Expect::Limit("positions"),
    );
    // A refusal builds no positions, so the finest division across the largest
    // range is refused at once. At one beat a minute every span is millions of
    // frames, so division 1,000,000 is available in all four spans.
    check_expectation(
        "10,000 bars, division 1,000,000 at one beat a minute",
        &at(1_000_000, 10_000).with("tempo.value", "\"1\""),
        &Expect::Limit("positions"),
    );
}

#[test]
fn no_panic_the_position_limit_itself_is_accepted() {
    // 10,000 bars of 4/4 with division 5: 4 x 5 x 10,000 = exactly 200,000.
    let doc = Doc::standard()
        .with("barCount", "10000")
        .with("divisions", "[5]");
    let outcome = run_decoded("exactly 200,000 positions", doc.json().as_bytes());
    let result = outcome.expect("exactly 200,000 positions is accepted");
    assert_eq!(result.positions.len(), 200_000);
}

#[test]
fn no_panic_boundary_table_version_and_vocabulary() {
    let cases = [
        (
            "version 99",
            Doc::standard().with("version", "\"99\""),
            Expect::Rule(ErrorCode::InvalidField, "version-format"),
        ),
        (
            "version 0.1.0",
            Doc::standard().with("version", "\"0.1.0\""),
            Expect::Rule(ErrorCode::InvalidField, "version-format"),
        ),
        (
            "version 99.0",
            Doc::standard().with("version", "\"99.0\""),
            Expect::Rule(ErrorCode::UnsupportedVersion, ""),
        ),
        (
            "a counted note that does not exist",
            Doc::standard().with("tempo.note", "\"sixty-fourth\""),
            Expect::Rule(ErrorCode::InvalidField, "allowed-value"),
        ),
        (
            "a frame rounding that does not exist",
            Doc::standard().with("frameRounding", "\"floor\""),
            Expect::Rule(ErrorCode::InvalidField, "allowed-value"),
        ),
        (
            "frame rounding nearest",
            Doc::standard().with("frameRounding", "\"nearest\""),
            Expect::Accepted,
        ),
        (
            "a dotted counted note",
            Doc::standard().with("tempo.dotted", "true"),
            Expect::Accepted,
        ),
    ];
    for (label, doc, expect) in &cases {
        // `unsupported-version` has no rule; check its code on its own.
        if let Expect::Rule(ErrorCode::UnsupportedVersion, _) = expect {
            let outcome = run_decoded(label, doc.json().as_bytes());
            assert_eq!(error_of(&outcome).code, ErrorCode::UnsupportedVersion);
        } else {
            check_expectation(label, doc, expect);
        }
    }
}

// ---------------------------------------------------------------------------
// The typed path
// ---------------------------------------------------------------------------

fn standard_typed() -> TypedGridRequest {
    TypedGridRequest {
        version: "0.1".to_owned(),
        changes: Vec::new(),
        tempo: TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        },
        meter: TypedMeter {
            numerator: 4,
            denominator: 4,
        },
        beat_grouping: vec![1, 1, 1, 1],
        sample_rate: 48_000,
        start_bar: 1,
        bar_count: 1,
        divisions: vec![2, 3],
        frame_rounding: FrameRounding::Off,
    }
}

fn note_word(note: CountedNote) -> &'static str {
    match note {
        CountedNote::Whole => "whole",
        CountedNote::Half => "half",
        CountedNote::Quarter => "quarter",
        CountedNote::Eighth => "eighth",
        CountedNote::Sixteenth => "sixteenth",
        CountedNote::ThirtySecond => "thirty-second",
    }
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The wire request that means the same as a typed request.
fn typed_as_json(request: &TypedGridRequest) -> String {
    let dotted = if request.tempo.dotted {
        ",\"dotted\":true"
    } else {
        ""
    };
    let rounding = if request.frame_rounding == FrameRounding::Nearest {
        ",\"frameRounding\":\"nearest\""
    } else {
        ""
    };
    format!(
        "{{\"version\":{},\"tempo\":{{\"value\":{},\"note\":\"{}\"{dotted}}},\"meter\":{{\"numerator\":{},\"denominator\":{}}},\"beatGrouping\":{},\"sampleRate\":{},\"startBar\":{},\"barCount\":{},\"divisions\":{}{rounding}}}",
        json_string(&request.version),
        json_string(&request.tempo.value),
        note_word(request.tempo.note),
        request.meter.numerator,
        request.meter.denominator,
        divisions_text(&request.beat_grouping),
        request.sample_rate,
        request.start_bar,
        request.bar_count,
        divisions_text(&request.divisions),
    )
}

/// Runs a typed request, and the same request as JSON, and demands one outcome
/// and the same outcome on both paths.
fn run_both(label: &str, request: &TypedGridRequest) -> Result<GridResult, ContractError> {
    let typed = run_typed(label, request);
    let json = typed_as_json(request);
    let decoded = run_decoded(label, json.as_bytes());
    assert!(
        typed == decoded,
        "{label}: the typed and the decoded path differ\ntyped:   {:?}\ndecoded: {:?}\nrequest: {request:?}",
        typed.as_ref().map(|r| r.positions.len()),
        decoded.as_ref().map(|r| r.positions.len()),
    );
    typed
}

#[test]
fn no_panic_typed_seeded_valid_requests_equal_their_decoded_form() {
    let mut rng = Rng::new(SEED ^ 5);
    for case in 0..600 {
        let doc = valid_doc(&mut rng);
        let json = doc.json();
        let request = timetravel_contract::decode_request(json.as_bytes()).expect("valid");
        let typed = TypedGridRequest {
            version: "0.1".to_owned(),
            changes: Vec::new(),
            tempo: TypedTempo {
                value: request.tempo.value.clone(),
                note: match request.tempo.note.as_str() {
                    "whole" => CountedNote::Whole,
                    "half" => CountedNote::Half,
                    "quarter" => CountedNote::Quarter,
                    "eighth" => CountedNote::Eighth,
                    "sixteenth" => CountedNote::Sixteenth,
                    _ => CountedNote::ThirtySecond,
                },
                dotted: request.tempo.dotted,
            },
            meter: TypedMeter {
                numerator: request.meter.numerator.to_u64().expect("small"),
                denominator: request.meter.denominator.to_u64().expect("small"),
            },
            beat_grouping: request
                .beat_grouping
                .iter()
                .map(|n| n.to_u64().expect("small"))
                .collect(),
            sample_rate: request.sample_rate.to_u64().expect("small"),
            start_bar: i64::try_from(request.start_bar.to_i128().expect("small")).expect("small"),
            bar_count: request.bar_count.to_u64().expect("small"),
            divisions: request
                .divisions
                .iter()
                .map(|n| n.to_u64().expect("small"))
                .collect(),
            frame_rounding: if request.frame_rounding.is_some() {
                FrameRounding::Nearest
            } else {
                FrameRounding::Off
            },
        };
        let outcome = run_both(
            &format!("typed valid #{case} (seed 0x{:016x})", SEED ^ 5),
            &typed,
        );
        assert!(outcome.is_ok(), "typed valid #{case}: {json}");
    }
}

#[test]
fn no_panic_typed_extreme_values_in_every_field_one_outcome_on_both_paths() {
    const EXTREMES: [u64; 9] = [
        0,
        1,
        2,
        32,
        33,
        1_000_000,
        1_000_001,
        u64::MAX - 1,
        u64::MAX,
    ];
    let mut cases = 0;
    for value in EXTREMES {
        let mut variants: Vec<(&str, TypedGridRequest)> = Vec::new();
        let mut set = |name: &'static str, change: &dyn Fn(&mut TypedGridRequest)| {
            let mut request = standard_typed();
            change(&mut request);
            variants.push((name, request));
        };
        set("numerator", &|r| r.meter.numerator = value);
        set("denominator", &|r| r.meter.denominator = value);
        set("sample rate", &|r| r.sample_rate = value);
        set("start bar", &|r| {
            r.start_bar = i64::try_from(value).unwrap_or(i64::MAX);
        });
        set("bar count (no divisions)", &|r| {
            r.bar_count = value;
            r.divisions = Vec::new();
        });
        set("a division", &|r| r.divisions = vec![value]);
        set("a grouping entry", &|r| r.beat_grouping = vec![value]);
        set("two grouping entries", &|r| {
            r.beat_grouping = vec![value, value];
        });
        set("grouping entries around the numerator", &|r| {
            r.meter.numerator = 4;
            r.beat_grouping = vec![value, 4_u64.saturating_sub(value.min(4))];
        });
        for (name, request) in variants {
            // One outcome, and the same one on both paths; which values are
            // accepted is the job of the boundary tables.
            let _ = run_both(&format!("typed extreme {name} = {value}"), &request);
            cases += 1;
        }
    }
    assert!(cases > 70, "{cases}");
}

#[test]
fn no_panic_typed_two_grouping_entries_of_the_largest_value_are_compared_not_added() {
    let mut request = standard_typed();
    request.beat_grouping = vec![u64::MAX, u64::MAX];
    let outcome = run_both("two u64::MAX grouping entries", &request);
    let error = error_of(&outcome);
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.rule.as_deref(), Some("grouping-sum"));
    request.beat_grouping = vec![u64::MAX; 1_000];
    let outcome = run_both("1,000 grouping entries of u64::MAX", &request);
    assert_eq!(error_of(&outcome).rule.as_deref(), Some("grouping-sum"));
}

#[test]
fn no_panic_typed_every_limit_at_and_one_beyond() {
    let check =
        |label: &str, change: &dyn Fn(&mut TypedGridRequest), expect: Result<(), &'static str>| {
            let mut request = standard_typed();
            change(&mut request);
            let outcome = run_both(label, &request);
            match expect {
                Ok(()) => assert!(outcome.is_ok(), "{label}: {:?}", outcome.err()),
                Err(name) => assert_eq!(
                    limit_name(error_of(&outcome)),
                    Some(name),
                    "{label}: {:?}",
                    outcome.as_ref().err()
                ),
            }
        };
    check("sample rate at", &|r| r.sample_rate = 1_000_000, Ok(()));
    check(
        "sample rate beyond",
        &|r| r.sample_rate = 1_000_001,
        Err("sample-rate"),
    );
    check("start bar at", &|r| r.start_bar = 1_000_000, Ok(()));
    check(
        "start bar beyond",
        &|r| r.start_bar = 1_000_001,
        Err("start-bar"),
    );
    check(
        "bar count at",
        &|r| {
            r.bar_count = 10_000;
            r.divisions = Vec::new();
        },
        Ok(()),
    );
    check(
        "bar count beyond",
        &|r| r.bar_count = 10_001,
        Err("bar-count"),
    );
    check("64 divisions", &|r| r.divisions = vec![2; 64], Ok(()));
    check(
        "65 divisions",
        &|r| r.divisions = vec![2; 65],
        Err("divisions-per-request"),
    );
    check("division at", &|r| r.divisions = vec![1_000_000], Ok(()));
    check(
        "division beyond",
        &|r| r.divisions = vec![1_000_001],
        Err("division"),
    );
    check(
        "tempo whole digits at",
        &|r| r.tempo.value = "123456".to_owned(),
        Ok(()),
    );
    check(
        "tempo whole digits beyond",
        &|r| r.tempo.value = "1234567".to_owned(),
        Err("tempo-whole-digits"),
    );
    check(
        "tempo decimal digits beyond",
        &|r| r.tempo.value = "1.1234567".to_owned(),
        Err("tempo-decimal-digits"),
    );
    check(
        "positions beyond (division 6, 10,000 bars)",
        &|r| {
            r.bar_count = 10_000;
            r.divisions = vec![6];
        },
        Err("positions"),
    );
}

#[test]
fn no_panic_typed_versions_and_garbage_tempo_text() {
    for version in [
        "", "0", "0.1", "0.1 ", " 0.1", "0.10", "00.1", "0.1.0", "99", "99.0", "1.0", "-0.1",
        "0.-1", "٠.١", "0,1", "\u{0}", "é", "0.1\n",
    ] {
        let mut request = standard_typed();
        request.version = version.to_owned();
        let _ = run_both(&format!("typed version {version:?}"), &request);
    }
    let mut rng = Rng::new(SEED ^ 6);
    const ALPHABET: [char; 22] = [
        '0', '1', '2', '9', '.', '.', '-', '+', 'e', 'E', ' ', '\t', '\n', ',', '/', '"', '\\',
        'é', '٣', '\u{0}', '१', 'x',
    ];
    for case in 0..1_500 {
        let length = rng.below(24);
        let text: String = (0..length).map(|_| rng.pick(&ALPHABET)).collect();
        let mut request = standard_typed();
        request.tempo.value = text.clone();
        let _ = run_both(
            &format!(
                "typed tempo text #{case} {text:?} (seed 0x{:016x})",
                SEED ^ 6
            ),
            &request,
        );
    }
}

#[test]
fn no_panic_typed_random_requests_from_the_whole_value_space() {
    let mut rng = Rng::new(SEED ^ 7);
    const SMALL: [u64; 12] = [0, 1, 2, 3, 4, 6, 7, 8, 16, 32, 33, 64];
    for case in 0..1_500 {
        let divisions: Vec<u64> = (0..rng.below(70))
            .map(|_| match rng.below(10) {
                0 => rng.pick(&[0, 1_000_000, 1_000_001, u64::MAX]),
                _ => rng.between(1, 24),
            })
            .collect();
        let request = TypedGridRequest {
            changes: Vec::new(),
            version: rng
                .pick(&["0.1", "0.1", "0.1", "0.1", "99.0", "99", ""])
                .to_owned(),
            tempo: TypedTempo {
                value: rng
                    .pick(&["120", "90.5", "0120", "1234567", "0", "x", "20", "400"])
                    .to_owned(),
                note: rng.pick(&[
                    CountedNote::Whole,
                    CountedNote::Half,
                    CountedNote::Quarter,
                    CountedNote::Eighth,
                    CountedNote::Sixteenth,
                    CountedNote::ThirtySecond,
                ]),
                dotted: rng.coin(),
            },
            meter: TypedMeter {
                numerator: rng.pick(&SMALL),
                denominator: rng.pick(&SMALL),
            },
            beat_grouping: (0..rng.below(6))
                .map(|_| match rng.below(8) {
                    0 => u64::MAX,
                    _ => rng.pick(&SMALL),
                })
                .collect(),
            sample_rate: rng.pick(&[0, 1, 44_100, 48_000, 1_000_000, 1_000_001, u64::MAX]),
            start_bar: rng.pick(&[0, 1, 2, 500, 1_000_000, 1_000_001, i64::MAX]),
            bar_count: rng.pick(&[0, 1, 2, 3, 4, 10_001, u64::MAX]),
            divisions,
            frame_rounding: if rng.coin() {
                FrameRounding::Nearest
            } else {
                FrameRounding::Off
            },
        };
        let _ = run_both(
            &format!("typed random #{case} (seed 0x{:016x})", SEED ^ 7),
            &request,
        );
    }
}

#[test]
fn no_panic_the_same_request_gives_the_same_outcome_every_time() {
    let mut rng = Rng::new(SEED ^ 8);
    for case in 0..100 {
        let json = valid_doc(&mut rng).json();
        let first = run_decoded(&format!("repeat #{case}"), json.as_bytes());
        let second = run_decoded(&format!("repeat #{case}"), json.as_bytes());
        assert!(first == second, "repeat #{case}: {json}");
    }
}
