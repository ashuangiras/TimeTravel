//! The recorded answer for every fixture and for the requests that miss (Bolt 8,
//! U7; functional spec L1 to L3, D1, M5; security design S1, S8; NFR2.1, NFR10.6,
//! NFR10.7).
//!
//! The pure part of `call_recorded`: a hit is the stored outcome encoded
//! unchanged, with the fixture's name beside it; everything else is
//! `NoRecording` carrying the exact request text. Written first, against the
//! skeleton: nothing is embedded and every request misses, so these fail on
//! behaviour.
#![cfg(feature = "recorded")]

use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{
    ContractError, Outcome, decode_outcome, decode_request, encode_error, encode_outcome,
};
use timetravel_viewer::recorded::{answer_for, embedded, load_set};
use timetravel_viewer_core::BridgeAnswer;

fn directory(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(name)
}

/// The `(stem, text)` of every `.json` file of a fixture folder, in file-name
/// order; a folder that does not exist (yet) has none.
fn files(name: &str) -> Vec<(String, String)> {
    let Ok(entries) = std::fs::read_dir(directory(name)) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .map(|entry| entry.expect("a readable entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    // In file-name order, as the build script embeds them.
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a file name")
                .to_owned();
            (
                stem,
                std::fs::read_to_string(&path).expect("a readable fixture"),
            )
        })
        .collect()
}

fn texts(files: &[(String, String)]) -> Vec<&str> {
    files.iter().map(|(_, text)| text.as_str()).collect()
}

fn two_bar_text() -> String {
    files("grid")
        .into_iter()
        .find(|(stem, _)| stem == "two-bar-divisions-2-6")
        .map(|(_, text)| text)
        .expect("the default grid's fixture")
}

/// A control for the miss tests: the set answers a request it holds, so a miss
/// is a real answer and not the answer of an empty set.
fn assert_the_set_holds_the_default_grid(loaded: &timetravel_viewer::recorded::Loaded) {
    let request = parse_grid_fixture(&two_bar_text())
        .expect("a fixture")
        .request;
    assert_eq!(
        answer_for(&loaded.set, &request).source.as_deref(),
        Some("two-bar-divisions-2-6"),
        "control: the default grid's request is a hit"
    );
}

// ---- L3: the encoded answer for every committed fixture -------------------------

fn assert_every_fixture_answers_with_its_own_outcome(files: &[(String, String)]) {
    let loaded = load_set(&texts(files));
    assert_eq!(loaded.failure, None, "the committed fixtures build one set");
    assert_eq!(loaded.set.len(), files.len());
    for (stem, text) in files {
        let fixture = parse_grid_fixture(text).expect("a grid fixture");
        let answer = answer_for(&loaded.set, &fixture.request);
        assert_eq!(
            answer.source.as_deref(),
            Some(fixture.name.as_str()),
            "{stem}"
        );
        let BridgeAnswer::Document(document) = answer.answer else {
            panic!("{stem}: a hit is a document");
        };
        assert_eq!(
            decode_outcome(&document).expect("an outcome"),
            fixture.expected,
            "{stem}: parsing the encoded text gives the fixture's own outcome"
        );
        let stored: Result<_, ContractError> = match fixture.expected {
            Outcome::GridResult(result) => Ok(result),
            Outcome::Error(error) => Err(error),
        };
        assert_eq!(document, encode_outcome(&stored), "{stem}: unchanged");
    }
}

#[test]
fn answers_every_fixture_of_fixtures_grid_encodes_back_to_its_outcome() {
    let files = files("grid");
    assert_eq!(files.len(), 16, "U4's sixteen");
    assert_every_fixture_answers_with_its_own_outcome(&files);
}

#[test]
fn answers_every_fixture_of_both_directories_encodes_back_to_its_outcome() {
    let mut all = files("grid");
    all.extend(files("viewer"));
    assert_eq!(all.len(), 18, "the sixteen of U4 and the two of U7");
    assert_every_fixture_answers_with_its_own_outcome(&all);
}

#[test]
fn answers_a_hit_is_the_same_text_every_time() {
    let files = files("grid");
    let loaded = load_set(&texts(&files));
    let request = parse_grid_fixture(&two_bar_text())
        .expect("a fixture")
        .request;
    let first = answer_for(&loaded.set, &request);
    assert_eq!(first, answer_for(&loaded.set, &request));
    assert!(first.source.is_some(), "a hit names its fixture");
}

// ---- L2: the exact key; misses carry the exact request text ----------------------

