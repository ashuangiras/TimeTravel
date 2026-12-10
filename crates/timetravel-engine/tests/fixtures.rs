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
    Answer, AnswerOutcome, AnyRequest, Assign, ContractError, CoordinateInput, CycleLengthInput,
    DurationUnit, ErrorCode, FractionInput, InstantInput, Meter, Outcome, ReexpressPoint,
    SignedFractionInput, Tempo, TimeInput, TimelineChange, WholeNumber, decode_any_request,
    decode_request, encode_answer, encode_answer_outcome, encode_error, limits,
};
use timetravel_engine::api::{
    TypedChange, TypedCoincidenceRequest, TypedCoordinate, TypedCountRequest, TypedCycleLength,
    TypedDuration, TypedFraction, TypedGridRequest, TypedInstant, TypedLocateRequest, TypedMeter,
    TypedOffsetItem, TypedOffsetRequest, TypedPhaseRequest, TypedPoint, TypedPulseCountRequest,
    TypedPulsesRequest, TypedReexpressRequest, TypedResolveRequest, TypedSignedFraction,
    TypedTempo, TypedTime, TypedUnphaseItem, TypedUnphaseRequest, TypedWindow, TypedWindowRequest,
    answer, answer_any_encoded, answer_coincidence_typed, answer_count_typed, answer_encoded,
    answer_locate_typed, answer_offset_typed, answer_phase_typed, answer_pulse_count_typed,
    answer_pulses_typed, answer_reexpress_typed, answer_resolve_typed, answer_typed,
    answer_unphase_typed, answer_window_typed,
};
use timetravel_engine::generator::FrameRounding;
use timetravel_engine::timeline::CountedNote;

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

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
    // The 29 cases of contract 0.1, the 19 that 0.2 adds, the 20 that 0.3 adds and
    // the 38 that 0.4 adds.
    assert_eq!(cases.len(), 29 + 19 + 20 + 38);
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
                Answer::Window(_) => "window",
                Answer::Count(_) => "count",
                Answer::Phase(_) => "phase",
                Answer::Unphase(_) => "unphase",
                Answer::Coincidence(_) => "coincidence",
                Answer::Pulses(_) => "pulses",
                Answer::PulseCount(_) => "pulse-count",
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

// ---------------------------------------------------------------------------
// Contract 0.4: the 73 new examples and the 38 new raw cases
//
// The expected documents were derived by the Python model under
// `fixtures/derivation/`, before any engine code existed. Each example is
// answered by the decoded entry and by the typed entry of its operation, and the
// text of the answer must be the committed document byte for byte (the file
// lays it out over several lines; the compact text is the same without the
// layout).
// ---------------------------------------------------------------------------

fn typed_note(note: &str) -> CountedNote {
    match note {
        "whole" => CountedNote::Whole,
        "half" => CountedNote::Half,
        "quarter" => CountedNote::Quarter,
        "eighth" => CountedNote::Eighth,
        "sixteenth" => CountedNote::Sixteenth,
        "thirty-second" => CountedNote::ThirtySecond,
        other => panic!("a counted note: {other}"),
    }
}

fn typed_tempo(tempo: &Tempo) -> TypedTempo {
    TypedTempo {
        value: tempo.value.clone(),
        note: typed_note(&tempo.note),
        dotted: tempo.dotted,
    }
}

fn typed_meter(meter: &Meter) -> TypedMeter {
    TypedMeter {
        numerator: meter.numerator.to_u64().expect("a numerator"),
        denominator: meter.denominator.to_u64().expect("a denominator"),
    }
}

fn numbers(values: &[WholeNumber]) -> Vec<u64> {
    values
        .iter()
        .map(|value| value.to_u64().expect("a whole number"))
        .collect()
}

fn typed_changes(changes: &[TimelineChange]) -> Vec<TypedChange> {
    changes
        .iter()
        .map(|change| TypedChange {
            bar: i64::try_from(change.bar.to_u64().expect("a change bar")).expect("a bar"),
            tempo: typed_tempo(&change.tempo),
            meter: typed_meter(&change.meter),
            beat_grouping: numbers(&change.beat_grouping),
        })
        .collect()
}

fn typed_fraction(fraction: &FractionInput) -> TypedFraction {
    TypedFraction {
        numerator: fraction.numerator.as_str().parse().expect("a numerator"),
        denominator: fraction
            .denominator
            .as_str()
            .parse()
            .expect("a denominator"),
    }
}

fn typed_signed_fraction(fraction: &SignedFractionInput) -> TypedSignedFraction {
    TypedSignedFraction {
        numerator: fraction.numerator.to_string().parse().expect("a numerator"),
        denominator: fraction
            .denominator
            .as_str()
            .parse()
            .expect("a denominator"),
    }
}

fn typed_coordinate(coordinate: &CoordinateInput) -> TypedCoordinate {
    TypedCoordinate {
        bar: i64::try_from(coordinate.bar.to_i128().expect("a bar")).expect("a bar"),
        span: coordinate.span.to_u64().expect("a span"),
        fraction: typed_fraction(&coordinate.fraction),
    }
}

fn typed_instant(instant: &InstantInput) -> TypedInstant {
    match instant {
        InstantInput::Coordinate(coordinate) => {
            TypedInstant::Coordinate(typed_coordinate(coordinate))
        }
        InstantInput::Frame { frame, remainder } => TypedInstant::Frame {
            frame: frame.to_string().parse().expect("a frame"),
            remainder: remainder.as_ref().map(typed_fraction),
        },
        InstantInput::Seconds(seconds) => TypedInstant::Seconds(typed_signed_fraction(seconds)),
    }
}

