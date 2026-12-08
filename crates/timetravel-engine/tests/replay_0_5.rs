//! Contract 0.5 replays the frozen 0.4 record with the version rewritten.
//!
//! Every request of `fixtures/compat/outcomes-0-4.tsv` that names `"version":"0.4"`
//! is sent again naming `"0.5"`. None of them writes a ratio tempo, so the answer
//! must be the recorded 0.4 answer with only the version it names changed: the
//! 0.5 answer, with `"version":"0.5"` written back as `"0.4"`, is compared with the
//! record (an error by exact text, a result by byte length and SHA-256).
//!
//! The record and the generated requests are read, never rewritten. Four requests
//! are outside the replay, listed below by label.

use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::encode_answer_outcome;
use timetravel_contract::fixtures::{parse_operation_example, parse_raw_input_case};
use timetravel_engine::api::answer_any_encoded;

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;
use compat_sha256::sha256_hex;

const OPERATIONS: [&str; 5] = ["window", "count", "phase", "unphase", "coincidence"];
const GENERATED_PER_OPERATION: usize = 80;

/// The requests of the record the replay leaves out, by label: the three that
/// name an operation their own version did not recognise (the request names 0.1,
/// 0.2 or 0.3, not 0.4, so there is no 0.4 to rewrite) and the one with an
/// unsupported version. The own-version replay in `compat_0_5.rs` covers all four.
const NOT_REPLAYED: [&str; 4] = [
    "raw/operation-count-in-0-1-request",
    "raw/operation-phase-in-0-2-request",
    "raw/operation-window-in-0-3-request",
    "raw/version-99-0",
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    let path = root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

struct Line {
    label: String,
    kind: String,
    length: usize,
    digest: String,
    text: Option<String>,
}

fn record() -> Vec<Line> {
    read("fixtures/compat/outcomes-0-4.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            Line {
                label: columns[0].to_owned(),
                kind: columns[1].to_owned(),
                length: columns[2].parse().expect("a length"),
                digest: columns[3].to_owned(),
                text: columns.get(4).map(|text| (*text).to_owned()),
            }
        })
        .collect()
}

/// The bytes the surfaces received for a label of the record.
fn input_of(label: &str, generated: &[&str]) -> Vec<u8> {
    let parts: Vec<&str> = label.split('/').collect();
    match parts.as_slice() {
        ["op", folder, name] => {
            let text = read(&format!("fixtures/{folder}/{name}.json"));
            parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .request
                .into_bytes()
        }
        ["raw", name] => {
            let text = read(&format!("fixtures/raw/{name}.json"));
            parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{label}: {error:?}"))
                .input
                .to_bytes()
        }
        ["gen", operation, number] => {
            let index = OPERATIONS
                .iter()
                .position(|name| name == operation)
                .expect("an operation");
            let number: usize = number.parse().expect("a number");
            generated[index * GENERATED_PER_OPERATION + number - 1]
                .as_bytes()
                .to_vec()
        }
        _ => panic!("a label of the record: {label}"),
    }
}

const OLD: &str = r#""version":"0.4""#;
const NEW: &str = r#""version":"0.5""#;

#[test]
fn the_frozen_0_4_record_replays_at_0_5_with_only_the_version_changed() {
    let generated_text = read("fixtures/compat/generated-0-4.jsonl");
    let generated: Vec<&str> = generated_text.lines().collect();
    assert_eq!(generated.len(), OPERATIONS.len() * GENERATED_PER_OPERATION);
    let record = record();
    assert_eq!(record.len(), 73 + 39 + generated.len());
    let mut replayed = 0;
    for line in &record {
        if NOT_REPLAYED.contains(&line.label.as_str()) {
            continue;
        }
        let input = String::from_utf8(input_of(&line.label, &generated))
            .unwrap_or_else(|_| panic!("{}: a UTF-8 request", line.label));
        assert_eq!(
            input.matches(OLD).count(),
            1,
            "{}: the request names 0.4 exactly once",
            line.label
        );
        let live = encode_answer_outcome(&answer_any_encoded(input.replace(OLD, NEW).as_bytes()));
        let back = live.replace(NEW, OLD);
        if line.kind == "error" {
            assert_eq!(
                Some(&back),
                line.text.as_ref(),
                "{}: the 0.5 error differs from the record",
                line.label
            );
        } else {
            assert_eq!(back.len(), line.length, "{}", line.label);
            assert_eq!(sha256_hex(back.as_bytes()), line.digest, "{}", line.label);
        }
        replayed += 1;
    }
    assert_eq!(replayed, record.len() - NOT_REPLAYED.len());
}
