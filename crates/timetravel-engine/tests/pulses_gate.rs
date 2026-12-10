//! Contract 0.8, pulse trains: the version gate (PG1, PG2, PG6 and PG7 of the design).
//!
//! * **PG1.** For each of `pulses` and `pulse-count` and each version `0.2` to `0.7`, the request is refused
//!   byte for byte like the same request naming `"frobnicate"`: `invalid-field`, rule `allowed-value`, field
//!   `operation`, with that version's own message (it names that version's operation set and does not echo
//!   the name). The expected messages are LITERALS captured from the shipped release CLI built from the
//!   unchanged base, not computed. Three legs: the encoded request through `answer_any_encoded`, the
//!   contract's decoder on its own (`decode_any_request`), and the typed requests (`TypedPulsesRequest`,
//!   `TypedPulseCountRequest`). The two wire legs pass on the shipped build (it does not know the names, which
//!   is the same answer) and must keep passing; **the typed leg is the nested module [`typed_leg`], the only
//!   part that does not compile before the typed API exists, so until then this whole file does not compile.**
//! * **PG2.** At `"0.1"` the member `operation` is an unknown field, even as `"pulses"`, `"pulse-count"` or
//!   `"grid"`, with the exact shipped text; a normal 0.1 grid request is answered as before (length and
//!   SHA-256 captured from the shipped build). Passes today and must keep passing.
//! * **PG6.** At `"0.8"` a request with no `operation` is the grid: it equals the same request with
//!   `"operation":"grid"` and the 0.7 answer with the version written back.
//! * **PG7.** For each of the ten operations (looped over `Operation::ALL`), a request at `"0.8"` with (a) a
//!   ratio tempo, (b) a bar before bar 1 and (c) `changes` with one entry is accepted and equals the 0.7
//!   answer with the version written back. A guard test shows each request is accepted at `"0.7"`, so the red
//!   state of PG6 and PG7 is only the unsupported `"0.8"`.

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;

use timetravel_contract::{Operation, decode_any_request, encode_answer_outcome, encode_error};
use timetravel_engine::api::answer_any_encoded;

use compat_sha256::sha256_hex;

