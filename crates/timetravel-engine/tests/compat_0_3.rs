//! The frozen 0.2 baseline for contract 0.3 (plan step 1).
//!
//! `fixtures/compat/outcomes-0-2.tsv` records what the **unchanged 0.2 build**
//! (`main` at `048b583`) answered to every request the 0.2 checks know: the 14
//! operation fixtures, the 19 raw cases 0.2 added and `version-99-0` in its 0.2
//! form, the 20 shared inverse coordinates as single and as batch `resolve`
//! requests, and 400 seeded generated `resolve` and `reexpress` requests whose
//! texts are kept in `fixtures/compat/generated-0-2.jsonl`. Contract 0.3 must
//! answer each of them as the baseline does; the one exception, the
//! unsupported-version case, is checked apart by the checks that read the file.
//!
//! The record is immutable by construction, as the 0.1 record is:
//!
//! * it is written once, by [`capture_outcomes_0_2`], which calls only the 0.2
//!   build's `answer_any_encoded` and `encode_answer_outcome`;
//! * the capture refuses to run unless the four `src` folders of the contract,
//!   engine, CLI and bridge crates are the very trees recorded below (so it cannot
//!   run after any source edit), and it refuses to overwrite a file that exists;
//! * [`baseline_is_the_frozen_0_2_capture`] checks the header against the same
//!   constants, the digest of the generated requests, the data lines and the
//!   labels. No other test or tool writes the files.
//!
//! The file is tab-separated, one case per line, after the header lines that
//! start with `#`:
//!
//! ```text
//! label <TAB> kind <TAB> byte length <TAB> SHA-256 [<TAB> the full text of an error]
//! ```
//!
//! `kind` is `grid-result`, `resolve-result`, `reexpress-result` or `error`. The
//! length and the digest are those of the exact response text, no trailing
//! newline. An error is small, so its text is kept whole; a result is kept as its
//! digest only.
//!
//! Capture, once, on the unchanged tree (release mode, with a time limit):
//!
//! ```text
//! cargo test --release -p timetravel-engine --locked --test compat_0_3 -- --ignored --exact capture_outcomes_0_2
//! ```

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use timetravel_contract::fixtures::{
    parse_grid_fixture, parse_inverse_case, parse_operation_example, parse_raw_input_case,
};
use timetravel_contract::{ErrorCode, encode_answer_outcome, encode_error};
use timetravel_engine::api::answer_any_encoded;

use compat_sha256::sha256_hex;

// ---- what the baseline was captured from ------------------------------------------------

/// The commit of the unchanged tree the baseline comes from.
const COMMIT: &str = "048b5834828a081b2b179e69664e000bd3e0eb48";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "f8036c00e00860041704e6d6574f14ad77c84b29",
    ),
    (
        "crates/timetravel-engine/src",
        "e74e4ace84c45e5dd8a5fa5a8deaa09bf6b85407",
    ),
    (
        "crates/timetravel-cli/src",
        "9d478d4ae14d47d631f7dd45724bcddb20d6f544",
    ),
    (
        "crates/timetravel-bridge/src",
        "10ff5bab1128455fead02ce7ceeafb5c8d3815de",
    ),
];

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-2.tsv";
const GENERATED_PATH: &str = "fixtures/compat/generated-0-2.jsonl";

/// The seed of the generated requests (SplitMix64).
const SEED: u64 = 0x0003_2026_1207_0001;

/// How many requests of each operation are generated.
const GENERATED_PER_OPERATION: usize = 200;

/// The 14 operation fixtures: the folders of `fixtures/` that hold them.
const OPERATION_FOLDERS: [(&str, usize); 3] = [("envelope", 2), ("resolve", 8), ("reexpress", 4)];

/// The 19 raw cases that contract 0.2 added to `fixtures/raw/`.
const RAW_ADDED_FOR_0_2: [&str; 19] = [
    "duplicate-key-before-version",
    "grid-0-2-error-carries-0-2",
    "operation-in-0-1-request",
    "operation-not-in-0-2",
    "operation-wrong-type",
    "reexpress-both-forms",
    "reexpress-no-rates",
    "reexpress-rate-over-limit",
    "reexpress-too-many-rates",
    "resolve-bar-over-limit",
    "resolve-denominator-zero",
    "resolve-first-failing-point",
    "resolve-fraction-not-below-one",
    "resolve-input-component-above-bound",
    "resolve-numerator-leading-zero",
    "resolve-output-beyond-bound",
    "resolve-shape-before-value",
    "resolve-span-out-of-range",
    "resolve-unknown-field-start-bar",
];

/// The raw case whose answer changes in 0.3 (the supported list); in the record
/// it holds the 0.2 answer.
const VERSION_99_0: &str = "version-99-0";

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

const RATES: [u32; 8] = [8000, 11025, 16000, 22050, 32000, 44100, 48000, 96000];

