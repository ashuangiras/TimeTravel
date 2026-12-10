//! The 0.1 baseline for contract 0.2 (plan step 1).
//!
//! `fixtures/compat/outcomes-0-1.tsv` records what the **unchanged 0.1 build**
//! (`main` at `1e5d6a6`) answered to every request the 0.1 checks know: the 821
//! matrix requests, the 29 raw inputs, the 16 grid and 2 viewer requests and the
//! generated request that is one byte over the cap, 869 cases in all. Contract 0.2
//! must answer each of them as the baseline does (the one exception, the
//! unsupported-version case, is checked apart by the checks that read the file).
//!
//! The file is immutable by construction:
//!
//! * it is written once, by [`capture_outcomes_0_1`], which calls only today's
//!   `answer_encoded` and `encode_outcome`;
//! * the capture refuses to run unless the four `src` folders of the contract,
//!   engine, CLI and bridge crates are the very trees recorded below (so it
//!   cannot run after any source edit), and it refuses to overwrite a file that
//!   exists;
//! * [`baseline_is_the_frozen_0_1_capture`] checks the file's header against the
//!   same constants, its 869 data lines and its labels against the live fixture
//!   folders. No other test or tool writes the file.
//!
//! The file is tab-separated, one case per line, after the header lines that
//! start with `#`:
//!
//! ```text
//! label <TAB> kind <TAB> byte length <TAB> SHA-256 [<TAB> the full text of an error]
//! ```
//!
//! `kind` is `grid-result` or `error`. The length and the digest are those of the
//! exact response text, `encode_outcome` of the answer (no trailing newline). An
//! error is small, so its text is kept whole and a difference prints readably; a
//! result, which can be 25 MB, is kept as its digest only. Compact JSON has no
//! raw tab or newline, so one line holds one case.
//!
//! Capture, once, on the unchanged tree (release mode, with a time limit):
//!
//! ```text
//! cargo test --release -p timetravel-engine --locked --test compat_0_2 -- --ignored --exact capture_outcomes_0_1
//! ```

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use timetravel_contract::fixtures::{parse_grid_fixture, parse_raw_input_case};
use timetravel_contract::{ErrorCode, encode_answer_outcome, encode_error, encode_outcome};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

use compat_sha256::sha256_hex;

// ---- what the baseline was captured from ------------------------------------------------

/// The commit of the unchanged tree the baseline comes from.
const COMMIT: &str = "1e5d6a624558e587bdb79db15515e798b9c7316b";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "67c1d869a34a0174de36ebd946e548656a84b51b",
    ),
    (
        "crates/timetravel-engine/src",
        "820297c9b5512574c6db604db5955f3f9dfe0891",
    ),
    (
        "crates/timetravel-cli/src",
        "33bcf27eeeba7f1edf8cceab7b4564ffcd0eb925",
    ),
    (
        "crates/timetravel-bridge/src",
        "cb8bd0adca90c402fd2e33a73fd369efdd0995d3",
    ),
];

/// The number of cases, and so of data lines.
const CASE_COUNT: usize = 869;

/// The matrix size (`fixtures/matrix/requests.jsonl`).
const MATRIX_COUNT: usize = 821;

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-1.tsv";

const GENERATED_OVERSIZED: &str = "generated/oversized-request";

/// The 19 raw cases that contract 0.2 adds to `fixtures/raw/` after the baseline
/// was captured. They are not part of the baseline: it holds the 29 raw inputs
/// of 0.1 (`version-99-0` among them, whose file changed its expected answer, not
/// its input). The baseline test requires each of these to be present, and any
/// other raw file that is not in the baseline, or the reverse, is a failure.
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

/// The 20 raw cases that contract 0.3 adds to `fixtures/raw/` after the 0.1
/// baseline was captured. Like the 19 of 0.2 they are not part of the baseline
/// (`version-99-0` is in it, whose file changed its expected answer again, not
/// its input).
const RAW_ADDED_FOR_0_3: [&str; 20] = [
    "grid-0-3-error-carries-0-3",
    "locate-bar-beyond-the-limit",
    "locate-field-from-resolve",
    "locate-item-form",
    "locate-negative-frame",
    "locate-output-beyond-bound",
    "locate-remainder-not-below-one",
    "locate-seconds-denominator-zero",
    "offset-amount-negative-zero",
    "offset-amount-plus-sign",
    "offset-bar-beyond-the-limit",
    "offset-before-origin",
    "offset-missing-by",
    "offset-target-beyond-bound",
    "offset-unit-not-allowed",
    "operation-locate-in-0-1-request",
    "operation-not-in-0-3",
    "operation-offset-in-0-2-request",
    "quantize-tick-beyond-the-bar-limit",
    "unsupported-version-0-9",
];