fn answer(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

/// The answer with `"version":"0.8"` written back to 0.7.
fn written_back(text: &str) -> String {
    text.replace(r#""version":"0.8""#, r#""version":"0.7""#)
}

// ---- PG1: the legacy rejection ----------------------------------------------------------------------

const TEN_NAMES: &str =
    "grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count";

/// The message each version gives to an operation it does not define, captured from the shipped build by
/// sending `{"version":V,"operation":"frobnicate"}` to `target/release/timetravel`.
const MESSAGES: [(&str, &str); 6] = [
    (
        "0.2",
        "Operation must be one of grid, resolve or reexpress.",
    ),
    (
        "0.3",
        "Operation must be one of grid, resolve, reexpress, locate or offset.",
    ),
    (
        "0.4",
        "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.",
    ),
    (
        "0.5",
        "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.",
    ),
    (
        "0.6",
        "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.",
    ),
    (
        "0.7",
        "Operation must be one of grid, resolve, reexpress, locate, offset, phase, unphase, coincidence, window or count.",
    ),
];

/// The whole error text a version gives to an unknown operation.
fn literal(version: &str, message: &str) -> String {
    format!(
        r#"{{"kind":"error","version":"{version}","code":"invalid-field","field":"operation","rule":"allowed-value","message":"{message}"}}"#
    )
}

/// A `pulses` or `pulse-count` request on the base timeline naming `version` and `operation`.
fn train_request(version: &str, operation: &str) -> String {
    format!(
        r#"{{"version":"{version}","operation":"{operation}","tempo":{{"value":"120","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"cycleLength":{{"amount":{{"numerator":"3","denominator":"8"}},"unit":"whole-notes"}},"anchor":{{"coordinate":{{"bar":1,"span":1,"fraction":{{"numerator":"0","denominator":"1"}}}}}},"window":{{"firstFrame":"0","endFrameExclusive":"144000"}}}}"#
    )
}

#[test]
fn guard_the_captured_messages_are_what_the_shipped_build_says_to_an_unknown_operation() {
    assert_eq!(
        MESSAGES[2].1,
        format!("Operation must be one of {TEN_NAMES}.")
    );
    for (version, message) in MESSAGES {
        let request = format!(r#"{{"version":"{version}","operation":"frobnicate"}}"#);
        assert_eq!(answer(&request), literal(version, message), "{version}");
        assert_eq!(
            answer(&train_request(version, "frobnicate")),
            literal(version, message),
            "{version}: a full request"
        );
    }
}

#[test]
fn pg1_encoded_requests_naming_a_new_operation_at_0_2_to_0_7_are_the_unknown_operation_answer() {
    for name in ["pulses", "pulse-count"] {
        for (version, message) in MESSAGES {
            let expected = literal(version, message);
            let unknown = answer(&train_request(version, "frobnicate"));
            assert_eq!(unknown, expected, "{version}: the unknown name");
            assert_eq!(
                answer(&train_request(version, name)),
                unknown,
                "{name} at {version}: byte for byte the answer to frobnicate"
            );
            assert_eq!(
                answer(&format!(
                    r#"{{"version":"{version}","operation":"{name}"}}"#
                )),
                expected,
                "{name} at {version}: the operation is judged before anything else"
            );
        }
    }
}

#[test]
fn pg1_decoded_requests_naming_a_new_operation_at_0_2_to_0_7_are_the_unknown_operation_answer() {
    for name in ["pulses", "pulse-count"] {
        for (version, message) in MESSAGES {
            let error = decode_any_request(train_request(version, name).as_bytes())
                .expect_err("the operation is not defined at this version");
            let unknown = decode_any_request(train_request(version, "frobnicate").as_bytes())
                .expect_err("an unknown operation");
            assert_eq!(
                encode_error(&unknown),
                literal(version, message),
                "{version}"
            );
            assert_eq!(
                encode_error(&error),
                encode_error(&unknown),
                "{name} at {version}: the decoder's answer is the unknown operation's"
            );
        }
    }
}

// ---- PG2: 0.1 pinned apart ----------------------------------------------------------------------------

/// What the shipped 0.1 build answers to a request that has an `operation` member, whatever its value.
const UNKNOWN_OPERATION_AT_0_1: &str = r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"operation","rule":"unknown-field","message":"The request has a field this version does not define: operation."}"#;

const GRID_0_1: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[]}"#;

/// The byte length and SHA-256 of the shipped answer to [`GRID_0_1`].
const GRID_0_1_LENGTH: usize = 976;
const GRID_0_1_SHA256: &str = "c43d53549dc33b5f088385345cf7b6d6e8521687d13ce9668ac09787132472da";

#[test]
fn pg2_at_0_1_the_operation_member_is_an_unknown_field_even_as_a_new_operation_or_grid() {
    for name in ["pulses", "pulse-count", "grid"] {
        let request = GRID_0_1.replacen(
            r#""version":"0.1","#,
            &format!(r#""version":"0.1","operation":"{name}","#),
            1,
        );
        assert_ne!(request, GRID_0_1);
        assert_eq!(answer(&request), UNKNOWN_OPERATION_AT_0_1, "{name}");
        assert_eq!(
            answer(&format!(r#"{{"version":"0.1","operation":"{name}"}}"#)),
            UNKNOWN_OPERATION_AT_0_1,
            "{name}: the bare request"
        );
        let error = decode_any_request(request.as_bytes()).expect_err("an unknown field");
        assert_eq!(
            encode_error(&error),
            UNKNOWN_OPERATION_AT_0_1,
            "{name}: decoded"
        );
    }
    let normal = answer(GRID_0_1);
    assert!(normal.starts_with(r#"{"kind":"grid-result","version":"0.1""#));
    assert_eq!(normal.len(), GRID_0_1_LENGTH);
    assert_eq!(sha256_hex(normal.as_bytes()), GRID_0_1_SHA256);
}

// ---- PG6: an omitted operation is the grid -----------------------------------------------------------

#[test]
fn pg6_at_0_8_a_request_with_no_operation_is_the_grid_and_the_0_7_answer() {
    let timeline = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":2,"divisions":[2]"#;
    let omitted_07 = format!(r#"{{"version":"0.7",{timeline}}}"#);
    let named_07 = format!(r#"{{"version":"0.7","operation":"grid",{timeline}}}"#);
    let omitted_08 = format!(r#"{{"version":"0.8",{timeline}}}"#);
    let named_08 = format!(r#"{{"version":"0.8","operation":"grid",{timeline}}}"#);
    let reference = answer(&omitted_07);
    assert!(
        reference.starts_with(r#"{"kind":"grid-result","version":"0.7""#),
        "{reference}"
    );
    assert_eq!(answer(&named_07), reference, "0.7: named and omitted agree");

    let omitted = answer(&omitted_08);
    assert!(
        omitted.starts_with(r#"{"kind":"grid-result","version":"0.8""#),
        "{omitted}"
    );
    assert_eq!(
        omitted,
        answer(&named_08),
        "0.8: omitted equals the named grid"
    );
    assert_eq!(
        written_back(&omitted),
        reference,
        "0.8: equals the 0.7 answer with the version written back"
    );
}

// ---- PG7: the ten operations keep every 0.7 capability at 0.8 -------------------------------------------

const BASE_TIMELINE: &str = r#""sampleRate":48000"#;

const FOUR_FOUR: &str = r#""meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]"#;

/// One `changes` member: a single entry at bar 3 (90 BPM, still 4/4 grouped 1+1+1+1).
const ONE_CHANGE: &str = r#","changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]}]"#;

/// The three capabilities 0.7 added to every operation.
#[derive(Clone, Copy, Debug)]
enum Capability {
    RatioTempo,
    BarBeforeBarOne,
    Changes,
}

const CAPABILITIES: [Capability; 3] = [
    Capability::RatioTempo,
    Capability::BarBeforeBarOne,
    Capability::Changes,
];

fn coordinate(bar: i64) -> String {
    format!(r#"{{"bar":{bar},"span":2,"fraction":{{"numerator":"1","denominator":"3"}}}}"#)
}

/// The members of `operation` after the timeline; `before` puts its positions before bar 1.
fn operation_body(operation: &str, before: bool) -> String {
    let bar = if before { 0 } else { 2 };
    let unit_fraction = r#"{"numerator":"1","denominator":"1"}"#;
    match operation {
        "grid" => format!(
            r#","startBar":{},"barCount":2,"divisions":[2,3]"#,
            if before { 0 } else { 1 }
        ),
        "resolve" => format!(r#","points":[{}]"#, coordinate(bar)),
        "reexpress" => format!(
            r#","points":[{{"coordinate":{}}}],"sampleRates":[44100]"#,
            coordinate(bar)
        ),
        "locate" => format!(
            r#","times":[{{"frame":"{}"}}]"#,
            if before { "-1000" } else { "1000" }
        ),
        "offset" => format!(
            r#","items":[{{"from":{},"by":{{"amount":{unit_fraction},"unit":"bars"}}}}]"#,
            coordinate(bar)
        ),
        "window" | "count" => format!(
            r#","window":{{"firstFrame":"{}","endFrameExclusive":"50000"}},"divisions":[2,3]"#,
            if before { "-100000" } else { "0" }
        ),
        "phase" => format!(
            r#","cycleLength":{{"amount":{unit_fraction},"unit":"bars"}},"anchor":{{"coordinate":{}}},"points":[{{"coordinate":{}}}]"#,
            coordinate(1),
            coordinate(bar)
        ),
        "unphase" => format!(
            r#","cycleLength":{{"amount":{unit_fraction},"unit":"bars"}},"anchor":{{"coordinate":{}}},"items":[{{"cycle":"{}","phase":{{"numerator":"1","denominator":"2"}}}}]"#,
            coordinate(1),
            if before { "-1" } else { "2" }
        ),
        "coincidence" => format!(
            r#","cycleLengths":[{{"amount":{{"numerator":"1","denominator":"2"}},"unit":"bars"}},{{"amount":{{"numerator":"1","denominator":"3"}},"unit":"bars"}}],"anchor":{{"coordinate":{}}},"count":3"#,
            coordinate(if before { 0 } else { 1 })
        ),
        other => panic!("an operation of 0.4 to 0.7: {other}"),
    }
}

/// A request of `operation` naming `version` with one capability.
fn capability_request(version: &str, operation: &str, capability: Capability) -> String {
    let (tempo, changes, before) = match capability {
        Capability::RatioTempo => ("400/3", "", false),
        Capability::BarBeforeBarOne => ("120", "", true),
        Capability::Changes => ("120", ONE_CHANGE, false),
    };
    format!(
        r#"{{"version":"{version}","operation":"{operation}","tempo":{{"value":"{tempo}","note":"quarter"}},{FOUR_FOUR},{BASE_TIMELINE}{changes}{}}}"#,
        operation_body(operation, before)
    )
}

#[test]
fn guard_pg7_requests_are_accepted_at_0_7_so_a_failure_at_0_8_is_the_gate() {
    assert_eq!(Operation::ALL.len(), 10);
    for operation in Operation::ALL {
        for capability in CAPABILITIES {
            let text = answer(&capability_request("0.7", operation.as_str(), capability));
            assert!(
                text.starts_with(r#"{"kind":""#)
                    && !text.starts_with(r#"{"kind":"error""#)
                    && text.contains(r#""version":"0.7""#),
                "{operation:?} {capability:?} at 0.7: {text}"
            );
        }
    }
}

#[test]
fn pg7_every_existing_operation_accepts_ratio_tempos_early_bars_and_changes_at_0_8() {
    for operation in Operation::ALL {
        for capability in CAPABILITIES {
            let name = operation.as_str();
            let reference = answer(&capability_request("0.7", name, capability));
            let text = answer(&capability_request("0.8", name, capability));
            assert!(
                !text.starts_with(r#"{"kind":"error""#),
                "{name} {capability:?} at 0.8 is refused: {text}"
            );
            assert_eq!(
                written_back(&text),
                reference,
                "{name} {capability:?}: the 0.8 answer is the 0.7 answer with the version written back"
            );
        }
    }
}

// ---- PG1, the typed leg -------------------------------------------------------------------------------

/// **The typed leg of PG1.** It uses the typed API of the pulse trains (`TypedPulsesRequest`,
/// `TypedPulseCountRequest`, `answer_pulses_typed`, `answer_pulse_count_typed`), which does not exist on the
/// shipped build: this is the only part of the file that fails to compile there.
mod typed_leg {
    use timetravel_contract::{Assign, DurationUnit, encode_error};
    use timetravel_engine::api::{
        TypedCoordinate, TypedCycleLength, TypedFraction, TypedInstant, TypedMeter,
        TypedPulseCountRequest, TypedPulsesRequest, TypedTempo, TypedWindow,
        answer_pulse_count_typed, answer_pulses_typed,
    };
    use timetravel_engine::generator::FrameRounding;
    use timetravel_engine::timeline::CountedNote;

    use super::{MESSAGES, literal};

    fn tempo() -> TypedTempo {
        TypedTempo {
            value: "120".to_owned(),
            note: CountedNote::Quarter,
            dotted: false,
        }
    }

    fn meter() -> TypedMeter {
        TypedMeter {
            numerator: 4,
            denominator: 4,
        }
    }

    fn cycle_length() -> TypedCycleLength {
        TypedCycleLength {
            amount: TypedFraction {
                numerator: 3,
                denominator: 8,
            },
            unit: DurationUnit::WholeNotes,
        }
    }

    fn anchor() -> TypedInstant {
        TypedInstant::Coordinate(TypedCoordinate {
            bar: 1,
            span: 1,
            fraction: TypedFraction {
                numerator: 0,
                denominator: 1,
            },
        })
    }

    fn window() -> TypedWindow {
        TypedWindow {
            first_frame: 0,
            end_frame_exclusive: 144_000,
        }
    }

    fn pulses(version: &str) -> TypedPulsesRequest {
        TypedPulsesRequest {
            version: version.to_owned(),
            tempo: tempo(),
            meter: meter(),
            beat_grouping: vec![1, 1, 1, 1],
            sample_rate: 48_000,
            changes: Vec::new(),
            cycle_length: cycle_length(),
            anchor: anchor(),
            window: window(),
            assign: Assign::Time,
            frame_rounding: FrameRounding::Off,
        }
    }

    fn pulse_count(version: &str) -> TypedPulseCountRequest {
        TypedPulseCountRequest {
            version: version.to_owned(),
            tempo: tempo(),
            meter: meter(),
            beat_grouping: vec![1, 1, 1, 1],
            sample_rate: 48_000,
            changes: Vec::new(),
            cycle_length: cycle_length(),
            anchor: anchor(),
            window: window(),
            assign: Assign::Time,
        }
    }

    #[test]
    fn pg1_typed_requests_naming_a_new_operation_at_0_2_to_0_7_are_the_unknown_operation_answer() {
        for (version, message) in MESSAGES {
            let expected = literal(version, message);
            let counted = answer_pulse_count_typed(&pulse_count(version))
                .expect_err("pulse-count is not defined at this version");
            assert_eq!(encode_error(&counted), expected, "pulse-count at {version}");
            let listed = answer_pulses_typed(&pulses(version))
                .expect_err("pulses is not defined at this version");
            assert_eq!(encode_error(&listed), expected, "pulses at {version}");
        }
    }
}