/// The default anchor: the origin, bar 1, beat 1.
fn typed_anchor(anchor: Option<&InstantInput>) -> TypedInstant {
    anchor.map_or_else(
        || {
            TypedInstant::Coordinate(TypedCoordinate {
                bar: 1,
                span: 1,
                fraction: TypedFraction {
                    numerator: 0,
                    denominator: 1,
                },
            })
        },
        typed_instant,
    )
}

fn typed_cycle(cycle: &CycleLengthInput) -> TypedCycleLength {
    TypedCycleLength {
        amount: typed_fraction(&cycle.amount),
        unit: DurationUnit::from_name(&cycle.unit).expect("a unit"),
    }
}

fn typed_rounding(word: Option<&str>) -> FrameRounding {
    match word {
        None => FrameRounding::Off,
        Some("nearest") => FrameRounding::Nearest,
        Some(other) => panic!("a rounding word: {other}"),
    }
}

fn typed_assign(word: Option<&str>) -> Assign {
    word.map_or(Assign::Time, |word| {
        Assign::from_name(word).expect("an assignment")
    })
}

fn typed_window(first: &str, end: &str) -> TypedWindow {
    TypedWindow {
        first_frame: first.parse().expect("a frame"),
        end_frame_exclusive: end.parse().expect("a frame"),
    }
}