fn coordinate_text(generator: &mut Generator, spans: u64, twist: bool) -> String {
    let denominator = 2 + generator.below(12);
    let mut numerator = generator.below(denominator);
    let mut span = 1 + generator.below(spans);
    let bar = 1 + generator.below(400);
    if twist {
        match generator.below(3) {
            0 => numerator = denominator,
            1 => span = spans + 1,
            _ => {}
        }
    }
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{{"numerator":"{numerator}","denominator":"{denominator}"}}}}"#
    )
}

fn divisions_text(generator: &mut Generator) -> String {
    let count = generator.below(4);
    if count == 0 {
        return String::new();
    }
    let divisions: Vec<String> = (0..count)
        .map(|_| (2 + generator.below(10)).to_string())
        .collect();
    format!(r#","divisions":[{}]"#, divisions.join(","))
}

fn rounding_text(generator: &mut Generator) -> &'static str {
    if generator.below(2) == 0 {
        r#","frameRounding":"nearest""#
    } else {
        ""
    }
}

fn generated_resolve(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let count = 1 + generator.below(6);
    let twist_at = (generator.below(12) == 0).then(|| generator.below(count));
    let points: Vec<String> = (0..count)
        .map(|index| coordinate_text(generator, timeline.spans, twist_at == Some(index)))
        .collect();
    format!(
        r#"{{"version":"0.2","operation":"resolve",{},"points":[{}]{}{}}}"#,
        timeline.fields,
        points.join(","),
        divisions_text(generator),
        rounding_text(generator),
    )
}

fn generated_reexpress(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let count = 1 + generator.below(5);
    let points: Vec<String> = (0..count)
        .map(|_| match generator.below(3) {
            0 => format!(
                r#"{{"frame":"{}"}}"#,
                generator.below(5_000_000)
            ),
            1 => {
                let denominator = 2 + generator.below(12);
                format!(
                    r#"{{"frame":"{}","remainder":{{"numerator":"{}","denominator":"{denominator}"}}}}"#,
                    generator.below(5_000_000),
                    generator.below(denominator),
                )
            }
            _ => format!(
                r#"{{"coordinate":{}}}"#,
                coordinate_text(generator, timeline.spans, false)
            ),
        })
        .collect();
    let rate_count = 1 + generator.below(4);
    let rates: Vec<String> = (0..rate_count)
        .map(|_| generator.pick(&RATES).to_string())
        .collect();
    format!(
        r#"{{"version":"0.2","operation":"reexpress",{},"points":[{}],"sampleRates":[{}]{}}}"#,
        timeline.fields,
        points.join(","),
        rates.join(","),
        rounding_text(generator),
    )
}