/// The 38 raw cases that contract 0.4 adds to `fixtures/raw/` after the 0.1
/// baseline was captured. Like those of 0.2 and 0.3 they are not part of the
/// baseline.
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

// ---- the cases ---------------------------------------------------------------------------

/// One request the baseline answers: its label and the bytes the surfaces receive.
struct Case {
    label: String,
    input: Vec<u8>,
}

/// The 821 matrix requests, one per line of `requests.jsonl`, labelled from 1.
/// Each is sent as the line's text (no line ending), as the matrix checks send it.
fn matrix_cases() -> Vec<Case> {
    let text = read_text("fixtures/matrix/requests.jsonl");
    assert!(text.ends_with('\n'), "requests.jsonl ends with a newline");
    text.lines()
        .enumerate()
        .map(|(index, line)| Case {
            label: format!("matrix/{}", index + 1),
            input: line.as_bytes().to_vec(),
        })
        .collect()
}

/// The raw fixtures of 0.1: the files of `fixtures/raw/`, sorted, without the
/// 19 cases that 0.2 added, the 20 that 0.3 added and the 38 that 0.4 added.
fn raw_files_of_0_1() -> Vec<(String, String)> {
    json_files("fixtures/raw")
        .into_iter()
        .filter(|(name, _)| {
            !RAW_ADDED_FOR_0_2.contains(&name.as_str())
                && !RAW_ADDED_FOR_0_3.contains(&name.as_str())
                && !RAW_ADDED_FOR_0_4.contains(&name.as_str())
        })
        .collect()
}