/// The request decoded, converted to the typed request of its operation, and
/// answered by the typed entry.
fn answer_through_the_typed_entry(request: &str) -> Result<Answer, ContractError> {
    let decoded = decode_any_request(request.as_bytes()).expect("a decodable request");
    match &decoded {
        AnyRequest::Window(window) => answer_window_typed(&TypedWindowRequest {
            version: window.version.as_str().to_owned(),
            changes: typed_changes(&window.changes),
            tempo: typed_tempo(&window.tempo),
            meter: typed_meter(&window.meter),
            beat_grouping: numbers(&window.beat_grouping),
            sample_rate: window.sample_rate.to_u64().expect("a rate"),
            window: typed_window(
                &window.window.first_frame.to_string(),
                &window.window.end_frame_exclusive.to_string(),
            ),
            divisions: numbers(&window.divisions),
            assign: typed_assign(window.assign.as_deref()),
            frame_rounding: typed_rounding(window.frame_rounding.as_deref()),
        })
        .map(Answer::Window),
        AnyRequest::Count(count) => answer_count_typed(&TypedCountRequest {
            version: count.version.as_str().to_owned(),
            changes: typed_changes(&count.changes),
            tempo: typed_tempo(&count.tempo),
            meter: typed_meter(&count.meter),
            beat_grouping: numbers(&count.beat_grouping),
            sample_rate: count.sample_rate.to_u64().expect("a rate"),
            window: typed_window(
                &count.window.first_frame.to_string(),
                &count.window.end_frame_exclusive.to_string(),
            ),
            divisions: numbers(&count.divisions),
            assign: typed_assign(count.assign.as_deref()),
        })
        .map(Answer::Count),
        AnyRequest::Phase(phase) => answer_phase_typed(&TypedPhaseRequest {
            version: phase.version.as_str().to_owned(),
            changes: typed_changes(&phase.changes),
            tempo: typed_tempo(&phase.tempo),
            meter: typed_meter(&phase.meter),
            beat_grouping: numbers(&phase.beat_grouping),
            sample_rate: phase.sample_rate.to_u64().expect("a rate"),
            cycle_length: typed_cycle(&phase.cycle_length),
            anchor: typed_anchor(phase.anchor.as_ref()),
            points: phase.points.iter().map(typed_instant).collect(),
        })
        .map(Answer::Phase),
        AnyRequest::Unphase(unphase) => answer_unphase_typed(&TypedUnphaseRequest {
            version: unphase.version.as_str().to_owned(),
            changes: typed_changes(&unphase.changes),
            tempo: typed_tempo(&unphase.tempo),
            meter: typed_meter(&unphase.meter),
            beat_grouping: numbers(&unphase.beat_grouping),
            sample_rate: unphase.sample_rate.to_u64().expect("a rate"),
            cycle_length: typed_cycle(&unphase.cycle_length),
            anchor: typed_anchor(unphase.anchor.as_ref()),
            items: unphase
                .items
                .iter()
                .map(|item| TypedUnphaseItem {
                    cycle: item.cycle.to_string().parse().expect("a cycle index"),
                    phase: typed_fraction(&item.phase),
                })
                .collect(),
            divisions: numbers(&unphase.divisions),
            frame_rounding: typed_rounding(unphase.frame_rounding.as_deref()),
        })
        .map(Answer::Unphase),
        AnyRequest::Coincidence(coincidence) => {
            answer_coincidence_typed(&TypedCoincidenceRequest {
                version: coincidence.version.as_str().to_owned(),
                changes: typed_changes(&coincidence.changes),
                tempo: typed_tempo(&coincidence.tempo),
                meter: typed_meter(&coincidence.meter),
                beat_grouping: numbers(&coincidence.beat_grouping),
                sample_rate: coincidence.sample_rate.to_u64().expect("a rate"),
                cycle_lengths: coincidence.cycle_lengths.iter().map(typed_cycle).collect(),
                anchor: typed_anchor(coincidence.anchor.as_ref()),
                count: coincidence
                    .count
                    .as_ref()
                    .map_or(3, |count| count.to_u64().expect("a count")),
                divisions: numbers(&coincidence.divisions),
                frame_rounding: typed_rounding(coincidence.frame_rounding.as_deref()),
            })
            .map(Answer::Coincidence)
        }
        AnyRequest::Pulses(pulses) => answer_pulses_typed(&TypedPulsesRequest {
            version: pulses.version.as_str().to_owned(),
            changes: typed_changes(&pulses.changes),
            tempo: typed_tempo(&pulses.tempo),
            meter: typed_meter(&pulses.meter),
            beat_grouping: numbers(&pulses.beat_grouping),
            sample_rate: pulses.sample_rate.to_u64().expect("a rate"),
            cycle_length: typed_cycle(&pulses.cycle_length),
            anchor: typed_anchor(pulses.anchor.as_ref()),
            window: typed_window(
                &pulses.window.first_frame.to_string(),
                &pulses.window.end_frame_exclusive.to_string(),
            ),
            assign: typed_assign(pulses.assign.as_deref()),
            frame_rounding: typed_rounding(pulses.frame_rounding.as_deref()),
        })
        .map(Answer::Pulses),
        AnyRequest::PulseCount(count) => answer_pulse_count_typed(&TypedPulseCountRequest {
            version: count.version.as_str().to_owned(),
            changes: typed_changes(&count.changes),
            tempo: typed_tempo(&count.tempo),
            meter: typed_meter(&count.meter),
            beat_grouping: numbers(&count.beat_grouping),
            sample_rate: count.sample_rate.to_u64().expect("a rate"),
            cycle_length: typed_cycle(&count.cycle_length),
            anchor: typed_anchor(count.anchor.as_ref()),
            window: typed_window(
                &count.window.first_frame.to_string(),
                &count.window.end_frame_exclusive.to_string(),
            ),
            assign: typed_assign(count.assign.as_deref()),
        })
        .map(Answer::PulseCount),
        AnyRequest::Grid(grid) => answer_typed(&TypedGridRequest {
            version: grid.version.as_str().to_owned(),
            changes: typed_changes(&grid.changes),
            tempo: typed_tempo(&grid.tempo),
            meter: typed_meter(&grid.meter),
            beat_grouping: numbers(&grid.beat_grouping),
            sample_rate: grid.sample_rate.to_u64().expect("a rate"),
            start_bar: i64::try_from(grid.start_bar.to_i128().expect("a bar")).expect("a bar"),
            bar_count: grid.bar_count.to_u64().expect("a count"),
            divisions: numbers(&grid.divisions),
            frame_rounding: typed_rounding(grid.frame_rounding.as_deref()),
        })
        .map(Answer::Grid),
        AnyRequest::Resolve(resolve) => answer_resolve_typed(&TypedResolveRequest {
            version: resolve.version.as_str().to_owned(),
            changes: typed_changes(&resolve.changes),
            tempo: typed_tempo(&resolve.tempo),
            meter: typed_meter(&resolve.meter),
            beat_grouping: numbers(&resolve.beat_grouping),
            sample_rate: resolve.sample_rate.to_u64().expect("a rate"),
            points: resolve.points.iter().map(typed_coordinate).collect(),
            divisions: numbers(&resolve.divisions),
            frame_rounding: typed_rounding(resolve.frame_rounding.as_deref()),
        })
        .map(Answer::Resolve),
        AnyRequest::Reexpress(reexpress) => answer_reexpress_typed(&TypedReexpressRequest {
            version: reexpress.version.as_str().to_owned(),
            changes: typed_changes(&reexpress.changes),
            tempo: typed_tempo(&reexpress.tempo),
            meter: typed_meter(&reexpress.meter),
            beat_grouping: numbers(&reexpress.beat_grouping),
            sample_rate: reexpress.sample_rate.to_u64().expect("a rate"),
            points: reexpress
                .points
                .iter()
                .map(|point| match point {
                    ReexpressPoint::Coordinate(coordinate) => {
                        TypedPoint::Coordinate(typed_coordinate(coordinate))
                    }
                    ReexpressPoint::Frame { frame, remainder } => TypedPoint::Frame {
                        frame: frame.to_string().parse().expect("a frame"),
                        remainder: remainder.as_ref().map(typed_fraction),
                    },
                })
                .collect(),
            sample_rates: numbers(&reexpress.sample_rates),
            frame_rounding: typed_rounding(reexpress.frame_rounding.as_deref()),
        })
        .map(Answer::Reexpress),
        AnyRequest::Locate(locate) => answer_locate_typed(&TypedLocateRequest {
            version: locate.version.as_str().to_owned(),
            changes: typed_changes(&locate.changes),
            tempo: typed_tempo(&locate.tempo),
            meter: typed_meter(&locate.meter),
            beat_grouping: numbers(&locate.beat_grouping),
            sample_rate: locate.sample_rate.to_u64().expect("a rate"),
            times: locate
                .times
                .iter()
                .map(|time| match time {
                    TimeInput::Frame { frame, remainder } => TypedTime::Frame {
                        frame: frame.to_string().parse().expect("a frame"),
                        remainder: remainder.as_ref().map(typed_fraction),
                    },
                    TimeInput::Seconds(seconds) => {
                        TypedTime::Seconds(typed_signed_fraction(seconds))
                    }
                })
                .collect(),
            divisions: numbers(&locate.divisions),
            frame_rounding: typed_rounding(locate.frame_rounding.as_deref()),
        })
        .map(Answer::Locate),
        AnyRequest::Offset(offset) => answer_offset_typed(&TypedOffsetRequest {
            version: offset.version.as_str().to_owned(),
            changes: typed_changes(&offset.changes),
            tempo: typed_tempo(&offset.tempo),
            meter: typed_meter(&offset.meter),
            beat_grouping: numbers(&offset.beat_grouping),
            sample_rate: offset.sample_rate.to_u64().expect("a rate"),
            items: offset
                .items
                .iter()
                .map(|item| TypedOffsetItem {
                    from: typed_coordinate(&item.from),
                    by: TypedDuration {
                        amount: TypedSignedFraction {
                            numerator: {
                                let magnitude: i128 = item
                                    .by
                                    .amount
                                    .numerator
                                    .magnitude()
                                    .as_str()
                                    .parse()
                                    .expect("a numerator");
                                if item.by.amount.numerator.is_negative() {
                                    -magnitude
                                } else {
                                    magnitude
                                }
                            },
                            denominator: item
                                .by
                                .amount
                                .denominator
                                .as_str()
                                .parse()
                                .expect("a denominator"),
                        },
                        unit: DurationUnit::from_name(&item.by.unit).expect("a unit"),
                    },
                })
                .collect(),
            divisions: numbers(&offset.divisions),
            frame_rounding: typed_rounding(offset.frame_rounding.as_deref()),
        })
        .map(Answer::Offset),
    }
}

