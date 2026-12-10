//! The frozen 0.4 baseline for contract 0.5 (B1, U0).
//!
//! `fixtures/compat/outcomes-0-4.tsv` records what the **unchanged 0.4 build**
//! (source commit `448c679`) answered to every request the five operations that
//! 0.4 added know:
//!
//! * the 73 operation fixtures 0.4 added (31 `window`, 13 `count`, 12 `phase`,
//!   6 `unphase`, 11 `coincidence`);
//! * the 38 raw cases 0.4 added, and `version-99-0` in its 0.4 form (the
//!   unsupported-version answer lists `0.1` to `0.4`);
//! * seeded generated `window`, `count`, `phase`, `unphase` and `coincidence`
//!   requests, whose texts are kept in `fixtures/compat/generated-0-4.jsonl`.
//!
//! It does not re-answer the 0.1, 0.2 and 0.3 lists: the 0.4 build already
//! answered every line of those records as recorded (`compat_0_4.rs`), so a later
//! build that matches those records and this one matches the 0.4 build on every
//! request the project knows.
//!
//! The record is immutable by construction, as the earlier records are:
//!
//! * it is written once, by [`capture_outcomes_0_4`], which calls only the 0.4
//!   build's `answer_any_encoded` and `encode_answer_outcome`;
//! * the capture refuses to run unless the four `src` folders of the contract,
//!   engine, CLI and bridge crates are the very trees recorded below, and it
//!   refuses to overwrite a file that exists;
//! * [`baseline_is_the_frozen_0_4_capture`] checks the header, the generated
//!   requests, the data lines and the labels, and
//!   [`the_0_4_record_keeps_its_hashes`] checks the SHA-256 of both files. No other
//!   test or tool writes the files.
//!
//! The file is tab-separated, one case per line, after the header lines that
//! start with `#`:
//!
//! ```text
//! label <TAB> kind <TAB> byte length <TAB> SHA-256 [<TAB> the full text of an error]
//! ```
//!
//! `kind` is `window-result`, `count-result`, `phase-result`, `unphase-result`,
//! `coincidence-result` or `error`. The length and the digest are those of the
//! exact response text, no trailing newline. An error is small, so its text is
//! kept whole; a result is kept as its digest only.
//!
//! Capture, once, on the unchanged tree (release mode, with a time limit):
//!
//! ```text
//! cargo test --release -p timetravel-engine --locked --test compat_0_5 -- --ignored --exact capture_outcomes_0_4
//! ```
//!
//! The later release replays this record with a documented exception only for the
//! unsupported-version answers, which list one more version; the data files are
//! never edited.

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use timetravel_contract::encode_answer_outcome;
use timetravel_contract::fixtures::{parse_operation_example, parse_raw_input_case};
use timetravel_engine::api::answer_any_encoded;

use compat_sha256::sha256_hex;

// ---- what the baseline was captured from ------------------------------------------------

/// The commit of the unchanged source the baseline comes from. Later commits on
/// the branch add only this test, the record and documents.
const COMMIT: &str = "448c679fcade267248aaba2f42d920321aed285f";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "fb0b750d2ca06b35d3100134935852b22f5cfea5",
    ),
    (
        "crates/timetravel-engine/src",
        "76779853e4f3e418f641bdf013d4a798b26dce0b",
    ),
    (
        "crates/timetravel-cli/src",
        "6ef5222ee09d57f139503eb310378f8758b3e953",
    ),
    (
        "crates/timetravel-bridge/src",
        "575154530edd8956600a57ee3e50284e16b06803",
    ),
];

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-4.tsv";
const GENERATED_PATH: &str = "fixtures/compat/generated-0-4.jsonl";

/// The seed of the generated requests (SplitMix64).
const SEED: u64 = 0x0005_2026_1208_0001;

/// How many requests of each of the five operations are generated.
const GENERATED_PER_OPERATION: usize = 80;

/// The five operations 0.4 added, in file order.
const OPERATIONS: [&str; 5] = ["window", "count", "phase", "unphase", "coincidence"];

/// The 73 operation fixtures 0.4 added: the folders of `fixtures/` that hold them.
const OPERATION_FOLDERS: [(&str, usize); 5] = [
    ("window", 31),
    ("count", 13),
    ("phase", 12),
    ("unphase", 6),
    ("coincidence", 11),
];