#[test]
fn answers_a_tempo_typed_with_a_decimal_point_is_a_miss_carrying_the_exact_text() {
    let files = files("grid");
    let loaded = load_set(&texts(&files));
    assert_the_set_holds_the_default_grid(&loaded);
    let request = parse_grid_fixture(&two_bar_text())
        .expect("a fixture")
        .request
        .replace("\"value\":\"120\"", "\"value\":\"120.0\"");
    assert!(request.contains("120.0"));
    let answer = answer_for(&loaded.set, &request);
    assert_eq!(answer.answer, BridgeAnswer::NoRecording(request));
    assert_eq!(answer.source, None);
}

#[test]
fn answers_a_request_that_does_not_decode_is_a_miss_carrying_its_text() {
    let files = files("grid");
    let loaded = load_set(&texts(&files));
    assert_the_set_holds_the_default_grid(&loaded);
    let answer = answer_for(&loaded.set, "this is not a request");
    assert_eq!(
        answer.answer,
        BridgeAnswer::NoRecording("this is not a request".to_owned())
    );
    assert_eq!(answer.source, None);
}

#[test]
fn answers_a_request_with_more_than_64_division_entries_is_a_miss() {
    let files = files("grid");
    let loaded = load_set(&texts(&files));
    assert_the_set_holds_the_default_grid(&loaded);
    let divisions = (0..65).map(|_| "5").collect::<Vec<_>>().join(",");
    let request = format!(
        r#"{{"version":"0.1","tempo":{{"value":"120","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[{divisions}]}}"#
    );
    let answer = answer_for(&loaded.set, &request);
    assert_eq!(answer.answer, BridgeAnswer::NoRecording(request));
}

#[test]
fn answers_scenario_7_the_nearest_fixtures_are_reachable_only_by_their_own_request() {
    let files = files("grid");
    let loaded = load_set(&texts(&files));
    let plain = files
        .iter()
        .find(|(stem, _)| stem == "one-bar-divisions-5-6")
        .expect("the plain fixture");
    let nearest = files
        .iter()
        .find(|(stem, _)| stem == "one-bar-divisions-5-6-nearest")
        .expect("the nearest fixture");
    let plain_request = parse_grid_fixture(&plain.1).expect("a fixture").request;
    let nearest_request = parse_grid_fixture(&nearest.1).expect("a fixture").request;
    assert!(
        !plain_request.contains("frameRounding"),
        "the viewer never sends it"
    );
    assert_eq!(
        answer_for(&loaded.set, &plain_request).source.as_deref(),
        Some("one-bar-divisions-5-6")
    );
    assert_eq!(
        answer_for(&loaded.set, &nearest_request).source.as_deref(),
        Some("one-bar-divisions-5-6-nearest")
    );
}

// ---- L3: an error outcome is answered as an error --------------------------------

#[test]
fn answers_an_error_outcome_built_in_the_test_is_answered_as_that_error() {
    let error = decode_request(b"this is not a request").expect_err("a refusal");
    let document = encode_error(&error);
    let request = parse_grid_fixture(&two_bar_text())
        .expect("a fixture")
        .request;
    let text = format!(
        r#"{{"name":"an-error","description":"An error outcome built in the test.","request":{request},"expected":{document}}}"#
    );
    let loaded = load_set(&[text.as_str()]);
    assert_eq!(loaded.failure, None);
    let answer = answer_for(&loaded.set, &request);
    assert_eq!(answer.answer, BridgeAnswer::Document(document));
    assert_eq!(
        answer.source.as_deref(),
        Some("an-error"),
        "the name travels with it; the session never makes it a source"
    );
}

// ---- M5: the embedded list equals both directories --------------------------------

#[test]
fn answers_the_embedded_list_equals_the_files_of_both_directories() {
    let mut expected = files("grid");
    expected.extend(files("viewer"));
    let embedded: Vec<(String, String)> = embedded()
        .into_iter()
        .map(|fixture| (fixture.stem.to_owned(), fixture.text.to_owned()))
        .collect();
    assert!(embedded.len() >= 16, "at least U4's sixteen are embedded");
    assert_eq!(
        embedded, expected,
        "a fixture added to either folder cannot be missing from the build"
    );
}

#[test]
fn answers_the_embedded_fixtures_build_one_set_with_no_failure() {
    let embedded = embedded();
    assert!(embedded.len() >= 16, "at least U4's sixteen are embedded");
    let texts: Vec<&str> = embedded.iter().map(|fixture| fixture.text).collect();
    let loaded = load_set(&texts);
    assert_eq!(loaded.failure, None);
    assert_eq!(loaded.set.len(), embedded.len());
}