/// The `expected` member of a fixture file as it is committed, with the layout
/// (whitespace outside the strings, which these results have none of) removed.
fn committed_expected_text(path: &Path) -> String {
    let text = fs::read_to_string(path).expect("a readable fixture");
    let start = text.find("\"expected\":").expect("an expected member") + "\"expected\":".len();
    let body = text[start..]
        .trim_end()
        .strip_suffix('}')
        .expect("the fixture object closes after its expected member");
    body.chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn fixtures_every_window_count_phase_unphase_and_coincidence_example_gives_its_recorded_result() {
    // 31 window, 13 count, 12 phase, 6 unphase and 11 coincidence examples.
    for (folder, count) in [
        ("window", 31),
        ("count", 13),
        ("phase", 12),
        ("unphase", 6),
        ("coincidence", 11),
    ] {
        let examples = operation_examples(folder);
        assert_eq!(examples.len(), count, "{folder}");
        for (path, example) in examples {
            assert_eq!(stem(&path), example.name);
            assert!(!example.description.is_empty());
            let AnswerOutcome::Answer(expected) = &example.expected else {
                panic!("{}: a success example expects a result", path.display());
            };
            // The decoded entry, the one the command line tool and the bridge call.
            let decoded = answer_any_encoded(example.request.as_bytes())
                .unwrap_or_else(|error| panic!("{}: {error:?}", example.name));
            assert_eq!(&decoded, expected, "{}", example.name);
            // The text is the committed document, byte for byte.
            assert_eq!(
                encode_answer(&decoded),
                committed_expected_text(&path),
                "{}",
                example.name
            );
            // The typed entry of the operation answers the same.
            let typed = answer_through_the_typed_entry(&example.request)
                .unwrap_or_else(|error| panic!("{} (typed): {error:?}", example.name));
            assert_eq!(typed, decoded, "{} (typed)", example.name);
            assert!(
                encode_answer(&decoded).contains(&format!(r#""kind":"{folder}-result""#)),
                "{}",
                example.name
            );
        }
    }
}

#[test]
fn fixtures_raw_the_38_cases_of_contract_0_4_have_the_errors_the_contract_table_lists() {
    // Contract section 6.4: (name, the error's version, code, field, rule or limit).
    let table: [(&str, &str, &str, &str, &str); 38] = [
        (
            "window-end-before-first",
            "0.4",
            "invalid-field",
            "window.endFrameExclusive",
            "allowed-range",
        ),
        (
            "window-beyond-the-endpoint-time",
            "0.4",
            "limit-exceeded",
            "window.endFrameExclusive",
            "bar-number",
        ),
        (
            "window-beyond-the-endpoint-nearest-frame",
            "0.4",
            "limit-exceeded",
            "window.endFrameExclusive",
            "bar-number",
        ),
        (
            "window-beyond-the-endpoint-fractional-end",
            "0.4",
            "limit-exceeded",
            "window.endFrameExclusive",
            "bar-number",
        ),
        (
            "count-beyond-the-endpoint-time",
            "0.4",
            "limit-exceeded",
            "window.endFrameExclusive",
            "bar-number",
        ),
        (
            "count-beyond-the-endpoint-nearest-frame",
            "0.4",
            "limit-exceeded",
            "window.endFrameExclusive",
            "bar-number",
        ),
        (
            "window-assign-not-allowed",
            "0.4",
            "invalid-field",
            "assign",
            "allowed-value",
        ),
        (
            "window-first-frame-sign",
            "0.4",
            "invalid-field",
            "window.firstFrame",
            "decimal-text",
        ),
        (
            "window-one-beyond-the-positions-limit",
            "0.4",
            "limit-exceeded",
            "-",
            "positions",
        ),
        (
            "window-control-grid-for-the-bar-is-refused",
            "0.4",
            "limit-exceeded",
            "-",
            "positions",
        ),
        (
            "window-with-grid-field",
            "0.4",
            "invalid-field",
            "startBar",
            "unknown-field",
        ),
        (
            "window-5001-bars-over-the-cap",
            "0.4",
            "limit-exceeded",
            "-",
            "positions",
        ),
        (
            "count-with-frame-rounding",
            "0.4",
            "invalid-field",
            "frameRounding",
            "unknown-field",
        ),
        (
            "phase-zero-cycle",
            "0.4",
            "invalid-field",
            "cycleLength.amount",
            "greater-than-zero",
        ),
        (
            "phase-negative-cycle",
            "0.4",
            "invalid-field",
            "cycleLength.amount.numerator",
            "decimal-text",
        ),
        (
            "phase-unit-not-allowed",
            "0.4",
            "invalid-field",
            "cycleLength.unit",
            "allowed-value",
        ),
        (
            "phase-instant-item-form",
            "0.4",
            "invalid-field",
            "points[0]",
            "item-form",
        ),
        (
            "phase-instant-beyond-the-last-bar",
            "0.4",
            "limit-exceeded",
            "points[0]",
            "bar-number",
        ),
        (
            "phase-cycle-index-beyond-bound",
            "0.4",
            "unrepresentable-value",
            "points[0]",
            "exact-value-bound",
        ),
        (
            "unphase-phase-one",
            "0.4",
            "invalid-field",
            "items[0].phase",
            "allowed-range",
        ),
        (
            "unphase-phase-negative",
            "0.4",
            "invalid-field",
            "items[0].phase.numerator",
            "decimal-text",
        ),
        (
            "unphase-cycle-plus-sign",
            "0.4",
            "invalid-field",
            "items[0].cycle",
            "decimal-text",
        ),
        (
            "unphase-missing-phase",
            "0.4",
            "invalid-field",
            "items[0].phase",
            "required",
        ),
        (
            "unphase-before-origin",
            "0.4",
            "invalid-field",
            "items[0].cycle",
            "before-origin",
        ),
        (
            "unphase-bar-beyond-the-limit",
            "0.4",
            "limit-exceeded",
            "items[0].cycle",
            "bar-number",
        ),
        (
            "coincidence-no-cycles",
            "0.4",
            "invalid-field",
            "cycleLengths",
            "allowed-range",
        ),
        (
            "coincidence-too-many-cycles",
            "0.4",
            "limit-exceeded",
            "cycleLengths",
            "cycles-per-request",
        ),
        (
            "coincidence-count-over-limit",
            "0.4",
            "limit-exceeded",
            "count",
            "coincidence-count",
        ),
        (
            "coincidence-count-negative",
            "0.4",
            "invalid-field",
            "count",
            "allowed-range",
        ),
        (
            "coincidence-zero-cycle",
            "0.4",
            "invalid-field",
            "cycleLengths[0].amount",
            "greater-than-zero",
        ),
        (
            "coincidence-unit-mix",
            "0.4",
            "invalid-field",
            "cycleLengths[1].unit",
            "unit-mix",
        ),
        (
            "coincidence-period-beyond-bound",
            "0.4",
            "unrepresentable-value",
            "cycleLengths",
            "exact-value-bound",
        ),
        (
            "coincidence-point-beyond-the-last-bar",
            "0.4",
            "limit-exceeded",
            "count",
            "bar-number",
        ),
        (
            "operation-window-in-0-3-request",
            "0.3",
            "invalid-field",
            "operation",
            "allowed-value",
        ),
        (
            "operation-phase-in-0-2-request",
            "0.2",
            "invalid-field",
            "operation",
            "allowed-value",
        ),
        (
            "operation-count-in-0-1-request",
            "0.1",
            "invalid-field",
            "operation",
            "unknown-field",
        ),
        (
            "operation-not-in-0-4",
            "0.4",
            "invalid-field",
            "operation",
            "allowed-value",
        ),
        (
            "grid-0-4-error-carries-0-4",
            "0.4",
            "invalid-field",
            "startBar",
            "positive-whole-number",
        ),
    ];
    let cases = raw_cases();
    for (name, version, code, field, detail) in table {
        let (_, case) = cases
            .iter()
            .find(|(_, case)| case.name == name)
            .unwrap_or_else(|| panic!("no raw case {name}"));
        let expected = &case.expected;
        assert_eq!(expected.version, version, "{name}");
        assert_eq!(expected.code.as_str(), code, "{name}");
        assert_eq!(expected.field.as_deref().unwrap_or("-"), field, "{name}");
        let found = expected
            .rule
            .clone()
            .or_else(|| expected.limit.as_ref().map(|limit| limit.name.clone()));
        assert_eq!(found.as_deref(), Some(detail), "{name}");
        // And the engine gives that error, by the exact text of the document.
        let outcome = answer_any_encoded(&case.input.to_bytes());
        assert_eq!(outcome.as_ref().err(), Some(expected), "{name}");
    }
}

#[test]
fn fixtures_raw_the_two_changed_cases_list_the_eight_supported_versions() {
    for (name, requested) in [("version-99-0", "99.0"), ("unsupported-version-0-9", "0.9")] {
        let (_, case) = raw_cases()
            .into_iter()
            .find(|(_, case)| case.name == name)
            .expect("the case");
        assert_eq!(case.expected.code, ErrorCode::UnsupportedVersion);
        assert_eq!(case.expected.version, "0.1");
        assert_eq!(case.expected.requested_version.as_deref(), Some(requested));
        assert_eq!(
            case.expected.supported_versions.as_deref(),
            Some(
                &[
                    "0.1".to_owned(),
                    "0.2".to_owned(),
                    "0.3".to_owned(),
                    "0.4".to_owned(),
                    "0.5".to_owned(),
                    "0.6".to_owned(),
                    "0.7".to_owned(),
                    "0.8".to_owned()
                ][..]
            )
        );
        assert_eq!(
            case.expected.message,
            format!(
                "Contract version {requested} is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8."
            )
        );
        let error = answer_any_encoded(&case.input.to_bytes()).expect_err("unsupported");
        assert_eq!(&error, &case.expected);
    }
}

// ---------------------------------------------------------------------------
// Contract 0.5: the exact rational tempo fixtures under `fixtures/contract-0.5/`
//
// Derived by the Python model in `fixtures/derivation/` before the engine
// accepted `p/q`. Each file is answered by the decoded entry and by the typed
// entry of its operation; an error example expects the exact error document.
// ---------------------------------------------------------------------------

#[test]
fn contract_0_5_every_grid_fixture_gives_its_recorded_result() {
    let paths = files("contract-0.5/grid");
    assert_eq!(paths.len(), 13);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable fixture");
        let fixture = parse_grid_fixture(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), fixture.name);
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{}: a success fixture expects a result", path.display());
        };
        let decoded = answer_encoded(fixture.request.as_bytes());
        assert_eq!(decoded.as_ref(), Ok(expected), "{}", fixture.name);
        let typed = answer_through_the_typed_entry(&fixture.request)
            .unwrap_or_else(|error| panic!("{} (typed): {error:?}", fixture.name));
        assert_eq!(
            typed,
            Answer::Grid(expected.clone()),
            "{} (typed)",
            fixture.name
        );
    }
}

