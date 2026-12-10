//! The frozen 0.3 baseline for contract 0.4 (plan step 1).
//!
//! `fixtures/compat/outcomes-0-3.tsv` records what the **unchanged 0.3 build**
//! (`main` at `dc25b11`) answered to every request the 0.3 checks know:
//!
//! * the 21 operation fixtures 0.3 added (12 `locate`, 9 `offset`);
//! * the 20 raw cases 0.3 added, and `version-99-0` in its 0.3 form (the
//!   unsupported-version answer lists `0.1`, `0.2` and `0.3`); the raw case
//!   `unsupported-version-0-9` is one of the 20;
//! * the 20 shared inverse pairs as `locate` requests, each from its `time` and
//!   from its `elapsedSeconds`, single and as a batch (46 requests);
//! * 400 seeded generated `locate` and `offset` requests whose texts are kept in
//!   `fixtures/compat/generated-0-3.jsonl`;
//! * the whole case list of the 0.2 record (14 operation fixtures, 20 raw cases,
//!   23 inverse `resolve` requests, 400 generated `resolve` and `reexpress`
//!   requests read from `generated-0-2.jsonl`), as the 0.3 build answers it,
//!   under labels that start with `0-2/`.
//!
//! Contract 0.4 must answer each of them as the baseline does; the exceptions,
//! the unsupported-version cases, are checked apart by the checks that read the
//! file.
//!
//! The record is immutable by construction, as the 0.1 and 0.2 records are:
//!
//! * it is written once, by [`capture_outcomes_0_3`], which calls only the 0.3
//!   build's `answer_any_encoded` and `encode_answer_outcome`;
//! * the capture refuses to run unless the four `src` folders of the contract,
//!   engine, CLI and bridge crates are the very trees recorded below (so it cannot
//!   run after any source edit), and it refuses to overwrite a file that exists;
//! * [`baseline_is_the_frozen_0_3_capture`] checks the header against the same
//!   constants, the digest of the generated requests, the data lines and the
//!   labels; [`the_frozen_records_keep_their_hashes`] checks the SHA-256 of the
//!   frozen files. No other test or tool writes the files.
//!
//! The file is tab-separated, one case per line, after the header lines that
//! start with `#`:
//!
//! ```text
//! label <TAB> kind <TAB> byte length <TAB> SHA-256 [<TAB> the full text of an error]
//! ```
//!
//! `kind` is `grid-result`, `resolve-result`, `reexpress-result`,
//! `locate-result`, `offset-result` or `error`. The length and the digest are
//! those of the exact response text, no trailing newline. An error is small, so
//! its text is kept whole; a result is kept as its digest only.
//!
//! Capture, once, on the unchanged tree (release mode, with a time limit):
//!
//! ```text
//! cargo test --release -p timetravel-engine --locked --test compat_0_4 -- --ignored --exact capture_outcomes_0_3
//! ```
//!
//! # The 0.4 dispatcher against the three frozen records (plan step 9)
//!
//! The second half of the file reads the three immutable records
//! (`outcomes-0-1.tsv`, `outcomes-0-2.tsv` and `outcomes-0-3.tsv`, with
//! `generated-0-2.jsonl` and `generated-0-3.jsonl`) and never writes them. The
//! 0.4 dispatcher, `answer_any_encoded` followed by `encode_answer_outcome` (the
//! entry the command line tool and the bridge call), must answer every request of
//! a record as the record does: the exact text for an error, the byte length and
//! the SHA-256 for a result. The documented exception is the unsupported-version
//! answer, which lists four versions now: `version-99-0` in all three records and
//! `unsupported-version-0-9` in the 0.3 record. Those lines are found in the data
//! (never listed by hand), checked apart, and each must be its committed new
//! answer.
//!
//! The replays rewrite the leading version of a request to `0.4` and expect the
//! record's answer with only the version at the start of the answer changed (0.4
//! where the version was identified, 0.1 for an error found before): the grid and
//! viewer requests with `operation` omitted and named `grid`; the 0.2 record and
//! the 0.3 record's own cases with the operation they name. A request that names
//! an operation its own version did not recognize and 0.4 now does is excluded
//! from the rewrite: the exclusion sets are asserted exactly, each excluded
//! request is shown to give the exact record answer under its own version, and
//! its exact 0.4 answer is written out. The 821 matrix requests are the ignored
//! `matrix.rs` tests (the same replay on three surfaces); this file covers the
//! 48 other lines of the 0.1 record. The same checks on the real process and the
//! compiled WebAssembly bridge are in `agreement.rs`.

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
const COMMIT: &str = "dc25b11ff9d99680704539a05133cb245bbf99ab";

/// The git tree hash of each `src` folder the baseline comes from
/// (`git rev-parse HEAD:<folder>` at [`COMMIT`]).
const SOURCE_TREES: [(&str, &str); 4] = [
    (
        "crates/timetravel-contract/src",
        "b33e618ca8d46d5c00bfd5961bce3d0a27951e4c",
    ),
    (
        "crates/timetravel-engine/src",
        "6d1f4a05b106e2761d784e9d34692ba0776f2935",
    ),
    (
        "crates/timetravel-cli/src",
        "a836e1ee2ba9fc5c78d63cc7acfb8cd4e5e9efdb",
    ),
    (
        "crates/timetravel-bridge/src",
        "1bf4e97308588f3d84e4750e1295a4f859eeafe2",
    ),
];

const BASELINE_PATH: &str = "fixtures/compat/outcomes-0-3.tsv";
const GENERATED_PATH: &str = "fixtures/compat/generated-0-3.jsonl";

/// The frozen 0.2 record's generated requests, read for the `0-2/` cases.
const GENERATED_0_2_PATH: &str = "fixtures/compat/generated-0-2.jsonl";

/// The SHA-256 of `generated-0-2.jsonl` (frozen since 0.3).
const GENERATED_0_2_DIGEST: &str =
    "0dd68cc508b1e4351d7d65aad12b01165b3ff7d1f429dfeda9d31d2bc365da62";

/// The seed of the generated requests (SplitMix64).
const SEED: u64 = 0x0004_2026_1208_0001;

/// How many requests of each operation are generated.
const GENERATED_PER_OPERATION: usize = 200;

/// The 21 operation fixtures 0.3 added: the folders of `fixtures/` that hold them.
const OPERATION_FOLDERS: [(&str, usize); 2] = [("locate", 12), ("offset", 9)];

/// The 20 raw cases that contract 0.3 added to `fixtures/raw/`.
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

/// The raw case whose answer changes in 0.4 (the supported list); in the record
/// it holds the 0.3 answer.
const VERSION_99_0: &str = "version-99-0";

/// The operation fixtures of 0.2: folder and number of files.
const OPERATION_FOLDERS_0_2: [(&str, usize); 3] =
    [("envelope", 2), ("resolve", 8), ("reexpress", 4)];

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

/// The offset units and how many of each unit a generated amount may span.
const UNITS: [(&str, u64); 5] = [
    ("frames", 5000),
    ("seconds", 10),
    ("whole-notes", 4),
    ("bars", 6),
    ("spans", 8),
];

