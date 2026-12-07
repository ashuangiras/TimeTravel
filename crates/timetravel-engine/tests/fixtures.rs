//! Runs every recorded fixture through the library (BR5.5, NFR10.11, NFR8.1).
//!
//! `fixtures/grid/` holds request and result pairs; `fixtures/raw/` holds raw
//! text or byte inputs with the expected error, including the two limit
//! regressions, which are never grid fixtures. The oversized input is generated
//! here and never stored. Later units run the same files unchanged.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::{
    GridFixture, OperationExample, RawInputCase, parse_grid_fixture, parse_operation_example,
    parse_raw_input_case,
};
use timetravel_contract::{
    Answer, AnswerOutcome, ContractError, ErrorCode, Outcome, decode_request, encode_answer,
    encode_answer_outcome, encode_error, limits,
};
use timetravel_engine::api::{answer, answer_any_encoded, answer_encoded};

fn directory(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

/// The `.json` files of a fixture folder, in a fixed order.
fn files(name: &str) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(directory(name))
        .expect("the fixture folder exists")
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    paths.sort();
    paths
}

fn grid_fixtures() -> Vec<(PathBuf, GridFixture)> {
    files("grid")
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable fixture");
            let fixture = parse_grid_fixture(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            (path, fixture)
        })
        .collect()
}

fn raw_cases() -> Vec<(PathBuf, RawInputCase)> {
    files("raw")
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable case");
            let case = parse_raw_input_case(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            (path, case)
        })
        .collect()
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .expect("a file name")
        .to_owned()
}

#[test]
fn fixtures_grid_the_four_success_fixtures_are_recorded() {
    // The four U1 examples are pinned by name here (and by digest in compat.rs);
    // the twelve U4 adds beside them have their own checks in reference_model.rs.
    let names: BTreeSet<String> = grid_fixtures().into_iter().map(|(_, f)| f.name).collect();
    let u1: BTreeSet<String> = [
        "one-bar-divisions-5-6",
        "one-bar-divisions-5-6-nearest",
        "two-bar-divisions-2-6",
        "two-bar-divisions-2-6-nearest",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert!(u1.is_subset(&names), "missing: {:?}", u1.difference(&names));
    // The file name is the stable example name, and every name is unique.
    let all = grid_fixtures();
    assert_eq!(names.len(), all.len(), "a duplicate example name");
    for (path, fixture) in all {
        assert_eq!(stem(&path), fixture.name);
        assert!(!fixture.description.is_empty());
    }
}

#[test]
fn fixtures_grid_each_request_gives_its_recorded_result_on_the_library() {
    for (path, fixture) in grid_fixtures() {
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{}: a success fixture expects a result", path.display());
        };
        // Sent as the document it is, through the decoded entry...
        let decoded = answer_encoded(fixture.request.as_bytes());
        assert_eq!(decoded.as_ref(), Ok(expected), "{}", fixture.name);
        // ...and as a typed request, through the same path.
        let request = decode_request(fixture.request.as_bytes()).expect("a decodable request");
        assert_eq!(answer(&request).as_ref(), Ok(expected), "{}", fixture.name);
    }
}

#[test]
fn fixtures_grid_nearest_fixtures_differ_from_the_plain_ones_only_by_nearest_frame() {
    let fixtures = grid_fixtures();
    let result_of = |name: &str| {
        fixtures
            .iter()
            .find_map(|(_, f)| match (&f.expected, f.name == name) {
                (Outcome::GridResult(result), true) => Some(result.clone()),
                _ => None,
            })
            .expect("the fixture exists")
    };
    for (plain, rounded) in [
        ("one-bar-divisions-5-6", "one-bar-divisions-5-6-nearest"),
        ("two-bar-divisions-2-6", "two-bar-divisions-2-6-nearest"),
    ] {
        let (plain, mut rounded) = (result_of(plain), result_of(rounded));
        assert!(plain.positions.iter().all(|p| p.nearest_frame.is_none()));
        assert!(rounded.positions.iter().all(|p| p.nearest_frame.is_some()));
        for position in &mut rounded.positions {
            position.nearest_frame = None;
        }
        for bar in &mut rounded.bars {
            bar.start.nearest_frame = None;
            bar.end.nearest_frame = None;
            for span in &mut bar.beat_spans {
                span.start.nearest_frame = None;
                span.end.nearest_frame = None;
            }
        }
        assert_eq!(rounded, plain);
    }
}