#[test]
fn contract_0_5_every_operation_fixture_gives_its_recorded_outcome() {
    let examples = {
        let mut all = Vec::new();
        for path in files("contract-0.5/ops") {
            let text = fs::read_to_string(&path).expect("a readable example");
            let example = parse_operation_example(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            all.push((path, example));
        }
        all
    };
    // 27 ratio examples (9 operations, 3 timelines) and 14 bound pairs.
    assert_eq!(examples.len(), 27 + 14);
    for (path, example) in examples {
        assert_eq!(stem(&path), example.name);
        let decoded = answer_any_encoded(example.request.as_bytes());
        let typed = answer_through_the_typed_entry(&example.request);
        match &example.expected {
            AnswerOutcome::Answer(expected) => {
                assert_eq!(decoded.as_ref(), Ok(expected), "{}", example.name);
                assert_eq!(typed.as_ref(), Ok(expected), "{} (typed)", example.name);
                assert_eq!(
                    encode_answer(expected),
                    committed_expected_text(&path),
                    "{}",
                    example.name
                );
            }
            AnswerOutcome::Error(expected) => {
                assert_eq!(decoded.as_ref().err(), Some(expected), "{}", example.name);
                assert_eq!(
                    typed.as_ref().err(),
                    Some(expected),
                    "{} (typed)",
                    example.name
                );
            }
        }
    }
}

#[test]
fn contract_0_5_every_raw_case_gives_its_recorded_error() {
    let paths = files("contract-0.5/raw");
    assert_eq!(paths.len(), 39);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), case.name);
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
    }
}