/// The 38 raw cases that contract 0.4 added to `fixtures/raw/`.
const RAW_ADDED_FOR_0_4: [&str; 38] = [
    "coincidence-count-negative",
    "coincidence-count-over-limit",
    "coincidence-no-cycles",
    "coincidence-period-beyond-bound",
    "coincidence-point-beyond-the-last-bar",
    "coincidence-too-many-cycles",
    "coincidence-unit-mix",
    "coincidence-zero-cycle",
    "count-beyond-the-endpoint-nearest-frame",
    "count-beyond-the-endpoint-time",
    "count-with-frame-rounding",
    "grid-0-4-error-carries-0-4",
    "operation-count-in-0-1-request",
    "operation-not-in-0-4",
    "operation-phase-in-0-2-request",
    "operation-window-in-0-3-request",
    "phase-cycle-index-beyond-bound",
    "phase-instant-beyond-the-last-bar",
    "phase-instant-item-form",
    "phase-negative-cycle",
    "phase-unit-not-allowed",
    "phase-zero-cycle",
    "unphase-bar-beyond-the-limit",
    "unphase-before-origin",
    "unphase-cycle-plus-sign",
    "unphase-missing-phase",
    "unphase-phase-negative",
    "unphase-phase-one",
    "window-5001-bars-over-the-cap",
    "window-assign-not-allowed",
    "window-beyond-the-endpoint-fractional-end",
    "window-beyond-the-endpoint-nearest-frame",
    "window-beyond-the-endpoint-time",
    "window-control-grid-for-the-bar-is-refused",
    "window-end-before-first",
    "window-first-frame-sign",
    "window-one-beyond-the-positions-limit",
    "window-with-grid-field",
];

/// The raw case whose answer changes in 0.5 (the supported list); in the record
/// it holds the 0.4 answer.
const VERSION_99_0: &str = "version-99-0";

/// The share of generated requests of each operation that must give a result.
const MINIMUM_RESULT_PERCENT: usize = 90;

// ---- the repository ----------------------------------------------------------------------

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_text(relative: &str) -> String {
    let path = workspace_root().join(relative);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// The files with the extension `json` in a fixture folder, sorted by name.
fn json_files(folder: &str) -> Vec<(String, String)> {
    let directory = workspace_root().join(folder);
    let mut files: Vec<(String, PathBuf)> = fs::read_dir(&directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a UTF-8 file name")
                .to_owned();
            (stem, path)
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|(stem, path)| {
            let text = fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
            (stem, text)
        })
        .collect()
}

// ---- the generated requests --------------------------------------------------------------

/// SplitMix64: a small, fixed generator, so the same seed always gives the same requests.
struct Generator(u64);

impl Generator {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut value = self.0;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        value ^ (value >> 31)
    }

    /// A number in `0..bound`.
    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[usize::try_from(self.below(items.len() as u64)).expect("a small index")]
    }
}

/// One timeline: its four fields as JSON text and its number of spans per bar.
struct Timeline {
    fields: &'static str,
    spans: u64,
}

const TIMELINES: [Timeline; 6] = [
    Timeline {
        fields: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#,
        spans: 4,
    },
    Timeline {
        fields: r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":44100"#,
        spans: 4,
    },
    Timeline {
        fields: r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":48000"#,
        spans: 3,
    },
    Timeline {
        fields: r#""tempo":{"value":"133.3","note":"quarter"},"meter":{"numerator":3,"denominator":4},"beatGrouping":[1,1,1],"sampleRate":48000"#,
        spans: 3,
    },
    Timeline {
        fields: r#""tempo":{"value":"90","note":"eighth"},"meter":{"numerator":6,"denominator":8},"beatGrouping":[3,3],"sampleRate":96000"#,
        spans: 2,
    },
    Timeline {
        fields: r#""tempo":{"value":"128","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[2,2,3],"sampleRate":44100"#,
        spans: 3,
    },
];

const UNITS: [&str; 5] = ["frames", "seconds", "whole-notes", "bars", "spans"];

fn fraction_text(numerator: u64, denominator: u64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

/// A coordinate in one of `bars` bars starting at `first_bar`.
fn coordinate_text(generator: &mut Generator, spans: u64, first_bar: u64, bars: u64) -> String {
    let denominator = 2 + generator.below(12);
    let numerator = generator.below(denominator);
    let span = 1 + generator.below(spans);
    let bar = first_bar + generator.below(bars);
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{}}}"#,
        fraction_text(numerator, denominator)
    )
}