fn fraction_text(numerator: &str, denominator: u64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

fn coordinate_text(generator: &mut Generator, spans: u64) -> String {
    let denominator = 2 + generator.below(12);
    let numerator = generator.below(denominator);
    let span = 1 + generator.below(spans);
    let bar = 1 + generator.below(400);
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

/// One time of a `locate` request: a frame, a frame with a remainder, or seconds.
fn time_text(generator: &mut Generator) -> String {
    match generator.below(3) {
        0 => format!(r#"{{"frame":"{}"}}"#, generator.below(5_000_000)),
        1 => {
            let denominator = 2 + generator.below(12);
            format!(
                r#"{{"frame":"{}","remainder":{}}}"#,
                generator.below(5_000_000),
                fraction_text(&generator.below(denominator).to_string(), denominator),
            )
        }
        _ => {
            let denominator = 1 + generator.below(12);
            let numerator = generator.below(denominator * 3000);
            format!(
                r#"{{"seconds":{}}}"#,
                fraction_text(&numerator.to_string(), denominator)
            )
        }
    }
}

fn generated_locate(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let count = 1 + generator.below(6);
    let times: Vec<String> = (0..count).map(|_| time_text(generator)).collect();
    format!(
        r#"{{"version":"0.3","operation":"locate",{},"times":[{}]{}{}}}"#,
        timeline.fields,
        times.join(","),
        divisions_text(generator),
        rounding_text(generator),
    )
}

/// One item of an `offset` request: a coordinate and a signed amount in a unit.
fn item_text(generator: &mut Generator, spans: u64) -> String {
    let from = coordinate_text(generator, spans);
    let (unit, reach) = *generator.pick(&UNITS);
    let denominator = 1 + generator.below(12);
    let magnitude = generator.below(denominator * reach);
    let numerator = if magnitude > 0 && generator.below(8) == 0 {
        format!("-{magnitude}")
    } else {
        magnitude.to_string()
    };
    format!(
        r#"{{"from":{from},"by":{{"amount":{},"unit":"{unit}"}}}}"#,
        fraction_text(&numerator, denominator),
    )
}

fn generated_offset(generator: &mut Generator) -> String {
    let timeline = generator.pick(&TIMELINES);
    let count = 1 + generator.below(5);
    let items: Vec<String> = (0..count)
        .map(|_| item_text(generator, timeline.spans))
        .collect();
    format!(
        r#"{{"version":"0.3","operation":"offset",{},"items":[{}]{}{}}}"#,
        timeline.fields,
        items.join(","),
        divisions_text(generator),
        rounding_text(generator),
    )
}

/// The generated requests, in file order: locate first, then offset.
fn generated_requests() -> Vec<(String, String)> {
    let mut generator = Generator(SEED);
    let mut requests = Vec::new();
    for number in 1..=GENERATED_PER_OPERATION {
        requests.push((
            format!("gen/locate/{number}"),
            generated_locate(&mut generator),
        ));
    }
    for number in 1..=GENERATED_PER_OPERATION {
        requests.push((
            format!("gen/offset/{number}"),
            generated_offset(&mut generator),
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

/// The operation fixtures of a set of folders; each folder holds exactly the
/// number of files expected.
fn operation_cases(folders: &[(&str, usize)], prefix: &str) -> Vec<Case> {
    let mut cases = Vec::new();
    for (folder, expected_count) in folders {
        let files = json_files(&format!("fixtures/{folder}"));
        assert_eq!(files.len(), *expected_count, "the {folder} fixtures");
        for (name, text) in files {
            let example =
                parse_operation_example(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            cases.push(Case {
                label: format!("{prefix}op/{folder}/{name}"),
                input: example.request.into_bytes(),
            });
        }
    }
    cases
}

/// The raw cases of `added`, and `version-99-0`, sorted by name.
fn raw_cases(added: &[&str], prefix: &str) -> Vec<Case> {
    let files = json_files("fixtures/raw");
    let mut names: Vec<&str> = added.to_vec();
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
                label: format!("{prefix}raw/{name}"),
                input: case.input.to_bytes(),
            }
        })
        .collect()
}

/// The 20 shared inverse pairs as `locate` requests: each pair alone and the
/// whole case as a batch, from the time and from the elapsed seconds.
fn inverse_locate_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    let mut pairs = 0;
    for (name, text) in json_files("fixtures/inverse") {
        let inverse = parse_inverse_case(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        for index in 0..inverse.pairs.len() {
            pairs += 1;
            for (from_seconds, source) in [(false, "time"), (true, "seconds")] {
                cases.push(Case {
                    label: format!("inverse-locate/{}/pair-{index}/{source}", inverse.name),
                    input: inverse
                        .locate_request_text(&[index], from_seconds)
                        .into_bytes(),
                });
            }
        }
        let all: Vec<usize> = (0..inverse.pairs.len()).collect();
        for (from_seconds, source) in [(false, "time"), (true, "seconds")] {
            cases.push(Case {
                label: format!("inverse-locate/{}/batch-{source}", inverse.name),
                input: inverse.locate_request_text(&all, from_seconds).into_bytes(),
            });
        }
    }
    assert_eq!(pairs, 20, "the 20 shared inverse pairs");
    cases
}

/// The 20 shared inverse pairs as `resolve` requests (the 0.2 record's cases).
fn inverse_resolve_cases() -> Vec<Case> {
    let mut cases = Vec::new();
    for (name, text) in json_files("fixtures/inverse") {
        let inverse = parse_inverse_case(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
        for index in 0..inverse.pairs.len() {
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

/// The 400 generated requests of the 0.2 record, as stored in the frozen file:
/// 200 `resolve` and then 200 `reexpress`.
fn generated_0_2_cases() -> Vec<Case> {
    let text = read_text(GENERATED_0_2_PATH);
    assert_eq!(
        sha256_hex(text.as_bytes()),
        GENERATED_0_2_DIGEST,
        "{GENERATED_0_2_PATH} is not the frozen file"
    );
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2 * GENERATED_PER_OPERATION);
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let (operation, number) = if index < GENERATED_PER_OPERATION {
                ("resolve", index + 1)
            } else {
                ("reexpress", index + 1 - GENERATED_PER_OPERATION)
            };
            Case {
                label: format!("gen/{operation}/{number}"),
                input: line.as_bytes().to_vec(),
            }
        })
        .collect()
}

/// The 0.2 record's case list, in its order, under the label prefix `0-2/`.
fn cases_of_0_2() -> Vec<Case> {
    let mut cases = operation_cases(&OPERATION_FOLDERS_0_2, "");
    cases.extend(raw_cases(&RAW_ADDED_FOR_0_2, ""));
    cases.extend(inverse_resolve_cases());
    cases.extend(generated_0_2_cases());
    for case in &mut cases {
        case.label = format!("0-2/{}", case.label);
    }
    cases
}

/// Every case of the record, in file order.
fn all_cases() -> Vec<Case> {
    let mut cases = operation_cases(&OPERATION_FOLDERS, "");
    cases.extend(raw_cases(&RAW_ADDED_FOR_0_3, ""));
    cases.extend(inverse_locate_cases());
    cases.extend(generated_cases());
    cases.extend(cases_of_0_2());
    cases
}

/// The number of cases: 21 operation fixtures, 21 raw cases, 46 inverse `locate`
/// requests, 400 generated requests, and the 0.2 record's 457 cases (14 operation
/// fixtures, 20 raw cases, 20 pairs and 3 batches, and 400 generated requests).
const CASE_COUNT: usize = 21 + 21 + 46 + 400 + (14 + 20 + 23 + 400);

// ---- the header --------------------------------------------------------------------------

/// The header lines the file must start with, in order.
fn expected_header(generated_digest: &str) -> Vec<String> {
    let mut header = vec![
        "# The frozen 0.3 baseline (contract 0.4, plan step 1). Never rewritten.".to_owned(),
        format!("# commit: {COMMIT}"),
    ];
    for (folder, tree) in SOURCE_TREES {
        header.push(format!("# tree {folder}: {tree}"));
    }
    header.push(format!("# cases: {CASE_COUNT}"));
    header.push(format!(
        "# generated requests: {GENERATED_PATH} (SplitMix64 seed {SEED:#x}, {GENERATED_PER_OPERATION} locate then {GENERATED_PER_OPERATION} offset), SHA-256 {generated_digest}"
    ));
    header.push(format!(
        "# the 0.2 record's cases (labels 0-2/...) are answered by this build; their generated requests are {GENERATED_0_2_PATH}, SHA-256 {GENERATED_0_2_DIGEST}"
    ));
    header.push(
        "# columns: label, kind (grid-result, resolve-result, reexpress-result, locate-result, offset-result or error), byte length of the response text, SHA-256 of it, and for an error the full text"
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
    "grid-result",
    "resolve-result",
    "reexpress-result",
    "locate-result",
    "offset-result",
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

/// Writes `fixtures/compat/outcomes-0-3.tsv` and `generated-0-3.jsonl` once,
/// from the unchanged 0.3 build.
#[test]
#[ignore = "writes fixtures/compat/outcomes-0-3.tsv and generated-0-3.jsonl once, on the unchanged tree; run with --ignored --exact capture_outcomes_0_3 (release mode)"]
fn capture_outcomes_0_3() {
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

#[test]
fn baseline_is_the_frozen_0_3_capture() {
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
        assert_digest_shape(line);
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
            (kind, None) if RESULT_KINDS.contains(&kind) => {}
            _ => panic!("{}: a line that does not fit its kind", line.label),
        }
    }
}

#[test]
fn baseline_0_3_holds_the_kinds_and_the_two_unsupported_version_answers() {
    let (_, lines) = parse_baseline(&read_text(BASELINE_PATH));
    let line = |label: &str| {
        lines
            .iter()
            .find(|line| line.label == label)
            .unwrap_or_else(|| panic!("the baseline has no line {label}"))
    };

    // Every raw 0.3 case is an error, every inverse `locate` request a result.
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
            .filter(|line| line.label.starts_with("inverse-locate/"))
            .all(|line| line.kind == "locate-result"),
        "every inverse locate request is a locate result"
    );
    assert!(
        lines
            .iter()
            .filter(|line| line.label.starts_with("op/locate/"))
            .all(|line| line.kind == "locate-result"),
        "every locate fixture is a locate result"
    );
    assert!(
        lines
            .iter()
            .filter(|line| line.label.starts_with("op/offset/"))
            .all(|line| line.kind == "offset-result"),
        "every offset fixture is an offset result"
    );
    for (prefix, kind) in [
        ("gen/locate/", "locate-result"),
        ("gen/offset/", "offset-result"),
        ("0-2/gen/resolve/", "resolve-result"),
        ("0-2/gen/reexpress/", "reexpress-result"),
    ] {
        assert!(
            lines
                .iter()
                .any(|line| line.label.starts_with(prefix) && line.kind == kind),
            "{prefix}: the record holds a {kind}"
        );
    }

    // The two unsupported-version lines hold the 0.3 answer: the three versions.
    let unsupported: Vec<&str> = lines
        .iter()
        .filter(|line| {
            line.text
                .as_deref()
                .is_some_and(|text| text.contains(r#""code":"unsupported-version""#))
        })
        .map(|line| line.label.as_str())
        .collect();
    assert_eq!(
        unsupported,
        [
            "raw/unsupported-version-0-9",
            "raw/version-99-0",
            "0-2/raw/version-99-0"
        ],
        "the unsupported-version lines of the 0.3 record"
    );
    for label in unsupported {
        let text = line(label)
            .text
            .as_deref()
            .expect("an error holds its text");
        assert!(
            text.contains(r#""supportedVersions":["0.1","0.2","0.3"]"#),
            "{label}: lists the three supported versions: {text}"
        );
    }
}

// ---- the five frozen files never change --------------------------------------------------

/// The SHA-256 of the frozen records, as committed.
const FROZEN_HASHES: [(&str, &str); 3] = [
    (
        "fixtures/compat/outcomes-0-1.tsv",
        "603067c635e1d3881d8d74e793528001cc1e20bf17d9ab67a0be7cd838231f7d",
    ),
    (
        "fixtures/compat/outcomes-0-2.tsv",
        "444803b0dfaee1eb824681fad642d96c08451869354e040fc0a954662d403236",
    ),
    (GENERATED_0_2_PATH, GENERATED_0_2_DIGEST),
];

#[test]
fn the_frozen_records_keep_their_hashes() {
    for (path, expected) in FROZEN_HASHES {
        assert_eq!(
            sha256_hex(read_text(path).as_bytes()),
            expected,
            "{path} is a frozen record and has changed"
        );
    }
    // The two 0.3 files: the generated requests' digest is in the header (checked
    // by `baseline_is_the_frozen_0_3_capture`), and the record itself is hashed here.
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

/// The SHA-256 of `outcomes-0-3.tsv`, as captured.
const BASELINE_DIGEST: &str = "6bf6e12205f5ed855107dc11202f5e3acd24f21e8b08765333d46aab8193b9cf";

/// The SHA-256 of `generated-0-3.jsonl`, as captured.
const GENERATED_DIGEST: &str = "24e6577fa559f795e0958719354945a160916063be81c74aa217378446969488";

// ---- the three records, read (plan step 9) ------------------------------------------------

const RECORD_0_1_PATH: &str = "fixtures/compat/outcomes-0-1.tsv";
const RECORD_0_2_PATH: &str = "fixtures/compat/outcomes-0-2.tsv";

/// The cases of the 0.1 record (821 matrix requests, 29 raw inputs, 16 grid and 2
/// viewer requests, the oversized request) and of the 0.2 record.
const RECORD_0_1_CASES: usize = 869;
const RECORD_0_2_CASES: usize = 457;

/// The 0.1 record's lines that are not matrix requests: 29 raw, 16 grid, 2 viewer
/// and the generated oversized request.
const RECORD_0_1_CASES_WITHOUT_THE_MATRIX: usize = 29 + 16 + 2 + 1;

const GENERATED_OVERSIZED: &str = "generated/oversized-request";

/// The 38 raw cases that contract 0.4 adds to `fixtures/raw/`: not part of any
/// record (the 0.1 record holds the 29 raw inputs of 0.1, the 0.2 record 20, the
/// 0.3 record 21).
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

/// The start of a request of each older version: the version first.
const HEAD_0_1: &str = r#"{"version":"0.1","#;
const HEAD_0_2: &str = r#"{"version":"0.2","#;
const HEAD_0_3: &str = r#"{"version":"0.3","#;

/// The text the dispatcher gives for a request: `answer_any_encoded` followed by
/// `encode_answer_outcome`, the entry the command line tool and the bridge call.
fn dispatcher_text(input: &[u8]) -> String {
    encode_answer_outcome(&answer_any_encoded(input))
}

fn record(path: &str, cases: usize) -> Vec<BaselineLine> {
    let (_, lines) = parse_baseline(&read_text(path));
    assert_eq!(lines.len(), cases, "{path}: the cases of the record");
    lines
}

fn record_0_1() -> Vec<BaselineLine> {
    record(RECORD_0_1_PATH, RECORD_0_1_CASES)
}

fn record_0_2() -> Vec<BaselineLine> {
    record(RECORD_0_2_PATH, RECORD_0_2_CASES)
}

fn record_0_3() -> Vec<BaselineLine> {
    record(BASELINE_PATH, CASE_COUNT)
}

fn baseline_line<'a>(lines: &'a [BaselineLine], label: &str) -> &'a BaselineLine {
    lines
        .iter()
        .find(|line| line.label == label)
        .unwrap_or_else(|| panic!("the record has no line {label}"))
}

/// Requires `text` to be the record's answer: the exact text for an error, the
/// byte length and the SHA-256 for a result. A mismatch names the label.
fn assert_is_baseline(line: &BaselineLine, text: &str, what: &str) {
    if line.kind == "error" {
        let expected = line.text.as_deref().expect("an error line holds its text");
        assert_eq!(
            text, expected,
            "{}: {what}: the error text differs from the record",
            line.label
        );
    } else {
        assert_eq!(
            text.len(),
            line.length,
            "{}: {what}: the byte length of the result differs from the record",
            line.label
        );
        assert_eq!(
            sha256_hex(text.as_bytes()),
            line.digest,
            "{}: {what}: the SHA-256 of the result differs from the record",
            line.label
        );
    }
}

/// The labels of the unsupported-version errors among a record's lines.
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

/// The cases of the 0.1 record other than the 821 matrix requests (which are the
/// ignored `matrix.rs` tests): the 29 raw inputs of 0.1 (the files of
/// `fixtures/raw/` without those 0.2, 0.3 and 0.4 added), the 16 grid and 2
/// viewer requests, and the request one byte over the cap.
fn cases_of_0_1_without_the_matrix() -> Vec<Case> {
    let added: Vec<&str> = RAW_ADDED_FOR_0_2
        .iter()
        .chain(&RAW_ADDED_FOR_0_3)
        .chain(&RAW_ADDED_FOR_0_4)
        .copied()
        .collect();
    let mut cases: Vec<Case> = json_files("fixtures/raw")
        .into_iter()
        .filter(|(name, _)| !added.contains(&name.as_str()))
        .map(|(name, text)| {
            let case =
                parse_raw_input_case(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            Case {
                label: format!("raw/{name}"),
                input: case.input.to_bytes(),
            }
        })
        .collect();
    for (folder, prefix) in [("fixtures/grid", "grid"), ("fixtures/viewer", "viewer")] {
        for (name, text) in json_files(folder) {
            let fixture =
                parse_grid_fixture(&text).unwrap_or_else(|error| panic!("{name}: {error:?}"));
            cases.push(Case {
                label: format!("{prefix}/{name}"),
                input: fixture.request.into_bytes(),
            });
        }
    }
    // One byte over the request cap, generated and never stored.
    let mut oversized = br#"{"version":"0.1"}"#.to_vec();
    oversized.resize(timetravel_contract::limits::REQUEST_BYTES + 1, b' ');
    cases.push(Case {
        label: GENERATED_OVERSIZED.to_owned(),
        input: oversized,
    });
    assert_eq!(cases.len(), RECORD_0_1_CASES_WITHOUT_THE_MATRIX);
    cases
}

/// The 16 grid and 2 viewer requests, by the 0.1 record's label.
fn light_set() -> Vec<Case> {
    let light: Vec<Case> = cases_of_0_1_without_the_matrix()
        .into_iter()
        .filter(|case| case.label.starts_with("grid/") || case.label.starts_with("viewer/"))
        .collect();
    assert_eq!(light.len(), 18, "16 grid and 2 viewer requests");
    light
}

/// The 0.2 record's cases, in its order, under the labels the 0.2 record uses.
fn cases_of_the_0_2_record() -> Vec<Case> {
    let mut cases = cases_of_0_2();
    for case in &mut cases {
        case.label = case
            .label
            .strip_prefix("0-2/")
            .expect("a 0-2/ label")
            .to_owned();
    }
    cases
}

/// The 0.3 record's own cases: all of them but the 457 of the 0.2 record that it
/// repeats under the labels `0-2/...`.
fn cases_of_the_0_3_record_alone() -> Vec<Case> {
    let cases: Vec<Case> = all_cases()
        .into_iter()
        .filter(|case| !case.label.starts_with("0-2/"))
        .collect();
    assert_eq!(cases.len(), CASE_COUNT - RECORD_0_2_CASES);
    cases
}

// ---- the dispatcher answers every case of the three records as the record does -----------

/// The unsupported-version lines of each record: the answers that change.
const CHANGED_0_1: [&str; 1] = ["raw/version-99-0"];
const CHANGED_0_2: [&str; 1] = ["raw/version-99-0"];
const CHANGED_0_3: [&str; 3] = [
    "raw/unsupported-version-0-9",
    "raw/version-99-0",
    "0-2/raw/version-99-0",
];

#[test]
fn compat_0_4_the_dispatcher_answers_every_0_1_case_but_the_matrix_as_the_record_does() {
    // The 28 raw inputs of 0.1 other than `raw/version-99-0` (checked apart), the 16
    // grid and 2 viewer requests and the oversized request. The 821 matrix requests
    // are the ignored tests of `matrix.rs`, on three surfaces.
    let record = record_0_1();
    assert_eq!(
        record
            .iter()
            .filter(|line| line.label.starts_with("matrix/"))
            .count(),
        821
    );
    let mut compared = 0;
    for case in cases_of_0_1_without_the_matrix() {
        if CHANGED_0_1.contains(&case.label.as_str()) {
            continue;
        }
        assert_is_baseline(
            baseline_line(&record, &case.label),
            &dispatcher_text(&case.input),
            "the 0.4 dispatcher",
        );
        compared += 1;
    }
    assert_eq!(
        compared,
        RECORD_0_1_CASES_WITHOUT_THE_MATRIX - CHANGED_0_1.len()
    );
}

#[test]
fn compat_0_4_the_dispatcher_answers_every_0_2_case_as_the_record_does() {
    // The 14 operation fixtures, the 19 raw cases 0.2 added, `raw/version-99-0`, the
    // 23 inverse `resolve` requests and the 400 generated requests of the 0.2 record
    // (`generated-0-2.jsonl`), but the one that changes.
    let record = record_0_2();
    let mut compared = 0;
    for case in cases_of_the_0_2_record() {
        if CHANGED_0_2.contains(&case.label.as_str()) {
            continue;
        }
        assert_is_baseline(
            baseline_line(&record, &case.label),
            &dispatcher_text(&case.input),
            "the 0.4 dispatcher",
        );
        compared += 1;
    }
    assert_eq!(compared, RECORD_0_2_CASES - CHANGED_0_2.len());
}

#[test]
fn compat_0_4_the_dispatcher_answers_every_0_3_case_as_the_record_does() {
    // The 21 `locate` and `offset` fixtures, the 20 raw cases 0.3 added and
    // `raw/version-99-0`, the 46 inverse `locate` requests, the 400 generated
    // requests of `generated-0-3.jsonl`, and the 457 cases of the 0.2 record under
    // the labels `0-2/...`, as the 0.3 build answered them: all but the three that
    // change.
    let record = record_0_3();
    let mut compared = 0;
    for case in all_cases() {
        if CHANGED_0_3.contains(&case.label.as_str()) {
            continue;
        }
        assert_is_baseline(
            baseline_line(&record, &case.label),
            &dispatcher_text(&case.input),
            "the 0.4 dispatcher",
        );
        compared += 1;
    }
    assert_eq!(compared, CASE_COUNT - CHANGED_0_3.len());
}

#[test]
fn compat_0_4_the_0_3_record_repeats_the_0_2_record_but_for_the_unsupported_version() {
    // The 0.3 build answered the 0.2 cases as the 0.2 build did, except the
    // unsupported version, whose list had grown from two to three versions. So the
    // two records agree line for line on everything else, which ties the `0-2/` part
    // of the 0.3 record to the 0.2 record.
    let (zero_two, zero_three) = (record_0_2(), record_0_3());
    let mut compared = 0;
    for line in &zero_two {
        let repeated = baseline_line(&zero_three, &format!("0-2/{}", line.label));
        if line.label == "raw/version-99-0" {
            assert_ne!(line.digest, repeated.digest, "the supported list grew");
            continue;
        }
        assert_eq!(line.kind, repeated.kind, "{}", line.label);
        assert_eq!(line.length, repeated.length, "{}", line.label);
        assert_eq!(line.digest, repeated.digest, "{}", line.label);
        assert_eq!(line.text, repeated.text, "{}", line.label);
        compared += 1;
    }
    assert_eq!(compared, RECORD_0_2_CASES - 1);
}

// ---- the unsupported-version answers, apart ------------------------------------------------

/// The unsupported-version error of 0.5 for a requested version, written out: the
/// 0.1 envelope (an unsupported version is found before one is identified), the
/// version as named, and the eight supported versions. The two sentences that list
/// the versions are literal text here, not built from `SUPPORTED_VERSIONS`.
fn unsupported_text(requested: &str) -> String {
    format!(
        concat!(
            r#"{{"kind":"error","version":"0.1","requestedVersion":"{requested}","#,
            r#""code":"unsupported-version","message":"Contract version {requested} is not supported. "#,
            r#"Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}}"#
        ),
        requested = requested
    )
}

#[test]
fn compat_0_4_the_unsupported_version_lines_are_the_only_lines_that_change_and_each_is_its_committed_answer()
 {
    // The records' unsupported-version lines, found in the data, are exactly the ones
    // that were known: `version-99-0` in all three records, and
    // `unsupported-version-0-9` in the 0.3 record. (All 821 matrix requests are
    // version 0.1, so none of them is among them.)
    let (zero_one, zero_two, zero_three) = (record_0_1(), record_0_2(), record_0_3());
    assert_eq!(unsupported_version_labels(&zero_one), CHANGED_0_1);
    assert_eq!(unsupported_version_labels(&zero_two), CHANGED_0_2);
    assert_eq!(unsupported_version_labels(&zero_three), CHANGED_0_3);

    // Each record's error, with only the sentence's list and the supported list
    // changed, is the committed new answer of the fixture it came from, which the
    // dispatcher gives and which is the text written out above.
    let changes: [(&str, &BaselineLine, &str, &str, &str); 5] = [
        (
            "0.1 record",
            baseline_line(&zero_one, "raw/version-99-0"),
            "version-99-0",
            "Supported versions: 0.1.",
            r#""supportedVersions":["0.1"]"#,
        ),
        (
            "0.2 record",
            baseline_line(&zero_two, "raw/version-99-0"),
            "version-99-0",
            "Supported versions: 0.1, 0.2.",
            r#""supportedVersions":["0.1","0.2"]"#,
        ),
        (
            "0.3 record",
            baseline_line(&zero_three, "raw/version-99-0"),
            "version-99-0",
            "Supported versions: 0.1, 0.2, 0.3.",
            r#""supportedVersions":["0.1","0.2","0.3"]"#,
        ),
        (
            "0.3 record, 0-2/",
            baseline_line(&zero_three, "0-2/raw/version-99-0"),
            "version-99-0",
            "Supported versions: 0.1, 0.2, 0.3.",
            r#""supportedVersions":["0.1","0.2","0.3"]"#,
        ),
        (
            "0.3 record",
            baseline_line(&zero_three, "raw/unsupported-version-0-9"),
            "unsupported-version-0-9",
            "Supported versions: 0.1, 0.2, 0.3.",
            r#""supportedVersions":["0.1","0.2","0.3"]"#,
        ),
    ];
    for (record_name, line, fixture, message_old, list_old) in changes {
        let case = parse_raw_input_case(&read_text(&format!("fixtures/raw/{fixture}.json")))
            .expect("a raw-input case");
        let committed = encode_error(&case.expected);
        let requested = case.expected.requested_version.clone().expect("a version");
        assert_eq!(committed, unsupported_text(&requested), "{fixture}");
        assert_eq!(
            dispatcher_text(&case.input.to_bytes()),
            committed,
            "{fixture}: the dispatcher"
        );

        let old = line.text.clone().expect("an error line holds its text");
        assert_eq!(old.matches(message_old).count(), 1, "{record_name}");
        assert_eq!(old.matches(list_old).count(), 1, "{record_name}");
        let edited = old
            .replace(
                message_old,
                "Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.",
            )
            .replace(
                list_old,
                r#""supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]"#,
            );
        assert_ne!(edited, old, "{record_name}");
        assert_eq!(
            edited, committed,
            "{record_name} {fixture}: the record with only the two edits"
        );
    }

    // The error is found before a version is identified: the 0.1 envelope.
    for fixture in ["version-99-0", "unsupported-version-0-9"] {
        let case = parse_raw_input_case(&read_text(&format!("fixtures/raw/{fixture}.json")))
            .expect("a raw-input case");
        let error = answer_any_encoded(&case.input.to_bytes()).expect_err("unsupported");
        assert_eq!(error.code, ErrorCode::UnsupportedVersion, "{fixture}");
        assert_eq!(error.version, "0.1", "{fixture}");
        assert_eq!(
            error.supported_versions.as_deref(),
            Some(&["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"].map(str::to_owned)[..]),
            "{fixture}"
        );
    }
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
fn compat_0_4_every_other_unsupported_version_lists_the_eight_supported_ones() {
    // The rule is general: any well-formed version this build does not support,
    // `"0.9"` first of them, is `unsupported-version` in the 0.1 envelope, naming
    // what was requested and the eight supported versions.
    for version in ["99.0", "0.11", "0.9", "1.0", "0.0", "0.10", "2.0"] {
        let request = grid_request_with_version(version);
        assert_eq!(
            dispatcher_text(request.as_bytes()),
            unsupported_text(version),
            "{version}"
        );
    }
    // 0.4 and 0.5 themselves are supported: the same request at each is a result.
    for version in ["0.4", "0.5"] {
        let supported = dispatcher_text(grid_request_with_version(version).as_bytes());
        assert!(
            supported.starts_with(&format!(r#"{{"kind":"grid-result","version":"{version}","#)),
            "{}",
            &supported[..supported.len().min(80)]
        );
    }
}

// ---- the replays under 0.4 -----------------------------------------------------------------

/// The version an answer carries, and the byte offset of its three characters: the
/// first `"version":"` of an answer is the envelope's.
fn answer_version(text: &str) -> (usize, &str) {
    let marker = r#""version":""#;
    let at = text
        .find(marker)
        .unwrap_or_else(|| panic!("an answer with no version: {text:.80}"))
        + marker.len();
    let end = at + text[at..].find('"').expect("a closing quote");
    (at, &text[at..end])
}

/// The answer to a request rewritten to 0.4, with its version written back to the
/// one the record's answer carries (the same length, in place). An answer to an
/// identified 0.4 request carries 0.4; an error found before a version was
/// identified carries 0.1 and is returned as it is.
fn written_back(text: &str, identified: bool, baseline_version: &str, name: &str) -> String {
    let (at, carried) = answer_version(text);
    if identified {
        assert_eq!(
            carried, "0.4",
            "{name}: an answer to an identified 0.4 request carries 0.4"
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
fn compat_0_4_the_light_set_replayed_under_0_4_gives_the_0_1_record_with_only_the_version_changed()
{
    // The leading version rewritten to 0.4, once with `operation` omitted and once
    // with `"operation":"grid"` right after it. Each is a result, so it carries 0.4;
    // with that version written back to 0.1 it is the 0.1 record's line.
    let record = record_0_1();
    let mut checked = 0;
    for case in light_set() {
        let text = std::str::from_utf8(&case.input).expect("a text request");
        let tail = text
            .strip_prefix(HEAD_0_1)
            .unwrap_or_else(|| panic!("{}: not a version 0.1 request", case.label));
        for (variant, request) in [
            ("omitted", format!(r#"{{"version":"0.4",{tail}"#)),
            (
                "grid",
                format!(r#"{{"version":"0.4","operation":"grid",{tail}"#),
            ),
        ] {
            let name = format!("replay-0-4/{variant}/{}", case.label);
            let answer = dispatcher_text(request.as_bytes());
            assert!(
                answer.starts_with(r#"{"kind":"grid-result","version":"0.4","#),
                "{name}: not a 0.4 grid result: {answer:.80}"
            );
            let restored = written_back(&answer, true, "0.1", &name);
            assert_eq!(restored.len(), answer.len(), "{name}");
            assert_is_baseline(baseline_line(&record, &case.label), &restored, &name);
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

/// One record's requests, split by what the 0.4 replay does with each.
struct Replay {
    /// Starts with the record's version and names no operation 0.4 newly
    /// recognizes: rewritten.
    replayed: Vec<Case>,
    /// Starts with the record's version and names an operation its own version did
    /// not recognize and 0.4 does: excluded from the rewrite.
    excluded: Vec<Case>,
    /// Does not start with the record's version (an older version, the
    /// unsupported version, input with no leading version): never rewritten.
    left_alone: Vec<Case>,
}

fn split_for_replay(cases: Vec<Case>, head: &str, newly_recognized: &[&str]) -> Replay {
    let mut split = Replay {
        replayed: Vec::new(),
        excluded: Vec::new(),
        left_alone: Vec::new(),
    };
    for case in cases {
        let named = std::str::from_utf8(&case.input)
            .ok()
            .filter(|text| text.starts_with(head))
            .map(|text| operation_named(text).map(str::to_owned));
        match named {
            None => split.left_alone.push(case),
            Some(Some(operation)) if newly_recognized.contains(&operation.as_str()) => {
                split.excluded.push(case);
            }
            Some(_) => split.replayed.push(case),
        }
    }
    split
}

/// The request with its leading version (`head`) rewritten to 0.4, nothing else
/// changed.
fn rewritten_to_0_4(case: &Case, head: &str) -> String {
    let text = std::str::from_utf8(&case.input).expect("a text request");
    let tail = text
        .strip_prefix(head)
        .unwrap_or_else(|| panic!("{}: not a request starting {head}", case.label));
    format!(r#"{{"version":"0.4",{tail}"#)
}

/// The operations the 0.2 build did not recognize and 0.4 does, and the same for 0.3.
const NEW_SINCE_0_2: [&str; 7] = [
    "locate",
    "offset",
    "phase",
    "unphase",
    "coincidence",
    "window",
    "count",
];
const NEW_SINCE_0_3: [&str; 5] = ["phase", "unphase", "coincidence", "window", "count"];

/// The 0.2 record's requests that are not rewritten: not 0.2 requests.
const LEFT_ALONE_0_2: [&str; 2] = ["raw/operation-in-0-1-request", "raw/version-99-0"];

/// The 0.2 record's requests that name an operation 0.4 newly recognizes, and the
/// 0.4 answer each is given once its version is rewritten. 0.4 recognizes
/// `locate`, and the request, which carries grid fields, is refused at its first
/// field the operation does not define.
const EXCLUDED_0_2: [(&str, &str); 1] = [(
    "raw/operation-not-in-0-2",
    r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"startBar","rule":"unknown-field","message":"The request has a field the locate operation does not define: startBar."}"#,
)];

/// The 0.3 record's own requests that are not rewritten: not 0.3 requests (a 0.1
/// request naming `locate`, a 0.2 request naming `offset`, and the two
/// unsupported versions).
const LEFT_ALONE_0_3: [&str; 4] = [
    "raw/operation-locate-in-0-1-request",
    "raw/operation-offset-in-0-2-request",
    "raw/unsupported-version-0-9",
    "raw/version-99-0",
];

/// The 0.3 record's requests that name an operation 0.4 newly recognizes: the 0.3
/// request that names `phase` (with `times`, a field `phase` does not define).
const EXCLUDED_0_3: [(&str, &str); 1] = [(
    "raw/operation-not-in-0-3",
    r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"times","rule":"unknown-field","message":"The request has a field the phase operation does not define: times."}"#,
)];

/// The replayed requests whose record's error was found before a version was
/// identified (carrying 0.1): the 0.2 record has one, the 0.3 record's own cases none.
const BEFORE_IDENTIFICATION_0_2: [&str; 1] = ["raw/duplicate-key-before-version"];
const BEFORE_IDENTIFICATION_0_3: [&str; 0] = [];

/// Replays every rewritable request of a record under 0.4 and requires the
/// record's answer with only the version changed. Returns the labels whose error
/// was found before identification.
fn replay_under_0_4<'a>(
    lines: &[BaselineLine],
    split: &'a Replay,
    head: &str,
    record_version: &str,
) -> Vec<&'a str> {
    let mut before_identification = Vec::new();
    for case in &split.replayed {
        let line = baseline_line(lines, &case.label);
        // What the record's build carried: an error has its version in its text, and
        // a result of a request of the record's version carries that version.
        let baseline_version = match &line.text {
            Some(text) => answer_version(text).1.to_owned(),
            None => record_version.to_owned(),
        };
        let identified = baseline_version == record_version;
        if !identified {
            before_identification.push(case.label.as_str());
        }
        let name = format!("replay-0-4/{}", case.label);
        let answer = dispatcher_text(rewritten_to_0_4(case, head).as_bytes());
        let restored = written_back(&answer, identified, &baseline_version, &name);
        assert_eq!(restored.len(), answer.len(), "{name}");
        assert_is_baseline(line, &restored, &name);
    }
    before_identification
}

#[test]
fn compat_0_4_the_0_2_record_replayed_under_0_4_gives_the_record_with_only_the_version_changed() {
    let record = record_0_2();
    let split = split_for_replay(cases_of_the_0_2_record(), HEAD_0_2, &NEW_SINCE_0_2);
    // The three groups are the whole record.
    assert_eq!(
        split.replayed.len() + split.excluded.len() + split.left_alone.len(),
        RECORD_0_2_CASES
    );
    let left_alone: Vec<&str> = split.left_alone.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(left_alone, LEFT_ALONE_0_2, "the requests never rewritten");

    let before = replay_under_0_4(&record, &split, HEAD_0_2, "0.2");
    assert_eq!(before, BEFORE_IDENTIFICATION_0_2);
    assert_eq!(
        split.replayed.len(),
        RECORD_0_2_CASES - LEFT_ALONE_0_2.len() - EXCLUDED_0_2.len(),
        "requests replayed"
    );
}

#[test]
fn compat_0_4_the_0_3_record_replayed_under_0_4_gives_the_record_with_only_the_version_changed() {
    let record = record_0_3();
    let split = split_for_replay(cases_of_the_0_3_record_alone(), HEAD_0_3, &NEW_SINCE_0_3);
    assert_eq!(
        split.replayed.len() + split.excluded.len() + split.left_alone.len(),
        CASE_COUNT - RECORD_0_2_CASES
    );
    let left_alone: Vec<&str> = split.left_alone.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(left_alone, LEFT_ALONE_0_3, "the requests never rewritten");

    let before = replay_under_0_4(&record, &split, HEAD_0_3, "0.3");
    assert_eq!(before, BEFORE_IDENTIFICATION_0_3);
    // 21 `locate` and `offset` fixtures, 20 raw cases and `version-99-0` less the
    // 4 left alone and 1 excluded, 46 inverse `locate` requests and 400 generated.
    assert_eq!(
        split.replayed.len(),
        (21 + 21 + 46 + 400) - LEFT_ALONE_0_3.len() - EXCLUDED_0_3.len(),
        "requests replayed"
    );
    // The replay covers every operation of 0.3 by name: the `locate` and `offset`
    // fixtures, the inverse requests and the generated requests all name theirs.
    for operation in ["locate", "offset"] {
        assert!(
            split.replayed.iter().any(|case| {
                std::str::from_utf8(&case.input)
                    .ok()
                    .and_then(operation_named)
                    == Some(operation)
            }),
            "a replayed request names {operation}"
        );
    }
}

/// Requires the excluded requests of a record to be exactly `expected`, each to give
/// the record's own answer under its own version, and the 0.4 answer written out
/// once its version is rewritten. No other request of the record names a newly
/// recognized operation anywhere in its text.
fn check_excluded(
    lines: &[BaselineLine],
    split: &Replay,
    head: &str,
    expected: &[(&str, &str)],
    newly_recognized: &[&str],
) {
    let excluded: Vec<&str> = split.excluded.iter().map(|c| c.label.as_str()).collect();
    assert_eq!(
        excluded,
        expected.iter().map(|(label, _)| *label).collect::<Vec<_>>(),
        "the requests that name an operation 0.4 newly recognizes"
    );
    for case in split.replayed.iter().chain(&split.left_alone) {
        let text = String::from_utf8_lossy(&case.input);
        for operation in newly_recognized {
            assert!(
                !text.contains(&format!(r#""operation":"{operation}""#)),
                "{} names {operation}",
                case.label
            );
        }
    }
    for (case, (label, under_0_4)) in split.excluded.iter().zip(expected) {
        assert_eq!(case.label, *label);
        // Under its own version it is still the record's exact answer.
        assert_is_baseline(
            baseline_line(lines, label),
            &dispatcher_text(&case.input),
            "unrewritten, under its own version",
        );
        // Under 0.4 the operation is recognized and the request is refused at its
        // field validation; the 0.4 version names it, since it was identified.
        assert_eq!(
            dispatcher_text(rewritten_to_0_4(case, head).as_bytes()),
            *under_0_4,
            "{label}: rewritten to 0.4"
        );
    }
}

#[test]
fn compat_0_4_the_excluded_requests_are_exactly_those_naming_an_operation_0_4_newly_recognizes() {
    check_excluded(
        &record_0_2(),
        &split_for_replay(cases_of_the_0_2_record(), HEAD_0_2, &NEW_SINCE_0_2),
        HEAD_0_2,
        &EXCLUDED_0_2,
        &NEW_SINCE_0_2,
    );
    check_excluded(
        &record_0_3(),
        &split_for_replay(cases_of_the_0_3_record_alone(), HEAD_0_3, &NEW_SINCE_0_3),
        HEAD_0_3,
        &EXCLUDED_0_3,
        &NEW_SINCE_0_3,
    );
    // The 0.1 record's requests are replayed as grid requests only (the light set
    // and the matrix); no 0.1 request in the replay names an operation, and the 0.1
    // request that does (`operation-in-0-1-request`) is never rewritten.
    for case in light_set() {
        assert!(
            !String::from_utf8_lossy(&case.input).contains(r#""operation""#),
            "{}",
            case.label
        );
    }
}

// ---- version gating of the five new operations ---------------------------------------------

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

const ONE_BAR: &str = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;

/// A field set a request may carry, with the names of its members.
struct Fields {
    names: &'static [&'static str],
    text: &'static str,
}

const GRID_FIELDS: Fields = Fields {
    names: &["startBar", "barCount", "divisions"],
    text: r#""startBar":1,"barCount":1,"divisions":[5,6]"#,
};
const WINDOW_FIELDS: Fields = Fields {
    names: &["window"],
    text: r#""window":{"firstFrame":"0","endFrameExclusive":"1"}"#,
};
const PHASE_FIELDS: Fields = Fields {
    names: &["cycleLength", "points"],
    text: r#""cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"points":[]"#,
};
const UNPHASE_FIELDS: Fields = Fields {
    names: &["cycleLength", "items"],
    text: r#""cycleLength":{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"},"items":[]"#,
};
const COINCIDENCE_FIELDS: Fields = Fields {
    names: &["cycleLengths"],
    text: r#""cycleLengths":[{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}]"#,
};
const NO_FIELDS: Fields = Fields {
    names: &[],
    text: "",
};

/// The five operations 0.4 adds, each with its own valid fields and result kind.
const NEW_OPERATIONS: [(&str, &Fields, &str); 5] = [
    ("window", &WINDOW_FIELDS, "window-result"),
    ("count", &WINDOW_FIELDS, "count-result"),
    ("phase", &PHASE_FIELDS, "phase-result"),
    ("unphase", &UNPHASE_FIELDS, "unphase-result"),
    ("coincidence", &COINCIDENCE_FIELDS, "coincidence-result"),
];

/// Where the `operation` member sits among the others.
#[derive(Clone, Copy, Debug)]
enum Placement {
    AfterVersion,
    AfterTimeline,
    Last,
}

const PLACEMENTS: [Placement; 3] = [
    Placement::AfterVersion,
    Placement::AfterTimeline,
    Placement::Last,
];

/// The request text and the member names in document order (the timeline's four
/// members are `tempo`, `meter`, `beatGrouping` and `sampleRate`).
fn gating_request(
    version: &str,
    operation: &str,
    fields: &Fields,
    placement: Placement,
) -> (String, Vec<&'static str>) {
    let operation_member = format!(r#""operation":{operation}"#);
    let mut members = vec![format!(r#""version":"{version}""#)];
    let mut names = vec!["version"];
    let timeline_names = ["tempo", "meter", "beatGrouping", "sampleRate"];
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

/// Every field set a request naming a new operation may carry: its own, the other
/// operations' own, the grid fields, and none.
fn every_field_set() -> Vec<(&'static str, &'static Fields)> {
    vec![
        ("window fields", &WINDOW_FIELDS),
        ("phase fields", &PHASE_FIELDS),
        ("unphase fields", &UNPHASE_FIELDS),
        ("coincidence fields", &COINCIDENCE_FIELDS),
        ("grid fields", &GRID_FIELDS),
        ("no fields", &NO_FIELDS),
    ]
}

#[test]
fn compat_0_4_gating_a_0_1_request_naming_a_new_operation_is_an_unknown_field() {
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
    for (operation, _, _) in NEW_OPERATIONS {
        for (shape, fields) in every_field_set() {
            for placement in PLACEMENTS {
                let (request, names) =
                    gating_request("0.1", &format!(r#""{operation}""#), fields, placement);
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
    }
    assert_eq!(checked, 5 * 6 * 3);
}

#[test]
fn compat_0_4_gating_a_0_2_request_naming_a_new_operation_keeps_the_0_2_allowed_value_error() {
    // Judged at step 3b, before any unknown field, whatever the request holds and
    // wherever `operation` sits: the exact 0.2 error with the three-name message.
    let expected = r#"{"kind":"error","version":"0.2","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve or reexpress."}"#;
    let mut checked = 0;
    for (operation, _, _) in NEW_OPERATIONS {
        for (shape, fields) in every_field_set() {
            for placement in PLACEMENTS {
                let (request, _) =
                    gating_request("0.2", &format!(r#""{operation}""#), fields, placement);
                assert_eq!(
                    dispatcher_text(request.as_bytes()),
                    expected,
                    "0.2, {operation}, {shape}, {placement:?}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 5 * 6 * 3);
    // The committed cases say the same.
    for name in ["operation-phase-in-0-2-request", "operation-not-in-0-2"] {
        let case = parse_raw_input_case(&read_text(&format!("fixtures/raw/{name}.json")))
            .expect("a raw-input case");
        assert_eq!(encode_error(&case.expected), expected, "{name}");
        assert_eq!(dispatcher_text(&case.input.to_bytes()), expected, "{name}");
    }
}

#[test]
fn compat_0_4_gating_a_0_3_request_naming_a_new_operation_keeps_the_0_3_allowed_value_error() {
    let expected = r#"{"kind":"error","version":"0.3","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate or offset."}"#;
    let mut checked = 0;
    for (operation, _, _) in NEW_OPERATIONS {
        for (shape, fields) in every_field_set() {
            for placement in PLACEMENTS {
                let (request, _) =
                    gating_request("0.3", &format!(r#""{operation}""#), fields, placement);
                assert_eq!(
                    dispatcher_text(request.as_bytes()),
                    expected,
                    "0.3, {operation}, {shape}, {placement:?}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 5 * 6 * 3);
    for name in ["operation-not-in-0-3", "operation-window-in-0-3-request"] {
        let case = parse_raw_input_case(&read_text(&format!("fixtures/raw/{name}.json")))
            .expect("a raw-input case");
        assert_eq!(encode_error(&case.expected), expected, "{name}");
        assert_eq!(dispatcher_text(&case.input.to_bytes()), expected, "{name}");
    }
    // The committed 0.1 case that names `count` says the 0.1 thing.
    let case = parse_raw_input_case(&read_text(
        "fixtures/raw/operation-count-in-0-1-request.json",
    ))
    .expect("a raw-input case");
    assert_eq!(
        dispatcher_text(&case.input.to_bytes()),
        encode_error(&case.expected)
    );
    assert!(encode_error(&case.expected).contains(
        r#""version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field""#
    ));
}

#[test]
fn compat_0_4_a_0_4_request_names_any_of_ten_operations_and_nothing_else() {
    // Anything else is `allowed-value` on `operation` with the ten-name message,
    // wherever the member sits and whatever the request holds, carrying 0.4.
    let expected = r#"{"kind":"error","version":"0.4","code":"invalid-field","field":"operation","rule":"allowed-value","message":"Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count."}"#;
    let mut checked = 0;
    for operation in [
        r#""ramp""#,
        r#""Phase""#,
        r#""""#,
        r#""window ""#,
        r#""grid ""#,
        r#""lookup""#,
    ] {
        for (shape, fields) in every_field_set() {
            for placement in PLACEMENTS {
                let (request, _) = gating_request("0.4", operation, fields, placement);
                assert_eq!(
                    dispatcher_text(request.as_bytes()),
                    expected,
                    "0.4, {operation}, {shape}, {placement:?}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 6 * 6 * 3);
    let case =
        parse_raw_input_case(&read_text("fixtures/raw/operation-not-in-0-4.json")).expect("a case");
    assert_eq!(encode_error(&case.expected), expected);
    assert_eq!(dispatcher_text(&case.input.to_bytes()), expected);

    // Each of the ten names, with its own valid fields, is not refused at the
    // operation: the five new ones give their result kind, carrying 0.4.
    for (operation, fields, kind) in NEW_OPERATIONS {
        for placement in PLACEMENTS {
            let (request, _) =
                gating_request("0.4", &format!(r#""{operation}""#), fields, placement);
            let answer = dispatcher_text(request.as_bytes());
            assert!(
                answer.starts_with(&format!(r#"{{"kind":"{kind}","version":"0.4","#)),
                "{operation}, {placement:?}: {answer:.120}"
            );
        }
    }
    for (operation, fields, kind) in [
        ("grid", &GRID_FIELDS, "grid-result"),
        (
            "locate",
            &Fields {
                names: &["times"],
                text: r#""times":[{"frame":"0"}]"#,
            },
            "locate-result",
        ),
        (
            "offset",
            &Fields {
                names: &["items"],
                text: r#""items":[]"#,
            },
            "offset-result",
        ),
    ] {
        let (request, _) = gating_request(
            "0.4",
            &format!(r#""{operation}""#),
            fields,
            Placement::AfterTimeline,
        );
        let answer = dispatcher_text(request.as_bytes());
        assert!(
            answer.starts_with(&format!(r#"{{"kind":"{kind}","version":"0.4","#)),
            "{operation}: {answer:.120}"
        );
    }
    // A cycle length of one bar is the unit the new operations' valid fields use.
    assert!(PHASE_FIELDS.text.contains(ONE_BAR));
}