// ---------------------------------------------------------------------------
// Contract 0.6: the pre-roll and signed-position fixtures under `fixtures/contract-0.6/`
//
// Derived by the Python model in `fixtures/derivation/` (`model_0_6.py`) before
// the engine read a position before bar 1. Each file is answered by the decoded
// entry and by the typed entry of its operation, which carries the signs.
// ---------------------------------------------------------------------------

#[test]
fn contract_0_6_every_grid_fixture_gives_its_recorded_result() {
    let paths = files("contract-0.6/grid");
    assert_eq!(paths.len(), 7);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable fixture");
        let fixture = parse_grid_fixture(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), fixture.name);
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{}: a success fixture expects a result", path.display());
        };
        let decoded = answer_encoded(fixture.request.as_bytes());
        assert_eq!(decoded.as_ref(), Ok(expected), "{}", fixture.name);
        let typed = answer_through_the_typed_entry(&fixture.request)
            .unwrap_or_else(|error| panic!("{} (typed): {error:?}", fixture.name));
        assert_eq!(
            typed,
            Answer::Grid(expected.clone()),
            "{} (typed)",
            fixture.name
        );
    }
}

#[test]
fn contract_0_6_every_operation_fixture_gives_its_recorded_outcome() {
    let mut count = 0;
    for path in files("contract-0.6/ops") {
        let text = fs::read_to_string(&path).expect("a readable example");
        let example = parse_operation_example(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), example.name);
        let decoded = answer_any_encoded(example.request.as_bytes());
        let typed = answer_through_the_typed_entry(&example.request);
        match &example.expected {
            AnswerOutcome::Answer(expected) => {
                assert_eq!(decoded.as_ref(), Ok(expected), "{}", example.name);
                assert_eq!(typed.as_ref(), Ok(expected), "{} (typed)", example.name);
                assert_eq!(
                    encode_answer(expected),
                    committed_expected_text(&path),
                    "{}",
                    example.name
                );
            }
            AnswerOutcome::Error(expected) => {
                assert_eq!(decoded.as_ref().err(), Some(expected), "{}", example.name);
                assert_eq!(
                    typed.as_ref().err(),
                    Some(expected),
                    "{} (typed)",
                    example.name
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 56);
}

#[test]
fn contract_0_6_every_raw_case_gives_its_recorded_error() {
    let paths = files("contract-0.6/raw");
    assert_eq!(paths.len(), 32);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), case.name);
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
    }
}