/// The generated requests, in file order: resolve first, then reexpress.
fn generated_requests() -> Vec<(String, String)> {
    let mut generator = Generator(SEED);
    let mut requests = Vec::new();
    for number in 1..=GENERATED_PER_OPERATION {
        requests.push((
            format!("gen/resolve/{number}"),
            generated_resolve(&mut generator),
        ));
    }
    for number in 1..=GENERATED_PER_OPERATION {
        requests.push((
            format!("gen/reexpress/{number}"),
            generated_reexpress(&mut generator),
        ));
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

fn operation_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (folder, expected_count) in OPERATION_FOLDERS {
        let files = json_files(&format!("fixtures/{folder}"));
        assert_eq!(files.len(), expected_count, "the {folder} fixtures of 0.2");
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

fn raw_cases() -> Vec<Case> {
    let files = json_files("fixtures/raw");
    let mut names: Vec<&str> = RAW_ADDED_FOR_0_2.to_vec();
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

fn inverse_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let mut pairs = 0;
    for (name, text) in json_files("fixtures/inverse") {
        let inverse = parse_inverse_case(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        for index in 0..inverse.pairs.len() {
            pairs += 1;
            cases.push(Case {
                label: format!("inverse/{}/pair-{index}", inverse.name),
                input: inverse.resolve_request_text(&[index]).into_bytes(),
            });
        }
        let all: Vec<usize> = (0..inverse.pairs.len()).collect();
        cases.push(Case {
            label: format!("inverse/{}/batch", inverse.name),
            input: inverse.resolve_request_text(&all).into_bytes(),
        });
    }
    assert_eq!(pairs, 20, "the 20 shared inverse pairs");
    cases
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
    cases.extend(inverse_cases());
    cases.extend(generated_cases());
    cases
}

/// The number of cases: 14 operation fixtures, 20 raw cases, 20 pairs and 3
/// batches, and 400 generated requests.
const CASE_COUNT: usize = 14 + 20 + 23 + 400;

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header(generated_digest: &str) -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.2 baseline (contract 0.3, plan step 1). Never rewritten.".to_owned(),
        format!("# commit: {COMMIT}"),
    ];
    for (folder, tree) in SOURCE_TREES {
        header.push(format!("# tree {folder}: {tree}"));
    }
    header.push(format!("# cases: {CASE_COUNT}"));
    header.push(format!(
        "# generated requests: {GENERATED_PATH} (SplitMix64 seed {SEED:#x}, {GENERATED_PER_OPERATION} resolve then {GENERATED_PER_OPERATION} reexpress), SHA-256 {generated_digest}"
    ));
    header.push(
        "# columns: label, kind (grid-result, resolve-result, reexpress-result or error), byte length of the response text, SHA-256 of it, and for an error the full text"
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

/// One line of the file for the answer to `input`. The answer is hashed here and
/// dropped, so no more than one answer is held at a time.
fn capture_line(label: &str, input: &[u8]) -> String {
    let text = encode_answer_outcome(&answer_any_encoded(input));
    assert!(
        !text.contains(['\t', '\n', '\r']),
        "{label}: the answer holds a raw tab or line break"
    );
    let digest = sha256_hex(text.as_bytes());
    for kind in ["grid-result", "resolve-result", "reexpress-result"] {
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

/// Writes `fixtures/compat/outcomes-0-2.tsv` and `generated-0-2.jsonl` once,
/// from the unchanged 0.2 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-2.tsv and generated-0-2.jsonl once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_2 (release mode)"]
fn capture_outcomes_0_2() {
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
    assert_eq!(requests.len(), 2 * GENERATED_PER_OPERATION);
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
        match (kind, columns.len()) {
            ("grid-result" | "resolve-result" | "reexpress-result", 4) | ("error", 5) => {}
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

#[test]
fn baseline_is_the_frozen_0_2_capture() {
    let generated_text = read_text(GENERATED_PATH);
    let generated_digest = sha256_hex(generated_text.as_bytes());
    let content = read_text(BASELINE_PATH);
    let (header, lines) = parse_baseline(&content);

    // Where it came from: the commit, the four source trees and the generated requests.
    assert_eq!(
        header,
        expected_header(&generated_digest),
        "the header of {BASELINE_PATH} is not the one this test records"
    );

    // The generated requests are the stored ones, regenerated from the seed.
    assert_eq!(
        generated_text,
        generated_file_text(&generated_requests()),
        "{GENERATED_PATH} is not what the seed generates"
    );

    // Exactly the cases, once each, in order.
    assert_eq!(lines.len(), CASE_COUNT, "the number of data lines");
    let labels: Vec<&str> = lines.iter().map(|line| line.label.as_str()).collect();
    let unique: BTreeSet<&str> = labels.iter().copied().collect();
    assert_eq!(unique.len(), labels.len(), "labels are unique");
    let live: Vec<String> = all_cases().into_iter().map(|case| case.label).collect();
    assert_eq!(
        labels,
        live.iter().map(String::as_str).collect::<Vec<_>>(),
        "the labels match the live fixture folders and the seed"
    );

    // Each line is well formed; an error's text agrees with its own length and digest.
    for line in &lines {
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
        match (line.kind.as_str(), &line.text) {
            ("error", Some(text)) => {
                assert!(
                    text.starts_with(r#"{"kind":"error""#),
                    "{}: not an error text",
                    line.label
                );
                assert_eq!(text.len(), line.length, "{}: the text's length", line.label);
                assert_eq!(
                    sha256_hex(text.as_bytes()),
                    line.digest,
                    "{}: the text's digest",
                    line.label
                );
            }
            ("grid-result" | "resolve-result" | "reexpress-result", None) => {}
            _ => panic!("{}: a line that does not fit its kind", line.label),
        }
    }

    // The kinds the record must hold: every raw case is an error, every inverse
    // request a resolve result, and the generated set holds both kinds of result.
    assert!(
        lines
            .iter()
            .filter(|line| line.label.starts_with("raw/"))
            .all(|line| line.kind == "error"),
        "every raw input is an error"
    );
    assert!(
        lines
            .iter()
            .filter(|line| line.label.starts_with("inverse/"))
            .all(|line| line.kind == "resolve-result"),
        "every inverse request is a resolve result"
    );
    for kind in ["resolve-result", "reexpress-result"] {
        assert!(
            lines
                .iter()
                .any(|line| line.label.starts_with("gen/") && line.kind == kind),
            "the generated set holds a {kind}"
        );
    }
}

// ---- the 0.3 dispatcher against both baselines (plan step 8) -----------------------------
//
// The dispatcher is `answer_any_encoded` followed by `encode_answer_outcome`, the
// entry the command line tool and the bridge call. Everything below only reads the
// frozen records.

const BASELINE_0_1_PATH: &str = "fixtures/compat/outcomes-0-1.tsv";

/// The start of a light-set request and of a 0.2 request: the version first.
const HEAD_0_1: &str = r#"{"version":"0.1","#;
const HEAD_0_2: &str = r#"{"version":"0.2","#;

fn dispatcher_text(input: &[u8]) -> String {
    encode_answer_outcome(&answer_any_encoded(input))
}

fn baseline_0_2() -> Vec<BaselineLine> {
    let (_, lines) = parse_baseline(&read_text(BASELINE_PATH));
    assert_eq!(lines.len(), CASE_COUNT, "the 0.2 baseline's cases");
    lines
}

fn baseline_0_1() -> Vec<BaselineLine> {
    let (_, lines) = parse_baseline(&read_text(BASELINE_0_1_PATH));
    assert_eq!(lines.len(), 869, "the 0.1 baseline's cases");
    lines
}

fn baseline_line<'a>(lines: &'a [BaselineLine], label: &str) -> &'a BaselineLine {
    lines
        .iter()
        .find(|line| line.label == label)
        .unwrap_or_else(|| panic!("the baseline has no line {label}"))
}

/// Requires `text` to be the baseline's answer: the exact text for an error, the
/// byte length and the SHA-256 for a result. A mismatch names the label.
fn assert_is_baseline(line: &BaselineLine, text: &str, what: &str) {
    if line.kind == "error" {
        let expected = line.text.as_deref().expect("an error line holds its text");
        assert_eq!(
            text, expected,
            "{}: {what}: the error text differs from the baseline",
            line.label
        );
    } else {
        assert_eq!(
            text.len(),
            line.length,
            "{}: {what}: the byte length of the result differs from the baseline",
            line.label
        );
        assert_eq!(
            sha256_hex(text.as_bytes()),
            line.digest,
            "{}: {what}: the SHA-256 of the result differs from the baseline",
            line.label
        );
    }
}

/// The unsupported-version errors among the baseline's lines.
fn unsupported_version_labels(lines: &[BaselineLine]) -> Vec<&str> {
    lines
        .iter()
        .filter(|line| {
            line.kind == "error"
                && line
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(r#""code":"unsupported-version""#))
        })
        .map(|line| line.label.as_str())
        .collect()
}

#[test]
fn compat_0_3_the_dispatcher_answers_every_0_2_case_as_the_baseline_does() {
    // Every case of the 0.2 record but `raw/version-99-0` (checked apart, next):
    // the exact text for an error, the byte length and the SHA-256 for a result.
    let baseline = baseline_0_2();
    let mut compared = 0;
    for case in all_cases() {
        if case.label == "raw/version-99-0" {
            continue;
        }
        let line = baseline_line(&baseline, &case.label);
        assert_is_baseline(line, &dispatcher_text(&case.input), "the dispatcher");
        compared += 1;
    }
    assert_eq!(compared, CASE_COUNT - 1, "baseline lines compared");
}

#[test]
fn compat_0_3_version_99_0_is_the_one_line_of_each_baseline_that_changes() {
    // Exactly one line of each record is an `unsupported-version` error: the same
    // request. (The matrix has none: all 821 of its requests are version 0.1.)
    let (zero_two, zero_one) = (baseline_0_2(), baseline_0_1());
    assert_eq!(unsupported_version_labels(&zero_two), ["raw/version-99-0"]);
    assert_eq!(unsupported_version_labels(&zero_one), ["raw/version-99-0"]);

    // The committed expected response of the fixture: its new answer.
    let case = parse_raw_input_case(&read_text("fixtures/raw/version-99-0.json"))
        .expect("a raw-input case");
    let committed = encode_error(&case.expected);
    assert_eq!(dispatcher_text(&case.input.to_bytes()), committed);

    // Each record's error with only the supported list and the message's sentence
    // changed is that answer.
    for (record, line, message_old, list_old) in [
        (
            "0.2",
            baseline_line(&zero_two, "raw/version-99-0"),
            "Supported versions: 0.1, 0.2.",
            r#""supportedVersions":["0.1","0.2"]"#,
        ),
        (
            "0.1",
            baseline_line(&zero_one, "raw/version-99-0"),
            "Supported versions: 0.1.",
            r#""supportedVersions":["0.1"]"#,
        ),
    ] {
        let old = line.text.clone().expect("an error line holds its text");
        assert_eq!(old.matches(message_old).count(), 1, "{record}");
        assert_eq!(old.matches(list_old).count(), 1, "{record}");
        let edited = old
            .replace(
                message_old,
                "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
            )
            .replace(
                list_old,
                r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
            );
        assert_ne!(edited, old, "{record}");
        assert_eq!(
            edited, committed,
            "{record}: the baseline with only the two edits"
        );
        // And the committed answer is the literal eight-version text, not one
        // derived from the constant.
        assert_eq!(
            committed,
            concat!(
                r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","#,
                r#""code":"unsupported-version","message":"Contract version 99.0 is not supported. "#,
                r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
            ),
            "{record}: the literal expected answer"
        );
    }
    let error = answer_any_encoded(&case.input.to_bytes()).expect_err("an unsupported version");
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!(error.version, "0.1", "found before a version is identified");
}

/// The committed `version-99-0` request with another version in place of 99.0.
fn grid_request_with_version(version: &str) -> String {
    let case = parse_raw_input_case(&read_text("fixtures/raw/version-99-0.json"))
        .expect("a raw-input case");
    let text = String::from_utf8(case.input.to_bytes()).expect("a text request");
    let request = text.replacen(
        r#""version":"99.0""#,
        &format!(r#""version":"{version}""#),
        1,
    );
    assert!(
        request.starts_with(&format!(r#"{{"version":"{version}","#)),
        "the version was not replaced"
    );
    request
}

#[test]
fn compat_0_3_every_still_unsupported_version_lists_the_eight_supported_ones() {
    // The rule is general: any well-formed version this build does not support,
    // `"0.9"` and `"0.10"` included, is `unsupported-version` in the 0.1 envelope,
    // naming what was requested and the eight supported versions.
    for version in ["99.0", "0.9", "0.10", "1.0", "0.0"] {
        let expected = format!(
            concat!(
                r#"{{"kind":"error","version":"0.1","requestedVersion":"{version}","#,
                r#""code":"unsupported-version","message":"Contract version {version} is not supported. "#,
                r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
            ),
            version = version
        );
        let request = grid_request_with_version(version);
        assert_eq!(dispatcher_text(request.as_bytes()), expected, "{version}");
    }
    // The committed cases say the same.
    for name in ["version-99-0", "unsupported-version-0-9"] {
        let case = parse_raw_input_case(&read_text(&format!("fixtures/raw/{name}.json")))
            .expect("a raw-input case");
        assert_eq!(
            dispatcher_text(&case.input.to_bytes()),
            encode_error(&case.expected),
            "{name}"
        );
    }
    // 0.3 itself is supported: the same request at 0.3 is a result.
    let supported = dispatcher_text(grid_request_with_version("0.3").as_bytes());
    assert!(
        supported.starts_with(r#"{"kind":"grid-result","version":"0.3","#),
        "{}",
        &supported[..supported.len().min(80)]
    );
}

// ---- the replays under 0.3 ---------------------------------------------------------------

/// The 16 grid and 2 viewer requests, by their label in the 0.1 baseline.
fn light_set() -> Vec<Case> {
    let mut light = Vec::new();
    for (folder, prefix) in [("fixtures/grid", "grid"), ("fixtures/viewer", "viewer")] {
        for (name, text) in json_files(folder) {
            let fixture =
                parse_grid_fixture(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            light.push(Case {
                label: format!("{prefix}/{name}"),
                input: fixture.request.into_bytes(),
            });
        }
    }
    let count = |prefix: &str| {
        light
            .iter()
            .filter(|case| case.label.starts_with(prefix))
            .count()
    };
    assert_eq!(count("grid/"), 16, "the grid requests");
    assert_eq!(count("viewer/"), 2, "the viewer requests");
    light
}

/// The version an answer carries, and the byte offset of its three characters:
/// the first `"version":"` of an answer is the envelope's.
fn answer_version(text: &str) -> (usize, &str) {
    let marker = r#""version":""#;
    let at = text
        .find(marker)
        .unwrap_or_else(|| panic!("an answer with no version: {text:.80}"))
        + marker.len();
    let end = at + text[at..].find('"').expect("a closing quote");
    (at, &text[at..end])
}

/// The answer to a request rewritten to 0.3, with its version written back to
/// the one the baseline's answer carries (the same length, in place). An answer
/// to an identified 0.3 request carries 0.3; an error found before a version was
/// identified carries 0.1 and is returned as it is.
fn written_back(text: &str, identified: bool, baseline_version: &str, name: &str) -> String {
    let (at, carried) = answer_version(text);
    if identified {
        assert_eq!(
            carried, "0.3",
            "{name}: an answer to an identified 0.3 request carries 0.3"
        );
        assert_eq!(baseline_version.len(), 3, "{name}");
        format!("{}{baseline_version}{}", &text[..at], &text[at + 3..])
    } else {
        assert_eq!(carried, "0.1", "{name}: found before identification");
        assert_eq!(carried, baseline_version, "{name}");
        text.to_owned()
    }
}

#[test]
fn compat_the_light_set_replayed_under_0_3_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // The leading version rewritten to 0.3, once with `operation` omitted and once
    // with `"operation":"grid"` right after it. Each is a result, so it carries 0.3;
    // with that version written back to 0.1 it is the 0.1 baseline's line.
    let baseline = baseline_0_1();
    let mut checked = 0;
    for case in light_set() {
        let text = std::str::from_utf8(&case.input).expect("a text request");
        let tail = text
            .strip_prefix(HEAD_0_1)
            .unwrap_or_else(|| panic!("{}: not a version 0.1 request", case.label));
        for (variant, request) in [
            ("omitted", format!(r#"{{"version":"0.3",{tail}"#)),
            (
                "grid",
                format!(r#"{{"version":"0.3","operation":"grid",{tail}"#),
            ),
        ] {
            let name = format!("replay-0-3/{variant}/{}", case.label);
            let answer = dispatcher_text(request.as_bytes());
            assert!(
                answer.starts_with(r#"{"kind":"grid-result","version":"0.3","#),
                "{name}: not a 0.3 grid result: {answer:.80}"
            );
            let restored = written_back(&answer, true, "0.1", &name);
            assert_eq!(restored.len(), answer.len(), "{name}");
            assert_is_baseline(baseline_line(&baseline, &case.label), &restored, &name);
            checked += 1;
        }
    }
    assert_eq!(checked, 36, "18 requests, replayed twice");
}

/// The operation a request document names, found as its first `"operation":"x"`.
fn operation_named(text: &str) -> Option<&str> {
    let marker = r#""operation":""#;
    let start = text.find(marker)? + marker.len();
    let end = start + text[start..].find('"')?;
    Some(&text[start..end])
}

/// The 0.2 record's requests, split by what the 0.3 replay does with each.
struct CorpusSplit {
    /// Starts with the 0.2 version and names no operation 0.3 added: rewritten.
    replayed: Vec<Case>,
    /// Starts with the 0.2 version and names `locate` or `offset`: excluded from
    /// the rewrite, because 0.3 recognizes those operations.
    excluded: Vec<Case>,
    /// Does not start with the 0.2 version (a 0.1 request, the unsupported
    /// version, input with no leading version): never rewritten.
    left_alone: Vec<Case>,
}

fn split_0_2_corpus() -> CorpusSplit {
    let mut split = CorpusSplit {
        replayed: Vec::new(),
        excluded: Vec::new(),
        left_alone: Vec::new(),
    };
    for case in all_cases() {
        let named = std::str::from_utf8(&case.input)
            .ok()
            .filter(|text| text.starts_with(HEAD_0_2))
            .map(|text| operation_named(text).map(str::to_owned));
        match named {
            None => split.left_alone.push(case),
            Some(Some(operation)) if operation == "locate" || operation == "offset" => {
                split.excluded.push(case);
            }
            Some(_) => split.replayed.push(case),
        }
    }
    split
}

/// The request with its leading 0.2 version rewritten to 0.3, nothing else changed.
fn rewritten_to_0_3(case: &Case) -> String {
    let text = std::str::from_utf8(&case.input).expect("a text request");
    let tail = text
        .strip_prefix(HEAD_0_2)
        .unwrap_or_else(|| panic!("{}: not a version 0.2 request", case.label));
    format!(r#"{{"version":"0.3",{tail}"#)
}

/// The 0.2 requests the replay leaves alone: they do not start with the 0.2 version.
const LEFT_ALONE: [&str; 2] = ["raw/operation-in-0-1-request", "raw/version-99-0"];

/// The requests of the 0.2 record that name `locate` or `offset`, and the 0.3
/// answer each is given once its version is rewritten. 0.3 recognizes the
/// operation, and the request, which carries grid fields, is refused at its first
/// field the operation does not define. The difference in 0.3 is that the
/// operation is recognized, not that such a request succeeds.
const EXCLUDED: [(&str, &str); 1] = [(
    "raw/operation-not-in-0-2",
    r#"{"kind":"error","version":"0.3","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the locate operation does not define: startBar."}"#,
)];

/// The error found before a version was identified, among the replayed requests.
const BEFORE_IDENTIFICATION: [&str; 1] = ["raw/duplicate-key-before-version"];

#[test]
fn compat_the_0_2_record_replayed_under_0_3_gives_the_baseline_answers_with_only_the_version_changed()
 {
    let baseline = baseline_0_2();
    let split = split_0_2_corpus();

    // The three groups are the whole record.
    assert_eq!(
        split.replayed.len() + split.excluded.len() + split.left_alone.len(),
        CASE_COUNT
    );
    let left_alone: Vec<&str> = split.left_alone.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(left_alone, LEFT_ALONE, "the requests never rewritten");

    let mut before_identification = Vec::new();
    for case in &split.replayed {
        let line = baseline_line(&baseline, &case.label);
        // What the 0.2 build carried: an error has its version in its text, and a
        // result of a 0.2 request carries 0.2.
        let baseline_version = match &line.text {
            Some(text) => answer_version(text).1.to_owned(),
            None => "0.2".to_owned(),
        };
        let identified = baseline_version == "0.2";
        if !identified {
            before_identification.push(case.label.as_str());
        }
        let name = format!("replay-0-3/{}", case.label);
        let answer = dispatcher_text(rewritten_to_0_3(case).as_bytes());
        let restored = written_back(&answer, identified, &baseline_version, &name);
        assert_eq!(restored.len(), answer.len(), "{name}");
        assert_is_baseline(line, &restored, &name);
    }
    assert_eq!(before_identification, BEFORE_IDENTIFICATION);
    assert_eq!(
        split.replayed.len(),
        CASE_COUNT - LEFT_ALONE.len() - EXCLUDED.len(),
        "requests replayed"
    );
}

#[test]
fn compat_the_excluded_0_2_requests_are_exactly_those_naming_locate_or_offset() {
    let baseline = baseline_0_2();
    let split = split_0_2_corpus();
    let excluded: Vec<&str> = split.excluded.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        excluded,
        EXCLUDED.map(|(label, _)| label),
        "the requests that name locate or offset"
    );
    // No other request of the record names either operation anywhere in its text.
    for case in split.replayed.iter().chain(&split.left_alone) {
        let text = String::from_utf8_lossy(&case.input);
        assert!(
            !text.contains(r#""operation":"locate""#) && !text.contains(r#""operation":"offset""#),
            "{}",
            case.label
        );
    }
    for (case, (label, under_0_3)) in split.excluded.iter().zip(EXCLUDED) {
        assert_eq!(case.label, label);
        // Under its own version it is still the exact 0.2 error.
        let line = baseline_line(&baseline, label);
        assert_is_baseline(
            line,
            &dispatcher_text(&case.input),
            "unrewritten, under 0.2",
        );
        // Under 0.3 the operation is recognized and the request is refused at its
        // field validation (the version 0.3 names it: it was identified).
        assert_eq!(
            dispatcher_text(rewritten_to_0_3(case).as_bytes()),
            under_0_3,
            "{label}: rewritten to 0.3"
        );
    }
}

// ---- version gating ----------------------------------------------------------------------

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

/// A field set a request may carry, with the names of its members.
struct Fields {
    names: &'static [&'static str],
    text: &'static str,
}

const GRID_FIELDS: Fields = Fields {
    names: &["startBar", "barCount", "divisions"],
    text: r#""startBar":1,"barCount":1,"divisions":[5,6]"#,
};
const LOCATE_FIELDS: Fields = Fields {
    names: &["times"],
    text: r#""times":[{"frame":"0"}]"#,
};
const OFFSET_FIELDS: Fields = Fields {
    names: &["items"],
    text: r#""items":[{"from":{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}},"by":{"amount":{"numerator":"1","denominator":"1"},"unit":"frames"}}]"#,
};
const NO_FIELDS: Fields = Fields {
    names: &[],
    text: "",
};

/// Where the `operation` member sits among the others.
#[derive(Clone, Copy, Debug)]
enum Placement {
    AfterVersion,
    AfterTimeline,
    Last,
}

/// The request text and the member names in document order (the timeline's four
/// members are `tempo`, `meter`, `beatGrouping` and `sampleRate`).
fn gating_request(
    version: &str,
    operation: &str,
    fields: &Fields,
    placement: Placement,
) -> (String, Vec<&'static str>) {
    let version_member = format!(r#""version":"{version}""#);
    let operation_member = format!(r#""operation":{operation}"#);
    let timeline_names = ["tempo", "meter", "beatGrouping", "sampleRate"];
    let mut members = vec![version_member];
    let mut names = vec!["version"];
    let push_operation = |members: &mut Vec<String>, names: &mut Vec<&'static str>| {
        members.push(operation_member.clone());
        names.push("operation");
    };
    let push_timeline = |members: &mut Vec<String>, names: &mut Vec<&'static str>| {
        members.push(TIMELINE.to_owned());
        names.extend(timeline_names);
    };
    let push_fields = |members: &mut Vec<String>, names: &mut Vec<&'static str>| {
        if !fields.text.is_empty() {
            members.push(fields.text.to_owned());
            names.extend(fields.names);
        }
    };
    match placement {
        Placement::AfterVersion => {
            push_operation(&mut members, &mut names);
            push_timeline(&mut members, &mut names);
            push_fields(&mut members, &mut names);
        }
        Placement::AfterTimeline => {
            push_timeline(&mut members, &mut names);
            push_operation(&mut members, &mut names);
            push_fields(&mut members, &mut names);
        }
        Placement::Last => {
            push_timeline(&mut members, &mut names);
            push_fields(&mut members, &mut names);
            push_operation(&mut members, &mut names);
        }
    }
    (format!("{{{}}}", members.join(",")), names)
}

/// Every field set and every placement: the operation's own fields, the grid
/// fields a request without them carries, and none.
fn every_shape() -> Vec<(&'static str, &'static Fields, Placement)> {
    let mut shapes = Vec::new();
    for (name, fields) in [
        ("locate fields", &LOCATE_FIELDS),
        ("offset fields", &OFFSET_FIELDS),
        ("grid fields", &GRID_FIELDS),
        ("no fields", &NO_FIELDS),
    ] {
        for placement in [
            Placement::AfterVersion,
            Placement::AfterTimeline,
            Placement::Last,
        ] {
            shapes.push((name, fields, placement));
        }
    }
    shapes
}

#[test]
fn compat_gating_a_0_1_request_naming_locate_or_offset_is_an_unknown_field() {
    // 0.1 has no `operation`: the first member 0.1 does not define, in document
    // order, is the one named (the operation itself, or the operation's own field
    // when it comes first), with the exact 0.1 message and envelope.
    let defined_in_0_1 = [
        "version",
        "tempo",
        "meter",
        "beatGrouping",
        "sampleRate",
        "startBar",
        "barCount",
        "divisions",
    ];
    let mut checked = 0;
    for operation in [r#""locate""#, r#""offset""#] {
        for (shape, fields, placement) in every_shape() {
            let (request, names) = gating_request("0.1", operation, fields, placement);
            let first_unknown = names
                .iter()
                .find(|name| !defined_in_0_1.contains(name))
                .expect("the operation member is unknown in 0.1");
            let expected = format!(
                concat!(
                    r#"{{"kind":"error","version":"0.1","code":"invalid-field","field":"{field}","#,
                    r#""rule":"unknown-field","message":"The request has a field this version does not define: {field}."}}"#
                ),
                field = first_unknown
            );
            assert_eq!(
                dispatcher_text(request.as_bytes()),
                expected,
                "0.1, {operation}, {shape}, {placement:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 24);
}

#[test]
fn compat_gating_a_0_2_request_naming_locate_or_offset_keeps_the_0_2_allowed_value_error() {
    // Judged at step 3b, before any unknown field, whatever the request holds and
    // wherever `operation` sits: the exact 0.2 error with the three-name message.
    let expected = r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#;
    let mut checked = 0;
    for operation in [r#""locate""#, r#""offset""#] {
        for (shape, fields, placement) in every_shape() {
            let (request, _) = gating_request("0.2", operation, fields, placement);
            assert_eq!(
                dispatcher_text(request.as_bytes()),
                expected,
                "0.2, {operation}, {shape}, {placement:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 24);

    // The committed cases say the same.
    for name in ["operation-not-in-0-2", "operation-offset-in-0-2-request"] {
        let case = parse_raw_input_case(&read_text(&format!("fixtures/raw/{name}.json")))
            .expect("a raw-input case");
        assert_eq!(encode_error(&case.expected), expected, "{name}");
        assert_eq!(dispatcher_text(&case.input.to_bytes()), expected, "{name}");
    }
}

#[test]
fn compat_gating_a_0_3_request_naming_phase_is_allowed_value_with_the_five_name_message() {
    let expected = r#"{"kind":"error","version":"0.3","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}"#;
    let mut checked = 0;
    for operation in [r#""phase""#, r#""Locate""#, r#""""#, r#""grid ""#] {
        for (shape, fields, placement) in every_shape() {
            let (request, _) = gating_request("0.3", operation, fields, placement);
            assert_eq!(
                dispatcher_text(request.as_bytes()),
                expected,
                "0.3, {operation}, {shape}, {placement:?}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 48);

    let case = parse_raw_input_case(&read_text("fixtures/raw/operation-not-in-0-3.json"))
        .expect("a raw-input case");
    assert_eq!(encode_error(&case.expected), expected);
    assert_eq!(dispatcher_text(&case.input.to_bytes()), expected);

    // The two operations 0.3 adds are not refused at the operation: with their
    // own fields they are results, and at 0.1 and 0.2 they are not.
    for (operation, fields, kind) in [
        (r#""locate""#, &LOCATE_FIELDS, "locate-result"),
        (r#""offset""#, &OFFSET_FIELDS, "offset-result"),
    ] {
        for placement in [
            Placement::AfterVersion,
            Placement::AfterTimeline,
            Placement::Last,
        ] {
            let (request, _) = gating_request("0.3", operation, fields, placement);
            let answer = dispatcher_text(request.as_bytes());
            assert!(
                answer.starts_with(&format!(r#"{{"kind":"{kind}","version":"0.3","#)),
                "{operation}, {placement:?}: {answer:.100}"
            );
        }
    }
}

#[test]
fn compat_gating_the_committed_0_1_case_names_locate_with_its_fields() {
    let case = parse_raw_input_case(&read_text(
        "fixtures/raw/operation-locate-in-0-1-request.json",
    ))
    .expect("a raw-input case");
    let committed = encode_error(&case.expected);
    assert_eq!(dispatcher_text(&case.input.to_bytes()), committed);
    assert!(
        committed.contains(r#""version":"0.1""#)
            && committed.contains(r#""rule":"unknown-field""#)
            && committed.contains(r#""field":"operation""#),
        "{committed}"
    );
}