fn assign_text(generator: &mut Generator) -> &'static str {
    match generator.below(3) {
        0 => "",
        1 => r#","assign":"time""#,
        _ => r#","assign":"nearest-frame""#,
    }
}

/// A `window` or a `count` request: a frame range and one to three divisions.
fn generated_window(generator: &mut Generator, operation: &str, longest: u64) -> String {
    let timeline = generator.pick(&TIMELINES);
    let first = generator.below(3_000_000);
    let end = first + 1 + generator.below(longest);
    let divisions: Vec<String> = (0..1 + generator.below(3))
        .map(|_| (1 + generator.below(11)).to_string())
        .collect();
    format!(
        r#"{{"version":"0.4","operation":"{operation}",{},"window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}},"divisions":[{}]{}}}"#,
        timeline.fields,
        divisions.join(","),
        assign_text(generator),
    )
}

/// One cycle length of a `phase` or `unphase` request, in a unit that keeps it
/// short enough to be placed in the timeline.
fn cycle_length_text(generator: &mut Generator) -> String {
    let unit = *generator.pick(&UNITS);
    let (numerator, denominator) = match unit {
        "frames" => (1 + generator.below(100_000), 1 + generator.below(3)),
        "spans" => {
            let denominator = 1 + generator.below(4);
            (1 + generator.below(8 * denominator), denominator)
        }
        _ => {
            let denominator = 1 + generator.below(8);
            (1 + generator.below(2 * denominator), denominator)
        }
    };
    format!(
        r#"{{"amount":{},"unit":"{unit}"}}"#,
        fraction_text(numerator, denominator)
    )
}