#[test]
fn contract_0_5_a_ratio_tempo_is_refused_at_0_4_by_the_decoded_and_the_typed_entry_of_every_operation()
 {
    let mut refused = 0;
    for path in files("contract-0.5/ops") {
        let text = fs::read_to_string(&path).expect("a readable example");
        let example = parse_operation_example(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        if !example.name.ends_with("-ratio-1") {
            continue;
        }
        let request = example
            .request
            .replace(r#""version":"0.5""#, r#""version":"0.4""#);
        assert_ne!(request, example.request, "{}", example.name);
        let decoded = answer_any_encoded(request.as_bytes()).expect_err(&example.name);
        let typed = answer_through_the_typed_entry(&request).expect_err(&example.name);
        assert_eq!(decoded, typed, "{}", example.name);
        assert_eq!(decoded.version, "0.4", "{}", example.name);
        assert_eq!(decoded.code, ErrorCode::InvalidField, "{}", example.name);
        assert_eq!(
            decoded.field.as_deref(),
            Some("tempo.value"),
            "{}",
            example.name
        );
        assert_eq!(
            decoded.rule.as_deref(),
            Some("tempo-text"),
            "{}",
            example.name
        );
        refused += 1;
    }
    // resolve, reexpress, locate, offset, window, count, phase, unphase, coincidence.
    assert_eq!(refused, 9);
}

// ---------------------------------------------------------------------------
// Contract 0.7: the tempo and meter map fixtures under `fixtures/contract-0.7/`
//
// Derived by the Python model in `fixtures/derivation/` (`model_0_7.py`) before
// the engine honoured `changes`. Each file is answered by the decoded entry and
// by the typed entry of its operation, which carries `changes`. The 8 grid
// files include the two original probes of the version-activation class (A); the
// manifest `MANIFEST-0.7.sha256` pins every file and the derivation scripts.
// ---------------------------------------------------------------------------

const CONTRACT_0_7_GRID_FILES: usize = 8;
const CONTRACT_0_7_OPERATION_FILES: usize = 59;
const CONTRACT_0_7_RAW_FILES: usize = 41;

#[test]
fn contract_0_7_every_grid_fixture_gives_its_recorded_result() {
    let paths = files("contract-0.7/grid");
    assert_eq!(paths.len(), CONTRACT_0_7_GRID_FILES);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable fixture");
        let fixture = parse_grid_fixture(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), fixture.name);
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{}: a success fixture expects a result", path.display());
        };
        let decoded = answer_encoded(fixture.request.as_bytes());
        assert_eq!(decoded.as_ref(), Ok(expected), "{}", fixture.name);
        let typed = answer_through_the_typed_entry(&fixture.request)
            .unwrap_or_else(|error| panic!("{} (typed): {error:?}", fixture.name));
        assert_eq!(
            typed,
            Answer::Grid(expected.clone()),
            "{} (typed)",
            fixture.name
        );
    }
}

#[test]
fn contract_0_7_every_operation_fixture_gives_its_recorded_outcome() {
    let mut count = 0;
    let mut with_changes = 0;
    for path in files("contract-0.7/ops") {
        let text = fs::read_to_string(&path).expect("a readable example");
        let example = parse_operation_example(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), example.name);
        let decoded = answer_any_encoded(example.request.as_bytes());
        let typed = answer_through_the_typed_entry(&example.request);
        if example.request.contains(r#""changes":[{"#) {
            with_changes += 1;
        }
        match &example.expected {
            AnswerOutcome::Answer(expected) => {
                assert_eq!(decoded.as_ref(), Ok(expected), "{}", example.name);
                assert_eq!(typed.as_ref(), Ok(expected), "{} (typed)", example.name);
                assert_eq!(
                    encode_answer(expected),
                    committed_expected_text(&path),
                    "{}",
                    example.name
                );
            }
            AnswerOutcome::Error(expected) => {
                assert_eq!(decoded.as_ref().err(), Some(expected), "{}", example.name);
                assert_eq!(
                    typed.as_ref().err(),
                    Some(expected),
                    "{} (typed)",
                    example.name
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, CONTRACT_0_7_OPERATION_FILES);
    assert!(
        with_changes > 0,
        "the typed path was exercised with a non-empty `changes`"
    );
}

#[test]
fn contract_0_7_every_raw_case_gives_its_recorded_error() {
    let paths = files("contract-0.7/raw");
    assert_eq!(paths.len(), CONTRACT_0_7_RAW_FILES);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), case.name);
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
    }
}

/// Every file under a folder of `fixtures/`, as paths relative to `fixtures/`'s parent, sorted.
fn all_files_under(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(folder).expect("a readable folder") {
        let path = entry.expect("an entry").path();
        if path.is_dir() {
            all_files_under(&path, found);
        } else {
            found.push(path);
        }
    }
}