#[test]
fn fixtures_grid_the_one_bar_fixture_holds_the_acceptance_numbers() {
    let fixtures = grid_fixtures();
    let Outcome::GridResult(result) = fixtures
        .iter()
        .find(|(_, f)| f.name == "one-bar-divisions-5-6")
        .map(|(_, f)| f.expected.clone())
        .expect("the one-bar fixture")
    else {
        panic!("a result");
    };
    assert_eq!(result.range.first_frame, "0");
    assert_eq!(result.range.frame_count, "96000");
    let frame_of = |division: u64| {
        result
            .positions
            .iter()
            .find(|p| p.divisions == [division])
            .map(|p| p.time.frame.clone())
    };
    // AC4.1.1: the first nonzero 1/6 tick is frame 4,000, the 1/5 tick frame 4,800.
    assert_eq!(frame_of(6).as_deref(), Some("4000"));
    assert_eq!(frame_of(5).as_deref(), Some("4800"));
}

#[test]
fn fixtures_raw_every_case_gives_its_recorded_error_on_the_library() {
    let cases = raw_cases();
    // The 29 cases of contract 0.1, the 19 that 0.2 adds and the 20 that 0.3 adds.
    assert_eq!(cases.len(), 29 + 19 + 20);
    for (path, case) in &cases {
        assert_eq!(&stem(path), &case.name);
        // Through the dispatcher, the entry the command line tool and the bridge
        // call, and by the exact text of the error document.
        let outcome = answer_any_encoded(&case.input.to_bytes());
        assert_eq!(
            outcome.as_ref().err(),
            Some(&case.expected),
            "{}",
            case.name
        );
        assert_eq!(
            encode_answer_outcome(&outcome),
            encode_error(&case.expected),
            "{}",
            case.name
        );
        // U2 never returns the reserved first-slice code, so no raw case may
        // record it.
        assert_ne!(
            case.expected.code,
            ErrorCode::NotYetSupported,
            "{}",
            case.name
        );
    }
}

fn operation_examples(folder: &str) -> Vec<(PathBuf, OperationExample)> {
    files(folder)
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("a readable example");
            let example = parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            (path, example)
        })
        .collect()
}

#[test]
fn fixtures_every_envelope_resolve_and_reexpress_example_gives_its_recorded_result() {
    // 2 envelope documents, 8 resolve and 4 reexpress (contract 0.2, section 4).
    for (folder, count) in [("envelope", 2), ("resolve", 8), ("reexpress", 4)] {
        let examples = operation_examples(folder);
        assert_eq!(examples.len(), count, "{folder}");
        for (path, example) in examples {
            assert_eq!(stem(&path), example.name);
            assert!(!example.description.is_empty());
            let AnswerOutcome::Answer(expected) = &example.expected else {
                panic!("{}: a success example expects a result", path.display());
            };
            let actual = answer_any_encoded(example.request.as_bytes());
            let Ok(actual) = actual else {
                panic!("{}: {:?}", example.name, actual.err());
            };
            // The text is the contract's text for the recorded result, byte for byte.
            assert_eq!(
                encode_answer(&actual),
                encode_answer(expected),
                "{}",
                example.name
            );
            let kind_of = |answer: &Answer| match answer {
                Answer::Grid(_) => "grid",
                Answer::Resolve(_) => "resolve",
                Answer::Reexpress(_) => "reexpress",
                Answer::Locate(_) => "locate",
                Answer::Offset(_) => "offset",
            };
            assert_eq!(kind_of(&actual), kind_of(expected), "{}", example.name);
        }
    }
}