fn anchor_text(generator: &mut Generator, spans: u64, first_bar: u64, bars: u64) -> String {
    let coordinate = coordinate_text(generator, spans, first_bar, bars);
    format!(r#","anchor":{{"coordinate":{coordinate}}}"#)
}

fn generated_phase(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let points: Vec<String> = (0..1 + generator.below(5))
        .map(|_| {
            if generator.below(4) == 0 {
                let denominator = 1 + generator.below(12);
                let numerator = generator.below(denominator * 40);
                format!(r#"{{"seconds":{}}}"#, fraction_text(numerator, denominator))
            } else {
                format!(
                    r#"{{"coordinate":{}}}"#,
                    coordinate_text(generator, timeline.spans, 1, 300)
                )
            }
        })
        .collect();
    let anchor = if generator.below(2) == 0 {
        anchor_text(generator, timeline.spans, 1, 5)
    } else {
        String::new()
    };
    format!(
        r#"{{"version":"0.4","operation":"phase",{},"cycleLength":{},"points":[{}]{anchor}}}"#,
        timeline.fields,
        cycle_length_text(generator),
        points.join(","),
    )
}

fn generated_unphase(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let items: Vec<String> = (0..1 + generator.below(4))
        .map(|_| {
            let magnitude = generator.below(61);
            let cycle = if magnitude > 0 && generator.below(4) == 0 {
                format!("-{}", magnitude.min(20))
            } else {
                magnitude.to_string()
            };
            let denominator = 1 + generator.below(12);
            format!(
                r#"{{"cycle":"{cycle}","phase":{}}}"#,
                fraction_text(generator.below(denominator), denominator)
            )
        })
        .collect();
    // An anchor far enough into the timeline that a negative cycle stays inside it.
    let anchor = anchor_text(generator, timeline.spans, 50, 250);
    format!(
        r#"{{"version":"0.4","operation":"unphase",{},"cycleLength":{}{anchor},"items":[{}]}}"#,
        timeline.fields,
        cycle_length_text(generator),
        items.join(","),
    )
}

fn generated_coincidence(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let unit = *generator.pick(&UNITS);
    let lengths: Vec<String> = (0..1 + generator.below(3))
        .map(|_| {
            let (numerator, denominator) = match unit {
                "frames" => (100 * (1 + generator.below(120)), 1),
                "spans" => (1 + generator.below(6), 1 + generator.below(3)),
                "bars" => (1 + generator.below(8), 2 + generator.below(7)),
                _ => (1 + generator.below(4), 1 + generator.below(8)),
            };
            format!(
                r#"{{"amount":{},"unit":"{unit}"}}"#,
                fraction_text(numerator, denominator)
            )
        })
        .collect();
    let count = if generator.below(2) == 0 {
        format!(r#","count":{}"#, generator.below(7))
    } else {
        String::new()
    };
    let anchor = if generator.below(3) == 0 {
        anchor_text(generator, timeline.spans, 1, 20)
    } else {
        String::new()
    };
    let rounding = if generator.below(3) == 0 {
        r#","frameRounding":"nearest""#
    } else {
        ""
    };
    format!(
        r#"{{"version":"0.4","operation":"coincidence",{},"cycleLengths":[{}]{count}{anchor}{rounding}}}"#,
        timeline.fields,
        lengths.join(","),
    )
}

/// The generated requests, in file order: all of one operation, then the next.
fn generated_requests() -> Vec<(String, String)> {
    let mut generator = Generator(SEED);
    let mut requests = Vec::new();
    for operation in OPERATIONS {
        for number in 1..=GENERATED_PER_OPERATION {
            let text = match operation {
                "window" => generated_window(&mut generator, operation, 30_000),
                "count" => generated_window(&mut generator, operation, 400_000),
                "phase" => generated_phase(&mut generator),
                "unphase" => generated_unphase(&mut generator),
                _ => generated_coincidence(&mut generator),
            };
            requests.push((format!("gen/{operation}/{number}"), text));
        }
    }
    requests
}

fn generated_file_text(requests: &[(String, String)]) -> String {
    let mut text = String::new();
    for (_, request) in requests {
        text.push_str(request);
        text.push('\n');
    }
    text
}

// ---- the cases ---------------------------------------------------------------------------

/// One request the baseline answers: its label and the bytes the surfaces receive.
struct Case {
    label: String,
    input: Vec<u8>,
}

/// The operation fixtures of the five folders; each holds exactly the number of
/// files expected.
fn operation_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (folder, expected_count) in OPERATION_FOLDERS {
        let files = json_files(&format!("fixtures/{folder}"));
        assert_eq!(files.len(), expected_count, "the {folder} fixtures");
        for (name, text) in files {
            let example =
                parse_operation_example(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            cases.push(Case {
                label: format!("op/{folder}/{name}"),
                input: example.request.into_bytes(),
            });
        }
    }
    cases
}

/// The raw cases 0.4 added, and `version-99-0`, sorted by name.
fn raw_cases() -> Vec<Case> {
    let files = json_files("fixtures/raw");
    let mut names: Vec<&str> = RAW_ADDED_FOR_0_4.to_vec();
    names.push(VERSION_99_0);
    names.sort_unstable();
    names
        .into_iter()
        .map(|name| {
            let (_, text) = files
                .iter()
                .find(|(stem, _)| stem == name)
                .unwrap_or_else(|| panic!("fixtures/raw has no {name}"));
            let case =
                parse_raw_input_case(text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            Case {
                label: format!("raw/{name}"),
                input: case.input.to_bytes(),
            }
        })
        .collect()
}

fn generated_cases() -> Vec<Case> {
    generated_requests()
        .into_iter()
        .map(|(label, request)| Case {
            label,
            input: request.into_bytes(),
        })
        .collect()
}

/// Every case of the record, in file order.
fn all_cases() -> Vec<Case> {
    let mut cases = operation_cases();
    cases.extend(raw_cases());
    cases.extend(generated_cases());
    cases
}

/// The number of cases: 73 operation fixtures, 39 raw cases, and the generated requests.
const CASE_COUNT: usize = 73 + 39 + OPERATIONS.len() * GENERATED_PER_OPERATION;

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header(generated_digest: &str) -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.4 baseline (contract 0.5, B1). Never rewritten.".to_owned(),
        format!("# commit: {COMMIT}"),
    ];
    for (folder, tree) in SOURCE_TREES {
        header.push(format!("# tree {folder}: {tree}"));
    }
    header.push(format!("# cases: {CASE_COUNT}"));
    header.push(format!(
        "# generated requests: {GENERATED_PATH} (SplitMix64 seed {SEED:#x}, {GENERATED_PER_OPERATION} each of window, count, phase, unphase and coincidence), SHA-256 {generated_digest}"
    ));
    header.push(
        "# columns: label, kind (window-result, count-result, phase-result, unphase-result, coincidence-result or error), byte length of the response text, SHA-256 of it, and for an error the full text"
            .to_owned(),
    );
    header
}

// ---- git, for the capture's guards -------------------------------------------------------

fn git(arguments: &[&str]) -> (bool, String) {
    let output = Command::new("git")
        .arg("-C")
        .arg(workspace_root())
        .args(arguments)
        .output()
        .unwrap_or_else(|error| panic!("git {arguments:?}: {error}"));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
    )
}

/// Refuses unless the sources are the unchanged ones the constants name.
fn require_unchanged_sources() {
    let (clean, _) = git(&["diff", "--quiet", "HEAD", "--", "crates"]);
    assert!(
        clean,
        "the capture runs only on the unchanged tree: `git diff --quiet HEAD -- crates` shows a change"
    );
    for (folder, tree) in SOURCE_TREES {
        let (ok, found) = git(&["rev-parse", &format!("HEAD:{folder}")]);
        assert!(ok, "git could not read the tree of {folder}");
        assert_eq!(
            found, tree,
            "the tree of {folder} is not the one the baseline records"
        );
        // A new, untracked file in a source folder is a source edit too.
        let (ok, status) = git(&[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            folder,
        ]);
        assert!(ok && status.is_empty(), "{folder} has changes: {status}");
    }
}

// ---- the capture -------------------------------------------------------------------------

/// The kinds of result a line can hold.
const RESULT_KINDS: [&str; 5] = [
    "window-result",
    "count-result",
    "phase-result",
    "unphase-result",
    "coincidence-result",
];

/// One line of the file for the answer to `input`. The answer is hashed here and
/// dropped, so no more than one answer is held at a time.
fn capture_line(label: &str, input: &[u8]) -> String {
    let text = encode_answer_outcome(&answer_any_encoded(input));
    assert!(
        !text.contains(['\t', '\n', '\r']),
        "{label}: the answer holds a raw tab or line break"
    );
    let digest = sha256_hex(text.as_bytes());
    for kind in RESULT_KINDS {
        if text.starts_with(&format!(r#"{{"kind":"{kind}""#)) {
            return format!("{label}\t{kind}\t{}\t{digest}", text.len());
        }
    }
    assert!(
        text.starts_with(r#"{"kind":"error""#),
        "{label}: neither a result nor an error"
    );
    format!("{label}\terror\t{}\t{digest}\t{text}", text.len())
}

/// Writes `fixtures/compat/outcomes-0-4.tsv` and `generated-0-4.jsonl` once, from
/// the unchanged 0.4 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-4.tsv and generated-0-4.jsonl once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_4 (release mode)"]
fn capture_outcomes_0_4() {
    let baseline_path = workspace_root().join(BASELINE_PATH);
    let generated_path = workspace_root().join(GENERATED_PATH);
    for path in [&baseline_path, &generated_path] {
        assert!(
            !path.exists(),
            "{} exists: the baseline is never overwritten",
            path.display()
        );
    }
    require_unchanged_sources();

    let requests = generated_requests();
    assert_eq!(requests.len(), OPERATIONS.len() * GENERATED_PER_OPERATION);
    let generated_text = generated_file_text(&requests);
    let generated_digest = sha256_hex(generated_text.as_bytes());

    let cases = all_cases();
    assert_eq!(cases.len(), CASE_COUNT, "the number of cases");
    let labels: Vec<&str> = cases.iter().map(|case| case.label.as_str()).collect();
    let unique: BTreeSet<&str> = labels.iter().copied().collect();
    assert_eq!(unique.len(), labels.len(), "labels are unique");

    let mut content = expected_header(&generated_digest).join("\n");
    content.push('\n');
    for case in &cases {
        content.push_str(&capture_line(&case.label, &case.input));
        content.push('\n');
    }

    // The sources must still be the unchanged ones after the run, and both files
    // are created only if they do not exist (create_new), never overwritten.
    require_unchanged_sources();
    for (path, text) in [
        (&generated_path, &generated_text),
        (&baseline_path, &content),
    ] {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        file.write_all(text.as_bytes())
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    }
}

// ---- the check on the committed file -----------------------------------------------------

/// The data lines of the baseline, split into their columns.
struct BaselineLine {
    label: String,
    kind: String,
    length: usize,
    digest: String,
    text: Option<String>,
}

fn parse_baseline(content: &str) -> (Vec<String>, Vec<BaselineLine>) {
    assert!(content.ends_with('\n'), "the baseline ends with a newline");
    let mut header = Vec::new();
    let mut lines = Vec::new();
    for line in content.lines() {
        if line.starts_with('#') {
            assert!(lines.is_empty(), "a header line after the data: {line}");
            header.push(line.to_owned());
            continue;
        }
        let columns: Vec<&str> = line.split('\t').collect();
        let label = columns.first().copied().unwrap_or_default().to_owned();
        let kind = columns.get(1).copied().unwrap_or_default();
        match (RESULT_KINDS.contains(&kind), kind, columns.len()) {
            (true, _, 4) | (_, "error", 5) => {}
            _ => panic!(
                "{label}: a line of kind {kind:?} with {} columns",
                columns.len()
            ),
        }
        lines.push(BaselineLine {
            label,
            kind: kind.to_owned(),
            length: columns[2]
                .parse()
                .unwrap_or_else(|_| panic!("{}: length {}", columns[0], columns[2])),
            digest: columns[3].to_owned(),
            text: columns.get(4).map(|text| (*text).to_owned()),
        });
    }
    (header, lines)
}

fn assert_digest_shape(line: &BaselineLine) {
    assert_eq!(
        line.digest.len(),
        64,
        "{}: a SHA-256 is 64 digits",
        line.label
    );
    assert!(
        line.digest
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
        "{}: lowercase hexadecimal digits",
        line.label
    );
    assert!(line.length > 0, "{}: an empty answer", line.label);
}

/// The text the dispatcher gives for a request: `answer_any_encoded` followed by
/// `encode_answer_outcome`, the entry the command line tool and the bridge call.
fn dispatcher_text(input: &[u8]) -> String {
    encode_answer_outcome(&answer_any_encoded(input))
}

/// Requires `text` to be the record's answer: the exact text for an error, the
/// byte length and the SHA-256 for a result. A mismatch names the label.
fn assert_is_baseline(line: &BaselineLine, text: &str) {
    if line.kind == "error" {
        let expected = line.text.as_deref().expect("an error line holds its text");
        assert_eq!(
            text, expected,
            "{}: the error text differs from the record",
            line.label
        );
    } else {
        assert_eq!(
            text.len(),
            line.length,
            "{}: the byte length of the result differs from the record",
            line.label
        );
        assert_eq!(
            sha256_hex(text.as_bytes()),
            line.digest,
            "{}: the SHA-256 of the result differs from the record",
            line.label
        );
    }
}

fn record() -> Vec<BaselineLine> {
    let (_, lines) = parse_baseline(&read_text(BASELINE_PATH));
    lines
}

#[test]
fn baseline_is_the_frozen_0_4_capture() {
    let generated_text = read_text(GENERATED_PATH);
    let generated_digest = sha256_hex(generated_text.as_bytes());
    let content = read_text(BASELINE_PATH);
    let (header, lines) = parse_baseline(&content);

    assert_eq!(
        header,
        expected_header(&generated_digest),
        "the header of {BASELINE_PATH} is not the one this test records"
    );
    assert_eq!(
        generated_text,
        generated_file_text(&generated_requests()),
        "{GENERATED_PATH} is not what the seed generates"
    );

    assert_eq!(lines.len(), CASE_COUNT, "the number of data lines");
    let labels: Vec<&str> = lines.iter().map(|line| line.label.as_str()).collect();
    let unique: BTreeSet<&str> = labels.iter().copied().collect();
    assert_eq!(unique.len(), labels.len(), "labels are unique");
    let expected: Vec<String> = all_cases().into_iter().map(|case| case.label).collect();
    assert_eq!(labels, expected, "the labels, in order");
    for line in &lines {
        assert_digest_shape(line);
    }
}

#[test]
fn baseline_0_4_holds_the_five_result_kinds_and_the_four_version_answer() {
    let lines = record();
    for kind in RESULT_KINDS {
        assert!(
            lines.iter().any(|line| line.kind == kind),
            "the record has no {kind} line"
        );
    }
    let version_99 = lines
        .iter()
        .find(|line| line.label == format!("raw/{VERSION_99_0}"))
        .expect("the record has raw/version-99-0");
    let text = version_99.text.as_deref().expect("an error holds its text");
    assert!(
        text.contains(r#""supportedVersions":["0.1","0.2","0.3","0.4"]"#),
        "version-99-0 lists the four supported versions: {text}"
    );
}

/// The SHA-256 of `outcomes-0-4.tsv`, as captured.
const BASELINE_DIGEST: &str = "84a88657740b73149ff06a6e5b3267d5b3c4f21cae26854caae5666cc1e31920";

/// The SHA-256 of `generated-0-4.jsonl`, as captured.
const GENERATED_DIGEST: &str = "c87ac01f4065283ae07852aad59fe68a49b5b0981661f56b43ac20b338ff5bfd";

#[test]
fn the_0_4_record_keeps_its_hashes() {
    assert_eq!(
        sha256_hex(read_text(BASELINE_PATH).as_bytes()),
        BASELINE_DIGEST,
        "{BASELINE_PATH} is a frozen record and has changed"
    );
    assert_eq!(
        sha256_hex(read_text(GENERATED_PATH).as_bytes()),
        GENERATED_DIGEST,
        "{GENERATED_PATH} is a frozen record and has changed"
    );
}

// ---- the replay and the coverage of the record ------------------------------------------

/// The one line of this record whose answer changes from contract 0.5 on: the
/// unsupported-version error lists the supported versions, and the list gains each
/// new version (`0.8` is the last). It is compared exactly (below), never skipped.
const VERSION_99_0_LABEL: &str = "raw/version-99-0";

/// What the 0.8 build answers for that request, written out in full: the 0.1
/// envelope (the version is unsupported, so no version is identified), `99.0`
/// as named, and the eight supported versions.
const VERSION_99_0_IN_0_7: &str = concat!(
    r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","#,
    r#""code":"unsupported-version","message":"Contract version 99.0 is not supported. "#,
    r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
);

#[test]
fn the_unchanged_0_4_build_answers_every_case_as_the_record_does() {
    // Every case but the one inventoried exception answers as the record does (an
    // error by exact text, a result by byte length and SHA-256). The exception is
    // checked apart, exactly: the recorded 0.4 text with its two version-list
    // substrings replaced, each replaced exactly once, equals both the literal
    // expected answer and the live answer.
    let record = record();
    let cases = all_cases();
    assert_eq!(record.len(), cases.len());
    let mut compared = 0;
    for (line, case) in record.iter().zip(&cases) {
        assert_eq!(line.label, case.label);
        if line.label == VERSION_99_0_LABEL {
            let old = line.text.clone().expect("an error line holds its text");
            let (message_old, list_old) = (
                "Supported versions: 0.1, 0.2, 0.3, 0.4.",
                r#""supportedVersions":["0.1","0.2","0.3","0.4"]"#,
            );
            assert_eq!(old.matches(message_old).count(), 1);
            assert_eq!(old.matches(list_old).count(), 1);
            let edited = old
                .replace(
                    message_old,
                    "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
                )
                .replace(
                    list_old,
                    r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
                );
            assert_ne!(edited, old);
            assert_eq!(
                edited, VERSION_99_0_IN_0_7,
                "the record with only the two edits"
            );
            assert_eq!(dispatcher_text(&case.input), VERSION_99_0_IN_0_7);
            continue;
        }
        assert_is_baseline(line, &dispatcher_text(&case.input));
        compared += 1;
    }
    assert_eq!(compared, cases.len() - 1);
}

#[test]
fn most_generated_requests_of_each_operation_give_a_result() {
    // Runs on the generator alone, so the record does not hide behind errors.
    for operation in OPERATIONS {
        let prefix = format!("gen/{operation}/");
        let requests: Vec<(String, String)> = generated_requests()
            .into_iter()
            .filter(|(label, _)| label.starts_with(&prefix))
            .collect();
        assert_eq!(requests.len(), GENERATED_PER_OPERATION);
        let results = requests
            .iter()
            .filter(|(_, request)| {
                let text = dispatcher_text(request.as_bytes());
                !text.starts_with(r#"{"kind":"error""#)
            })
            .count();
        assert!(
            results * 100 >= requests.len() * MINIMUM_RESULT_PERCENT,
            "{operation}: only {results} of {} generated requests give a result",
            requests.len()
        );
    }
}