#[test]
fn contract_0_7_the_manifest_pins_every_fixture_and_every_derivation_script() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = fs::read_to_string(root.join("fixtures/derivation/MANIFEST-0.7.sha256"))
        .expect("the manifest");
    let mut listed = BTreeSet::new();
    for line in manifest.lines().filter(|line| !line.is_empty()) {
        let (digest, path) = line
            .split_once("  ")
            .expect("a digest, two spaces and a path");
        let bytes = fs::read(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(compat_sha256::sha256_hex(&bytes), digest, "{path}");
        assert!(listed.insert(path.to_owned()), "{path} is listed twice");
    }
    let mut on_disk = Vec::new();
    all_files_under(&root.join("fixtures/contract-0.7"), &mut on_disk);
    let on_disk: BTreeSet<String> = on_disk
        .iter()
        .map(|path| {
            path.strip_prefix(&root)
                .expect("under the repository")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let listed_fixtures: BTreeSet<String> = listed
        .iter()
        .filter(|path| path.starts_with("fixtures/contract-0.7/"))
        .cloned()
        .collect();
    assert_eq!(
        listed_fixtures, on_disk,
        "the manifest lists exactly the files of fixtures/contract-0.7"
    );
    assert_eq!(
        on_disk.len(),
        CONTRACT_0_7_GRID_FILES + CONTRACT_0_7_OPERATION_FILES + CONTRACT_0_7_RAW_FILES + 1,
        "the three folders and changes-probes-expected.tsv"
    );
}

// ---------------------------------------------------------------------------
// Contract 0.8: the pulse train fixtures under `fixtures/contract-0.8/`
//
// Derived by `fixtures/derivation/generate_fixtures_0_8.py` (an exact model of
// its own, over `model_0_7.py`) before the engine answered `pulses` and
// `pulse-count`. The grid file is the original version probe (class A), whose
// request names 0.8 (the 400/3 probe is the 0.7 fixture at run time); the
// manifest `MANIFEST-0.8.sha256` pins every file and the
// derivation scripts. An operation example is answered by the decoded entry and
// by the typed entry of its operation.
// ---------------------------------------------------------------------------

const CONTRACT_0_8_GRID_FILES: usize = 1;
const CONTRACT_0_8_OPERATION_FILES: usize = 5;
const CONTRACT_0_8_RAW_FILES: usize = 6;

#[test]
fn contract_0_8_every_grid_fixture_gives_its_recorded_result() {
    let paths = files("contract-0.8/grid");
    assert_eq!(paths.len(), CONTRACT_0_8_GRID_FILES);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable fixture");
        let fixture = parse_grid_fixture(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), fixture.name);
        let Outcome::GridResult(expected) = &fixture.expected else {
            panic!("{}: a success fixture expects a result", path.display());
        };
        let decoded = answer_encoded(fixture.request.as_bytes());
        assert_eq!(decoded.as_ref(), Ok(expected), "{}", fixture.name);
        let typed = answer_through_the_typed_entry(&fixture.request)
            .unwrap_or_else(|error| panic!("{} (typed): {error:?}", fixture.name));
        assert_eq!(
            typed,
            Answer::Grid(expected.clone()),
            "{} (typed)",
            fixture.name
        );
    }
}

#[test]
fn contract_0_8_every_operation_fixture_gives_its_recorded_outcome() {
    let (mut count, mut pulses) = (0, 0);
    for path in files("contract-0.8/ops") {
        let text = fs::read_to_string(&path).expect("a readable example");
        let example = parse_operation_example(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), example.name);
        let decoded = answer_any_encoded(example.request.as_bytes());
        let typed = answer_through_the_typed_entry(&example.request);
        match &example.expected {
            AnswerOutcome::Answer(expected) => {
                if matches!(expected, Answer::Pulses(_) | Answer::PulseCount(_)) {
                    pulses += 1;
                }
                assert_eq!(decoded.as_ref(), Ok(expected), "{}", example.name);
                assert_eq!(typed.as_ref(), Ok(expected), "{} (typed)", example.name);
                assert_eq!(
                    encode_answer(expected),
                    committed_expected_text(&path),
                    "{}",
                    example.name
                );
            }
            AnswerOutcome::Error(expected) => {
                assert_eq!(decoded.as_ref().err(), Some(expected), "{}", example.name);
                assert_eq!(
                    typed.as_ref().err(),
                    Some(expected),
                    "{} (typed)",
                    example.name
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, CONTRACT_0_8_OPERATION_FILES);
    assert_eq!(pulses, 5, "four pulses examples and one pulse-count");
}

#[test]
fn contract_0_8_every_raw_case_gives_its_recorded_error() {
    let paths = files("contract-0.8/raw");
    assert_eq!(paths.len(), CONTRACT_0_8_RAW_FILES);
    for path in paths {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        assert_eq!(stem(&path), case.name);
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
    }
}

#[test]
fn contract_0_8_the_manifest_pins_every_fixture_and_every_derivation_script() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let manifest = fs::read_to_string(root.join("fixtures/derivation/MANIFEST-0.8.sha256"))
        .expect("the manifest");
    let mut listed = BTreeSet::new();
    for line in manifest.lines().filter(|line| !line.is_empty()) {
        let (digest, path) = line
            .split_once("  ")
            .expect("a digest, two spaces and a path");
        let bytes = fs::read(root.join(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(compat_sha256::sha256_hex(&bytes), digest, "{path}");
        assert!(listed.insert(path.to_owned()), "{path} is listed twice");
    }
    assert!(
        listed.contains("fixtures/derivation/generate_fixtures_0_8.py"),
        "the manifest pins the generator itself"
    );
    let mut on_disk = Vec::new();
    all_files_under(&root.join("fixtures/contract-0.8"), &mut on_disk);
    let on_disk: BTreeSet<String> = on_disk
        .iter()
        .map(|path| {
            path.strip_prefix(&root)
                .expect("under the repository")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let listed_fixtures: BTreeSet<String> = listed
        .iter()
        .filter(|path| path.starts_with("fixtures/contract-0.8/"))
        .cloned()
        .collect();
    assert_eq!(
        listed_fixtures, on_disk,
        "the manifest lists exactly the files of fixtures/contract-0.8"
    );
    assert_eq!(
        on_disk.len(),
        CONTRACT_0_8_GRID_FILES + CONTRACT_0_8_OPERATION_FILES + CONTRACT_0_8_RAW_FILES,
        "the three folders"
    );
}