/// The raw inputs, labelled by file name, with the bytes a surface receives.
fn raw_cases() -> Vec<Case> {
    raw_files_of_0_1()
        .into_iter()
        .map(|(name, text)| {
            let case =
                parse_raw_input_case(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            Case {
                label: format!("raw/{name}"),
                input: case.input.to_bytes(),
            }
        })
        .collect()
}

/// The requests of one folder of grid-shaped fixtures, labelled by file name.
fn fixture_request_cases(folder: &str, prefix: &str) -> Vec<Case> {
    json_files(folder)
        .into_iter()
        .map(|(name, text)| {
            let fixture =
                parse_grid_fixture(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            Case {
                label: format!("{prefix}/{name}"),
                input: fixture.request.into_bytes(),
            }
        })
        .collect()
}

/// One byte over the request cap, generated and never stored, exactly as
/// `crates/timetravel-contract/tests/error_matrix.rs` builds it.
fn oversized_request() -> Vec<u8> {
    let mut oversized = br#"{"version":"0.1"}"#.to_vec();
    oversized.resize(timetravel_contract::limits::REQUEST_BYTES + 1, b' ');
    oversized
}

/// Every label of the baseline, in file order: the matrix, then the raw inputs,
/// the grid requests, the viewer requests and the generated request.
fn live_labels() -> Vec<String> {
    let mut labels: Vec<String> = Vec::new();
    labels.extend((1..=matrix_line_count()).map(|number| format!("matrix/{number}")));
    labels.extend(
        raw_files_of_0_1()
            .into_iter()
            .map(|(name, _)| format!("raw/{name}")),
    );
    labels.extend(
        json_files("fixtures/grid")
            .into_iter()
            .map(|(name, _)| format!("grid/{name}")),
    );
    labels.extend(
        json_files("fixtures/viewer")
            .into_iter()
            .map(|(name, _)| format!("viewer/{name}")),
    );
    labels.push(GENERATED_OVERSIZED.to_owned());
    labels
}

fn matrix_line_count() -> usize {
    read_text("fixtures/matrix/requests.jsonl").lines().count()
}

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header() -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.1 baseline (contract 0.2, plan step 1). Never rewritten.".to_owned(),
        format!("# commit: {COMMIT}"),
    ];
    for (folder, tree) in SOURCE_TREES {
        header.push(format!("# tree {folder}: {tree}"));
    }
    header.push(format!("# cases: {CASE_COUNT}"));
    header.push(
        "# columns: label, kind (grid-result or error), byte length of the response text, SHA-256 of it, and for an error the full text"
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
    let text = encode_outcome(&answer_encoded(input));
    assert!(
        !text.contains(['\t', '\n', '\r']),
        "{label}: the answer holds a raw tab or line break"
    );
    let digest = sha256_hex(text.as_bytes());
    if text.starts_with(r#"{"kind":"grid-result""#) {
        format!("{label}\tgrid-result\t{}\t{digest}", text.len())
    } else {
        assert!(
            text.starts_with(r#"{"kind":"error""#),
            "{label}: neither a grid result nor an error"
        );
        format!("{label}\terror\t{}\t{digest}\t{text}", text.len())
    }
}

/// Writes `fixtures/compat/outcomes-0-1.tsv` once, from the unchanged 0.1 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-1.tsv once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_1 (release mode)"]
fn capture_outcomes_0_1() {
    let path = workspace_root().join(BASELINE_PATH);
    assert!(
        !path.exists(),
        "{} exists: the baseline is never overwritten",
        path.display()
    );
    require_unchanged_sources();

    let matrix = matrix_cases();
    assert_eq!(matrix.len(), MATRIX_COUNT, "the matrix size");
    for case in &matrix {
        let text = std::str::from_utf8(&case.input).expect("matrix requests are text");
        assert!(
            text.contains(r#""version":"0.1""#),
            "{}: a matrix request that is not version 0.1",
            case.label
        );
    }
    let mut cases = matrix;
    cases.extend(raw_cases());
    cases.extend(fixture_request_cases("fixtures/grid", "grid"));
    cases.extend(fixture_request_cases("fixtures/viewer", "viewer"));
    cases.push(Case {
        label: GENERATED_OVERSIZED.to_owned(),
        input: oversized_request(),
    });
    assert_eq!(cases.len(), CASE_COUNT, "the number of cases");
    let labels: Vec<String> = cases.iter().map(|case| case.label.clone()).collect();
    assert_eq!(labels, live_labels(), "the cases are the live fixture set");

    let mut content = expected_header().join("\n");
    content.push('\n');
    for case in &cases {
        content.push_str(&capture_line(&case.label, &case.input));
        content.push('\n');
    }

    // The sources must still be the unchanged ones after the run, and the file
    // is created only if it does not exist (create_new), never overwritten.
    require_unchanged_sources();
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    file.write_all(content.as_bytes())
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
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
            ("grid-result", 4) | ("error", 5) => {}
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
fn baseline_is_the_frozen_0_1_capture() {
    let content = read_text(BASELINE_PATH);
    let (header, lines) = parse_baseline(&content);

    // Where it came from: the commit and the four source trees.
    assert_eq!(
        header,
        expected_header(),
        "the header of {BASELINE_PATH} is not the one this test records"
    );

    // Exactly the cases, once each, in order.
    assert_eq!(lines.len(), CASE_COUNT, "the number of data lines");
    let labels: Vec<&str> = lines.iter().map(|line| line.label.as_str()).collect();
    let unique: BTreeSet<&str> = labels.iter().copied().collect();
    assert_eq!(unique.len(), labels.len(), "labels are unique");
    let live = live_labels();
    assert_eq!(live.len(), CASE_COUNT, "the live fixture set has 869 cases");
    let raw_names: BTreeSet<String> = json_files("fixtures/raw")
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    for added in RAW_ADDED_FOR_0_2 {
        assert!(
            raw_names.contains(added),
            "the 0.2 raw case {added} is not in fixtures/raw"
        );
    }
    for added in RAW_ADDED_FOR_0_3 {
        assert!(
            raw_names.contains(added),
            "the 0.3 raw case {added} is not in fixtures/raw"
        );
    }
    for added in RAW_ADDED_FOR_0_4 {
        assert!(
            raw_names.contains(added),
            "the 0.4 raw case {added} is not in fixtures/raw"
        );
    }
    assert_eq!(
        raw_names.len(),
        29 + RAW_ADDED_FOR_0_2.len() + RAW_ADDED_FOR_0_3.len() + RAW_ADDED_FOR_0_4.len(),
        "fixtures/raw holds the 29 raw inputs of 0.1 and the cases of 0.2 (19), 0.3 (20) and 0.4 (38)"
    );
    assert_eq!(
        labels,
        live.iter().map(String::as_str).collect::<Vec<_>>(),
        "the labels match the live fixture folders and the matrix size"
    );
    assert_eq!(matrix_line_count(), MATRIX_COUNT, "the matrix size");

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
            ("grid-result", None) => {}
            _ => panic!("{}: a line that does not fit its kind", line.label),
        }
    }

    // The kinds the baseline must hold: the matrix is results except the three
    // lines refused for size, and every raw input and the generated request are errors.
    let kind_of = |label: &str| {
        lines
            .iter()
            .find(|line| line.label == label)
            .map(|line| line.kind.as_str())
    };
    assert_eq!(kind_of(GENERATED_OVERSIZED), Some("error"));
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
            .filter(|line| line.label.starts_with("grid/") || line.label.starts_with("viewer/"))
            .all(|line| line.kind == "grid-result"),
        "every grid and viewer request is a result"
    );
}

// ---- the dispatcher against the baseline (plan step 8) -----------------------------------

/// The text the dispatcher gives for a request: `answer_any_encoded` followed by
/// `encode_answer_outcome`, the entry the command line tool and the bridge call.
fn dispatcher_text(input: &[u8]) -> String {
    encode_answer_outcome(&answer_any_encoded(input))
}

/// The baseline, by label.
fn baseline_by_label() -> Vec<BaselineLine> {
    let (_, lines) = parse_baseline(&read_text(BASELINE_PATH));
    assert_eq!(lines.len(), CASE_COUNT, "the baseline's cases");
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
    match line.kind.as_str() {
        "error" => {
            let expected = line.text.as_deref().expect("an error line holds its text");
            assert_eq!(
                text, expected,
                "{}: {what}: the error text differs from the baseline",
                line.label
            );
        }
        "grid-result" => {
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
        other => panic!("{}: a baseline line of kind {other}", line.label),
    }
}

/// The 16 grid and 2 viewer requests, by baseline label.
fn light_set() -> Vec<Case> {
    let mut light = fixture_request_cases("fixtures/grid", "grid");
    light.extend(fixture_request_cases("fixtures/viewer", "viewer"));
    assert_eq!(
        light
            .iter()
            .filter(|case| case.label.starts_with("grid/"))
            .count(),
        16,
        "the grid requests"
    );
    assert_eq!(
        light
            .iter()
            .filter(|case| case.label.starts_with("viewer/"))
            .count(),
        2,
        "the viewer requests"
    );
    light
}

/// The start of every light-set request: the version, then the timeline.
const HEAD_0_1: &str = r#"{"version":"0.1","#;

fn after_version(case: &Case) -> String {
    let text = std::str::from_utf8(&case.input).expect("a text request");
    text.strip_prefix(HEAD_0_1)
        .unwrap_or_else(|| {
            panic!(
                "{}: a request that does not start with {HEAD_0_1}",
                case.label
            )
        })
        .to_owned()
}

#[test]
fn compat_the_dispatcher_answers_the_legacy_requests_as_the_baseline_does() {
    // The 28 raw inputs of 0.1 other than `raw/version-99-0` (checked apart, below),
    // the 16 grid and 2 viewer requests and the generated oversized request: the
    // exact text for an error, the byte length and the SHA-256 for a result.
    let baseline = baseline_by_label();
    let mut cases = raw_cases();
    cases.retain(|case| case.label != "raw/version-99-0");
    cases.extend(light_set());
    cases.push(Case {
        label: GENERATED_OVERSIZED.to_owned(),
        input: oversized_request(),
    });
    assert_eq!(cases.len(), 28 + 16 + 2 + 1, "the cases compared");
    for case in &cases {
        let line = baseline_line(&baseline, &case.label);
        assert_is_baseline(line, &dispatcher_text(&case.input), "the dispatcher");
    }
}

#[test]
fn compat_version_99_0_is_the_one_baseline_line_that_changes() {
    let baseline = baseline_by_label();

    // The baseline lines that are `unsupported-version` errors: exactly one. All
    // 821 matrix requests are version 0.1, so none of them is among them.
    let unsupported: Vec<&str> = baseline
        .iter()
        .filter(|line| {
            line.kind == "error"
                && line
                    .text
                    .as_deref()
                    .is_some_and(|text| text.contains(r#""code":"unsupported-version""#))
        })
        .map(|line| line.label.as_str())
        .collect();
    assert_eq!(unsupported, ["raw/version-99-0"]);

    // The baseline error with only the two edits the supported list makes.
    let old = baseline_line(&baseline, "raw/version-99-0")
        .text
        .clone()
        .expect("an error line holds its text");
    let (message_old, message_new) = (
        "Supported versions: 0.1.",
        "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
    );
    let (list_old, list_new) = (
        r#""supportedVersions":["0.1"]"#,
        r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
    );
    assert_eq!(old.matches(message_old).count(), 1);
    assert_eq!(old.matches(list_old).count(), 1);
    let edited = old
        .replace(message_old, message_new)
        .replace(list_old, list_new);
    assert_ne!(edited, old);

    // The committed expected response of the fixture is that text, and the
    // dispatcher answers it. The literal expected answer is written out too, so
    // it does not depend on the supported-version constant.
    let case = parse_raw_input_case(&read_text("fixtures/raw/version-99-0.json"))
        .expect("a raw-input case");
    let committed = encode_error(&case.expected);
    assert_eq!(committed, edited, "the committed expected response");
    assert_eq!(
        committed,
        concat!(
            r#"{"kind":"error","version":"0.1","requestedVersion":"99.0","#,
            r#""code":"unsupported-version","message":"Contract version 99.0 is not supported. "#,
            r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
        ),
        "the literal expected response"
    );
    assert_eq!(dispatcher_text(&case.input.to_bytes()), committed);
    let error = answer_any_encoded(&case.input.to_bytes()).expect_err("an unsupported version");
    assert_eq!(error.code, ErrorCode::UnsupportedVersion);
    assert_eq!(error.version, "0.1", "found before a version is identified");
}

#[test]
fn compat_the_light_set_replayed_under_0_2_gives_the_baseline_answers_with_only_the_version_changed()
 {
    // The leading version rewritten to 0.2, once with `operation` omitted and once
    // with `"operation":"grid"` right after it. Each is a result, so it carries
    // 0.2; with that leading version written back to 0.1 (in place, the same
    // length) it is the baseline line.
    let baseline = baseline_by_label();
    let result_head = r#"{"kind":"grid-result","version":"0.2","#;
    let mut checked = 0;
    for case in light_set() {
        let tail = after_version(&case);
        for (variant, request) in [
            ("omitted", format!(r#"{{"version":"0.2",{tail}"#)),
            (
                "grid",
                format!(r#"{{"version":"0.2","operation":"grid",{tail}"#),
            ),
        ] {
            let name = format!("replay-0-2/{variant}/{}", case.label);
            let text = dispatcher_text(request.as_bytes());
            let rest = text.strip_prefix(result_head).unwrap_or_else(|| {
                let start: String = text.chars().take(80).collect();
                panic!("{name}: not a 0.2 grid result: {start}")
            });
            let restored = format!(r#"{{"kind":"grid-result","version":"0.1",{rest}"#);
            assert_eq!(
                restored.len(),
                text.len(),
                "{name}: the version has the same length"
            );
            assert_is_baseline(baseline_line(&baseline, &case.label), &restored, &name);
            checked += 1;
        }
    }
    assert_eq!(checked, 36, "18 requests, replayed twice");
}

#[test]
fn compat_a_0_1_request_naming_an_operation_is_unknown_field_even_as_grid() {
    // `"operation":"grid"` right after the version of a 0.1 request: refused as
    // `unknown-field` on `operation`, in the 0.1 error envelope (D1, D2).
    let mut checked = 0;
    for case in light_set() {
        let request = format!(
            r#"{{"version":"0.1","operation":"grid",{}"#,
            after_version(&case)
        );
        let error = answer_any_encoded(request.as_bytes())
            .expect_err(&format!("{}: a refusal", case.label));
        assert_eq!(error.code, ErrorCode::InvalidField, "{}", case.label);
        assert_eq!(error.field.as_deref(), Some("operation"), "{}", case.label);
        assert_eq!(
            error.rule.as_deref(),
            Some("unknown-field"),
            "{}",
            case.label
        );
        assert_eq!(error.version, "0.1", "{}", case.label);
        checked += 1;
    }
    assert_eq!(checked, 18, "16 grid and 2 viewer requests");
}