#[test]
fn fixtures_the_envelope_examples_are_the_0_1_grid_answer_with_the_version_changed() {
    // A 0.2 grid request, with `operation` omitted or named, is the 0.1 request
    // with the version `0.2`, and its answer the 0.1 answer with `0.2`.
    let envelope = operation_examples("envelope");
    let omitted = envelope
        .iter()
        .find(|(_, example)| example.name == "grid-0-2-default-operation")
        .map(|(_, example)| example)
        .expect("the default-operation example");
    assert!(!omitted.request.contains(r#""operation""#));
    let named = envelope
        .iter()
        .find(|(_, example)| example.name == "grid-0-2-explicit-operation")
        .map(|(_, example)| example)
        .expect("the explicit-operation example");
    assert!(named.request.contains(r#""operation":"grid""#));
    let old = answer_encoded(
        omitted
            .request
            .replace(r#""version":"0.2""#, r#""version":"0.1""#)
            .as_bytes(),
    )
    .expect("the 0.1 request");
    let old_text = timetravel_contract::encode_result(&old);
    let AnswerOutcome::Answer(expected) = &omitted.expected else {
        panic!("a result");
    };
    assert_eq!(
        encode_answer(expected).replacen(r#""version":"0.2""#, r#""version":"0.1""#, 1),
        old_text
    );
}

#[test]
fn fixtures_raw_the_expected_first_errors_are_all_recorded() {
    let recorded: BTreeSet<(String, &str, Option<String>)> = raw_cases()
        .into_iter()
        .map(|(_, case)| {
            (
                case.name,
                case.expected.code.as_str(),
                case.expected
                    .rule
                    .clone()
                    .or_else(|| case.expected.limit.as_ref().map(|limit| limit.name.clone())),
            )
        })
        .collect();
    let expect = |name: &str, code: ErrorCode, detail: &str| {
        // An error with neither a rule nor a limit (unsupported-version) has no detail.
        let detail = (!detail.is_empty()).then(|| detail.to_owned());
        assert!(
            recorded.contains(&(name.to_owned(), code.as_str(), detail)),
            "missing raw-input case {name}"
        );
    };
    expect("empty-input", ErrorCode::MalformedRequest, "empty-input");
    expect("invalid-utf-8", ErrorCode::MalformedRequest, "not-utf-8");
    expect("invalid-json", ErrorCode::MalformedRequest, "not-json");
    expect("repeated-key", ErrorCode::MalformedRequest, "duplicate-key");
    expect(
        "not-an-object",
        ErrorCode::MalformedRequest,
        "not-an-object",
    );
    expect(
        "wrong-type-sample-rate",
        ErrorCode::InvalidField,
        "wrong-type",
    );
    expect("unknown-field", ErrorCode::InvalidField, "unknown-field");
    expect("version-99", ErrorCode::InvalidField, "version-format");
    expect("version-99-0", ErrorCode::UnsupportedVersion, "");
    expect("whole-number-1-0", ErrorCode::InvalidField, "whole-number");
    expect("whole-number-1e0", ErrorCode::InvalidField, "whole-number");
    expect(
        "large-integer-sample-rate",
        ErrorCode::LimitExceeded,
        "sample-rate",
    );
    // The three raw cases of U1 that U2 supersedes (BR6.1, BR6.5): the sample-rate
    // limit now applies, frame rounding floor is an invalid value, and the tempo
    // case uses an input that stays invalid (tempo 121 is an ordinary request
    // from U2 and gets a result, see the api tests).
    expect(
        "invalid-tempo-text-abc",
        ErrorCode::InvalidField,
        "tempo-text",
    );
    expect(
        "frame-rounding-floor",
        ErrorCode::InvalidField,
        "allowed-value",
    );
    expect(
        "limit-regression-tempo-0000000120",
        ErrorCode::LimitExceeded,
        "tempo-whole-digits",
    );
    expect(
        "limit-regression-65-divisions",
        ErrorCode::LimitExceeded,
        "divisions-per-request",
    );
    expect(
        "nesting-depth-at-limit",
        ErrorCode::InvalidField,
        "unknown-field",
    );
    expect(
        "nesting-depth-over-limit",
        ErrorCode::LimitExceeded,
        "json-nesting-depth",
    );
    expect(
        "nesting-depth-invalid-json",
        ErrorCode::MalformedRequest,
        "not-json",
    );
}

#[test]
fn fixtures_the_nesting_cases_have_exactly_the_levels_their_names_claim() {
    // The depth rule: the request's own object is level 1 and every array or
    // object inside it adds 1. These inputs are typed by hand, so count them.
    let levels = |name: &str| {
        let (_, case) = raw_cases()
            .into_iter()
            .find(|(_, case)| case.name == name)
            .unwrap_or_else(|| panic!("no case {name}"));
        let text = String::from_utf8(case.input.to_bytes()).expect("text");
        let (mut open, mut deepest) = (0_usize, 0_usize);
        for byte in text.bytes() {
            match byte {
                b'{' | b'[' => {
                    open += 1;
                    deepest = deepest.max(open);
                }
                b'}' | b']' => open = open.saturating_sub(1),
                _ => {}
            }
        }
        deepest
    };
    assert_eq!(levels("nesting-depth-at-limit"), limits::JSON_NESTING_DEPTH);
    assert_eq!(
        levels("nesting-depth-over-limit"),
        limits::JSON_NESTING_DEPTH + 1
    );
    assert_eq!(levels("nesting-depth-invalid-json"), 100);
}

#[test]
fn fixtures_the_two_limit_regressions_are_raw_cases_and_never_grid_fixtures() {
    // Neither regression is a grid fixture, so the 65-entry request can never
    // match the {5, 6} success fixture after deduplication.
    for (path, _) in grid_fixtures() {
        assert!(!stem(&path).contains("regression"), "{}", path.display());
    }
    let cases = raw_cases();
    let sixty_five = cases
        .iter()
        .find(|(_, c)| c.name == "limit-regression-65-divisions")
        .map(|(_, c)| c)
        .expect("the 65-entry regression");
    let tempo = cases
        .iter()
        .find(|(_, c)| c.name == "limit-regression-tempo-0000000120")
        .map(|(_, c)| c)
        .expect("the tempo regression");

    // The 65 entries really are 65 supplied, reducing to {5, 6}.
    let request = decode_request(&sixty_five.input.to_bytes()).expect("it decodes");
    assert_eq!(request.divisions.len(), 65);
    let reduced: BTreeSet<u64> = request
        .divisions
        .iter()
        .filter_map(|d| d.to_u64())
        .collect();
    assert_eq!(reduced, BTreeSet::from([5, 6]));
    // The tempo really is 7 supplied digits that read as exactly 120.
    let request = decode_request(&tempo.input.to_bytes()).expect("it decodes");
    assert_eq!(request.tempo.value, "0000000120");
    assert_eq!(request.tempo.value.trim_start_matches('0'), "120");

    // A grid fixture's request is never one of the regression inputs.
    let grid_requests: Vec<String> = grid_fixtures()
        .into_iter()
        .map(|(_, f)| f.request)
        .collect();
    for case in [sixty_five, tempo] {
        let text = String::from_utf8(case.input.to_bytes()).expect("text");
        assert!(!grid_requests.contains(&text));
    }
}

#[test]
fn fixtures_the_oversized_input_is_generated_and_refused_on_the_library() {
    let mut oversized = br#"{"version":"0.1"}"#.to_vec();
    oversized.resize(limits::REQUEST_BYTES + 1, b' ');
    let error: ContractError = answer_encoded(&oversized).expect_err("over the cap");
    assert_eq!(
        timetravel_contract::encode_error(&error),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"request-bytes","value":"1048576"},"message":"The request is larger than the limit of 1048576 bytes."}"#
    );
    // Nothing of it was stored: no fixture file is anywhere near that size.
    for path in files("raw").into_iter().chain(files("grid")) {
        let length = fs::metadata(&path).expect("metadata").len();
        assert!(length < 100_000, "{} is {length} bytes", path.display());
    }
}
