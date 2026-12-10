//! Contract 0.7: the `changes` member at the decoder (proposal 3.1), at the JSON
//! level. Written before the behaviour (the red state): every request that names
//! `"0.7"` is refused on the 0.6 build as an unsupported version, so the tests
//! below that need a 0.7 request to be decoded or refused for a reason fail at run
//! time. The guards that pass today (`guard_`) pin what must not change: `changes`
//! is an unknown field at 0.1 to 0.6, whatever its value.
//!
//! The decoder checks the written form only: the count, `at.bar`, the order, and
//! each entry's tempo, meter and grouping with the checks of the top-level fields
//! of the same name (reported at `changes[i].tempo.value` and so on). Every
//! expected code, rule, limit and field path is the proposal's table 3.1. The
//! gate method `timeline_changes` is in `changes_gate.rs`.

use serde_json::Value;

use timetravel_contract::{ContractVersion, Operation, decode_any_request, encode_error};

const TIMELINE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000"#;

/// The proposal's exact wire shape of one entry.
const ENTRY: &str = r#"{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}"#;

const ORIGIN: &str = r#"{"bar":1,"span":1,"fraction":{"numerator":"0","denominator":"1"}}"#;
const BARS: &str = r#"{"amount":{"numerator":"1","denominator":"1"},"unit":"bars"}"#;
const FIRST_THREE: [Operation; 3] = [Operation::Grid, Operation::Resolve, Operation::Coincidence];

/// The members of a minimal valid request of each operation.
fn members(operation: Operation) -> String {
    match operation {
        Operation::Grid => r#""startBar":1,"barCount":1,"divisions":[]"#.to_owned(),
        Operation::Resolve => format!(r#""points":[{ORIGIN}]"#),
        Operation::Reexpress => r#""points":[{"frame":"0"}],"sampleRates":[44100]"#.to_owned(),
        Operation::Locate => r#""times":[{"frame":"0"}]"#.to_owned(),
        Operation::Offset => format!(r#""items":[{{"from":{ORIGIN},"by":{BARS}}}]"#),
        Operation::Phase => {
            format!(r#""cycleLength":{BARS},"points":[{{"coordinate":{ORIGIN}}}]"#)
        }
        Operation::Unphase => format!(
            r#""cycleLength":{BARS},"items":[{{"cycle":"0","phase":{{"numerator":"0","denominator":"1"}}}}]"#
        ),
        Operation::Coincidence => format!(r#""cycleLengths":[{BARS}]"#),
        Operation::Window | Operation::Count => {
            r#""window":{"firstFrame":"0","endFrameExclusive":"4800"}"#.to_owned()
        }
        Operation::Pulses | Operation::PulseCount => {
            format!(
                r#""window":{{"firstFrame":"0","endFrameExclusive":"4800"}},"cycleLength":{BARS}"#
            )
        }
    }
}

/// A request of `operation` at `version` with `changes` (the JSON text of the
/// value) inserted straight after `sampleRate`, or no `changes` at all. Version
/// 0.1 has no `operation` member.
fn doc_with(
    version: &str,
    operation: Operation,
    timeline: &str,
    changes: Option<&str>,
    members: &str,
) -> String {
    let mut parts = vec![format!(r#""version":"{version}""#)];
    if version != "0.1" {
        parts.push(format!(r#""operation":"{}""#, operation.as_str()));
    }
    parts.push(timeline.to_owned());
    if let Some(changes) = changes {
        parts.push(format!(r#""changes":{changes}"#));
    }
    parts.push(members.to_owned());
    format!("{{{}}}", parts.join(","))
}

fn doc(version: &str, operation: Operation, changes: Option<&str>) -> String {
    doc_with(version, operation, TIMELINE, changes, &members(operation))
}

fn at_0_7(operation: Operation, changes: &str) -> String {
    doc("0.7", operation, Some(changes))
}

/// The refusal of `text` as the encoded error document, parsed.
fn refusal(text: &str) -> Value {
    match decode_any_request(text.as_bytes()) {
        Ok(_) => panic!("accepted, expected a refusal: {text}"),
        Err(error) => serde_json::from_str(&encode_error(&error)).expect("an error document"),
    }
}

fn accepted(text: &str) {
    if let Err(error) = decode_any_request(text.as_bytes()) {
        panic!("refused ({}): {text}", encode_error(&error));
    }
}

fn text_of<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/// `invalid-field`, the rule and the field path.
fn expect_invalid(text: &str, rule: &str, field: &str) {
    let error = refusal(text);
    assert_eq!(
        (
            text_of(&error, "code"),
            text_of(&error, "rule"),
            text_of(&error, "field")
        ),
        (Some("invalid-field"), Some(rule), Some(field)),
        "{error} for {text}"
    );
}

/// `limit-exceeded`, the limit name and value, and the field path.
fn expect_limit(text: &str, name: &str, value: &str, field: &str) {
    let error = refusal(text);
    let limit = error.get("limit");
    assert_eq!(
        (
            text_of(&error, "code"),
            limit.and_then(|limit| text_of(limit, "name")),
            limit.and_then(|limit| text_of(limit, "value")),
            text_of(&error, "field"),
        ),
        (Some("limit-exceeded"), Some(name), Some(value), Some(field)),
        "{error} for {text}"
    );
}

fn list(entries: &[String]) -> String {
    format!("[{}]", entries.join(","))
}

/// An entry at `bar` with the given members replaced (`None` keeps the proposal's).
fn entry_with(
    at: Option<&str>,
    tempo: Option<&str>,
    meter: Option<&str>,
    grouping: Option<&str>,
) -> String {
    let mut members = Vec::new();
    for (key, value, kept) in [
        ("at", at, r#"{"bar":3}"#),
        ("tempo", tempo, r#"{"value":"90","note":"quarter"}"#),
        ("meter", meter, r#"{"numerator":7,"denominator":8}"#),
        ("beatGrouping", grouping, "[3,2,2]"),
    ] {
        let value = value.unwrap_or(kept);
        if value != "-" {
            members.push(format!(r#""{key}":{value}"#));
        }
    }
    format!("{{{}}}", members.join(","))
}

fn entry_at(bar: i64) -> String {
    entry_with(Some(&format!(r#"{{"bar":{bar}}}"#)), None, None, None)
}

fn single(entry: &str) -> String {
    format!("[{entry}]")
}

// ---------------------------------------------------------------------------
// Before 0.7 and the unsupported versions: guards that pass today
// ---------------------------------------------------------------------------

#[test]
fn guard_changes_is_an_unknown_field_at_0_1_to_0_6_for_every_operation() {
    for text in ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6"] {
        let version = ContractVersion::parse(text).expect("a version");
        for operation in version.operations() {
            // Whatever its value: the field is unknown before its value is read.
            for value in [
                ENTRY.to_owned(),
                format!("[{ENTRY}]"),
                "[]".to_owned(),
                "5".to_owned(),
            ] {
                let request = doc(text, *operation, Some(&value));
                expect_invalid(&request, "unknown-field", "changes");
            }
        }
    }
}

#[test]
fn guard_a_later_unsupported_version_is_still_unsupported_with_changes() {
    let request = doc("0.9", Operation::Grid, Some(&single(ENTRY)));
    let error = refusal(&request);
    assert_eq!(
        text_of(&error, "code"),
        Some("unsupported-version"),
        "{error}"
    );
}

// ---------------------------------------------------------------------------
// Acceptance at 0.7
// ---------------------------------------------------------------------------

#[test]
fn changes_a_valid_entry_is_accepted_for_every_operation() {
    for operation in Operation::ALL {
        accepted(&at_0_7(operation, &single(ENTRY)));
    }
}

#[test]
fn changes_an_empty_list_decodes_to_the_same_request_as_no_changes() {
    for operation in Operation::ALL {
        let without = decode_any_request(doc("0.7", operation, None).as_bytes())
            .unwrap_or_else(|error| panic!("{}", encode_error(&error)));
        let empty = decode_any_request(doc("0.7", operation, Some("[]")).as_bytes())
            .unwrap_or_else(|error| panic!("{}", encode_error(&error)));
        assert_eq!(empty, without, "{}", operation.as_str());
    }
}

#[test]
fn changes_a_no_op_entry_and_a_repeated_entry_are_accepted() {
    let same_as_top = entry_with(
        Some(r#"{"bar":2}"#),
        Some(r#"{"value":"120","note":"quarter"}"#),
        Some(r#"{"numerator":4,"denominator":4}"#),
        Some("[1,1,1,1]"),
    );
    accepted(&at_0_7(Operation::Grid, &single(&same_as_top)));
    accepted(&at_0_7(Operation::Grid, &list(&[entry_at(2), entry_at(5)])));
}

#[test]
fn changes_an_entry_may_carry_a_ratio_tempo_and_its_own_meter_and_grouping() {
    // 7/8 grouped 2+2+3 under a top level of 4/4: the grouping adds up to the
    // entry's own numerator, not the request's.
    let ratio = entry_with(
        None,
        Some(r#"{"value":"400/3","note":"quarter","dotted":true}"#),
        Some(r#"{"numerator":7,"denominator":8}"#),
        Some("[2,2,3]"),
    );
    for operation in FIRST_THREE {
        accepted(&at_0_7(operation, &single(&ratio)));
    }
}

#[test]
fn changes_256_entries_are_accepted_and_257_are_refused() {
    let entries = |count: i64| list(&(2..2 + count).map(entry_at).collect::<Vec<_>>());
    for operation in Operation::ALL {
        accepted(&at_0_7(operation, &entries(256)));
    }
    for operation in FIRST_THREE {
        expect_limit(
            &at_0_7(operation, &entries(257)),
            "changes-per-request",
            "256",
            "changes",
        );
    }
}

#[test]
fn changes_at_bar_2_and_1010000_are_accepted() {
    for operation in Operation::ALL {
        accepted(&at_0_7(operation, &single(&entry_at(2))));
        accepted(&at_0_7(operation, &single(&entry_at(1_010_000))));
    }
}

// ---------------------------------------------------------------------------
// The refusal table (proposal 3.1)
// ---------------------------------------------------------------------------

#[test]
fn table_changes_that_is_not_an_array_is_wrong_type() {
    for operation in FIRST_THREE {
        for value in ["{}", r#""x""#, "5", "null", "true"] {
            expect_invalid(&at_0_7(operation, value), "wrong-type", "changes");
        }
    }
}

#[test]
fn table_an_entry_or_at_that_is_not_an_object_is_wrong_type() {
    for operation in FIRST_THREE {
        for value in ["5", "null", r#""x""#, "[]"] {
            expect_invalid(
                &at_0_7(operation, &format!("[{value}]")),
                "wrong-type",
                "changes[0]",
            );
        }
        expect_invalid(
            &at_0_7(operation, &list(&[entry_at(2), "5".to_owned()])),
            "wrong-type",
            "changes[1]",
        );
        expect_invalid(
            &at_0_7(operation, &single(&entry_with(Some("5"), None, None, None))),
            "wrong-type",
            "changes[0].at",
        );
    }
}

#[test]
fn table_more_than_256_entries_is_changes_per_request_at_changes() {
    let entries: Vec<String> = (2..259).map(entry_at).collect();
    for operation in FIRST_THREE {
        expect_limit(
            &at_0_7(operation, &list(&entries)),
            "changes-per-request",
            "256",
            "changes",
        );
    }
}

#[test]
fn table_a_missing_member_is_required_at_its_path() {
    for operation in FIRST_THREE {
        for (entry, field) in [
            (entry_with(Some("-"), None, None, None), "changes[0].at"),
            (
                entry_with(Some("{}"), None, None, None),
                "changes[0].at.bar",
            ),
            (entry_with(None, Some("-"), None, None), "changes[0].tempo"),
            (entry_with(None, None, Some("-"), None), "changes[0].meter"),
            (
                entry_with(None, None, None, Some("-")),
                "changes[0].beatGrouping",
            ),
        ] {
            expect_invalid(&at_0_7(operation, &single(&entry)), "required", field);
        }
        let second = entry_with(None, Some("-"), None, None);
        expect_invalid(
            &at_0_7(operation, &list(&[entry_at(2), second])),
            "required",
            "changes[1].tempo",
        );
    }
}

#[test]
fn table_at_bar_that_is_not_a_whole_number() {
    for operation in FIRST_THREE {
        for value in ["2.5", "3e0"] {
            let entry = entry_with(Some(&format!(r#"{{"bar":{value}}}"#)), None, None, None);
            expect_invalid(
                &at_0_7(operation, &single(&entry)),
                "whole-number",
                "changes[0].at.bar",
            );
        }
        for value in [r#""3""#, "true"] {
            let entry = entry_with(Some(&format!(r#"{{"bar":{value}}}"#)), None, None, None);
            expect_invalid(
                &at_0_7(operation, &single(&entry)),
                "wrong-type",
                "changes[0].at.bar",
            );
        }
    }
}

#[test]
fn table_at_bar_below_2_is_allowed_range() {
    for operation in FIRST_THREE {
        for bar in [1, 0, -1, -999] {
            expect_invalid(
                &at_0_7(operation, &single(&entry_at(bar))),
                "allowed-range",
                "changes[0].at.bar",
            );
        }
        // The same path inside a later entry.
        expect_invalid(
            &at_0_7(operation, &list(&[entry_at(2), entry_at(1)])),
            "allowed-range",
            "changes[1].at.bar",
        );
    }
}

#[test]
fn table_at_bar_above_1010000_is_the_bar_number_limit() {
    for operation in FIRST_THREE {
        expect_limit(
            &at_0_7(operation, &single(&entry_at(1_010_001))),
            "bar-number",
            "1010000",
            "changes[0].at.bar",
        );
    }
}

#[test]
fn table_at_bar_not_above_the_previous_entry_is_change_order() {
    for operation in FIRST_THREE {
        for (bars, field) in [
            (vec![3, 3], "changes[1].at.bar"),
            (vec![5, 3], "changes[1].at.bar"),
            (vec![2, 5, 4], "changes[2].at.bar"),
            (vec![2, 2], "changes[1].at.bar"),
            (vec![4, 6, 6, 9], "changes[2].at.bar"),
        ] {
            let entries: Vec<String> = bars.iter().map(|bar| entry_at(*bar)).collect();
            expect_invalid(&at_0_7(operation, &list(&entries)), "change-order", field);
        }
    }
}

#[test]
fn table_an_unknown_member_is_unknown_field_at_its_own_path() {
    for operation in FIRST_THREE {
        let with_extra = |entry: &str, extra: &str| {
            let body = entry.trim_end_matches('}');
            format!("{body},{extra}}}")
        };
        for (extra, field) in [
            (r#""bogus":1"#, "changes[0].bogus"),
            // One sample rate a request: an entry may not name one.
            (r#""sampleRate":44100"#, "changes[0].sampleRate"),
        ] {
            expect_invalid(
                &at_0_7(operation, &single(&with_extra(ENTRY, extra))),
                "unknown-field",
                field,
            );
        }
        for (entry, field) in [
            (
                entry_with(Some(r#"{"bar":3,"span":1}"#), None, None, None),
                "changes[0].at.span",
            ),
            (
                entry_with(
                    None,
                    Some(r#"{"value":"90","note":"quarter","bogus":1}"#),
                    None,
                    None,
                ),
                "changes[0].tempo.bogus",
            ),
            (
                entry_with(
                    None,
                    None,
                    Some(r#"{"numerator":7,"denominator":8,"bogus":1}"#),
                    None,
                ),
                "changes[0].meter.bogus",
            ),
        ] {
            expect_invalid(&at_0_7(operation, &single(&entry)), "unknown-field", field);
        }
    }
}

#[test]
fn table_a_member_of_the_wrong_type_is_wrong_type_at_its_path() {
    for operation in FIRST_THREE {
        for (entry, field) in [
            (
                entry_with(None, Some(r#""x""#), None, None),
                "changes[0].tempo",
            ),
            (entry_with(None, None, Some("[]"), None), "changes[0].meter"),
            (
                entry_with(None, None, None, Some("{}")),
                "changes[0].beatGrouping",
            ),
        ] {
            expect_invalid(&at_0_7(operation, &single(&entry)), "wrong-type", field);
        }
    }
}

#[test]
fn table_a_tempo_fault_is_reported_at_the_entrys_own_tempo() {
    for operation in FIRST_THREE {
        let tempo = |value: &str| {
            entry_with(
                None,
                Some(&format!(r#"{{"value":"{value}","note":"quarter"}}"#)),
                None,
                None,
            )
        };
        for (value, rule) in [
            ("0", "greater-than-zero"),
            ("abc", "tempo-text"),
            ("400/0", "tempo-ratio-denominator"),
            ("4/x", "tempo-ratio-text"),
        ] {
            expect_invalid(
                &at_0_7(operation, &single(&tempo(value))),
                rule,
                "changes[0].tempo.value",
            );
        }
        expect_limit(
            &at_0_7(operation, &single(&tempo("1234567"))),
            "tempo-whole-digits",
            "6",
            "changes[0].tempo.value",
        );
        expect_limit(
            &at_0_7(operation, &single(&tempo("1234567890123/1"))),
            "tempo-numerator-digits",
            "12",
            "changes[0].tempo.value",
        );
        expect_invalid(
            &at_0_7(
                operation,
                &single(&entry_with(
                    None,
                    Some(r#"{"value":"90","note":"bogus"}"#),
                    None,
                    None,
                )),
            ),
            "allowed-value",
            "changes[0].tempo.note",
        );
        expect_invalid(
            &at_0_7(
                operation,
                &single(&entry_with(
                    None,
                    Some(r#"{"value":"90","note":"quarter","dotted":"yes"}"#),
                    None,
                    None,
                )),
            ),
            "wrong-type",
            "changes[0].tempo.dotted",
        );
        // Inside a later entry the path carries that entry's index.
        let second = tempo("0");
        expect_invalid(
            &at_0_7(operation, &list(&[entry_at(2), second])),
            "greater-than-zero",
            "changes[1].tempo.value",
        );
    }
}

#[test]
fn table_a_meter_fault_is_reported_at_the_entrys_own_meter() {
    for operation in FIRST_THREE {
        for numerator in [0, 33] {
            let entry = entry_with(
                None,
                None,
                Some(&format!(r#"{{"numerator":{numerator},"denominator":8}}"#)),
                Some("[1]"),
            );
            expect_invalid(
                &at_0_7(operation, &single(&entry)),
                "allowed-range",
                "changes[0].meter.numerator",
            );
        }
        let entry = entry_with(None, None, Some(r#"{"numerator":7,"denominator":3}"#), None);
        expect_invalid(
            &at_0_7(operation, &single(&entry)),
            "allowed-value",
            "changes[0].meter.denominator",
        );
    }
}

#[test]
fn table_a_grouping_fault_is_judged_against_the_entrys_own_numerator() {
    for operation in FIRST_THREE {
        // 7/8 grouped 2+2: adds up to 4, not the entry's 7.
        let short = entry_with(None, None, None, Some("[2,2]"));
        expect_invalid(
            &at_0_7(operation, &single(&short)),
            "grouping-sum",
            "changes[0].beatGrouping",
        );
        // 4/4 grouped 2+2+3 adds up to 7, not the entry's 4 (and not the top
        // level's 4 either way: the entry's own numerator decides).
        let long = entry_with(
            None,
            None,
            Some(r#"{"numerator":4,"denominator":4}"#),
            Some("[2,2,3]"),
        );
        expect_invalid(
            &at_0_7(operation, &single(&long)),
            "grouping-sum",
            "changes[0].beatGrouping",
        );
        let empty = entry_with(None, None, None, Some("[]"));
        expect_invalid(
            &at_0_7(operation, &single(&empty)),
            "grouping-sum",
            "changes[0].beatGrouping",
        );
        let zero = entry_with(None, None, None, Some("[0,7]"));
        expect_invalid(
            &at_0_7(operation, &single(&zero)),
            "positive-whole-number",
            "changes[0].beatGrouping[0]",
        );
        // The same grouping inside the second entry is reported at index 1.
        expect_invalid(
            &at_0_7(operation, &list(&[entry_at(2), short])),
            "grouping-sum",
            "changes[1].beatGrouping",
        );
    }
}

// ---------------------------------------------------------------------------
// The order of the checks (proposal 3.1)
// ---------------------------------------------------------------------------

#[test]
fn order_the_count_is_judged_before_any_entry() {
    // 257 entries, the first of them malformed: the count is reported.
    let mut entries = vec![entry_at(0)];
    entries.extend((2..258).map(entry_at));
    assert_eq!(entries.len(), 257);
    for operation in FIRST_THREE {
        expect_limit(
            &at_0_7(operation, &list(&entries)),
            "changes-per-request",
            "256",
            "changes",
        );
    }
}

#[test]
fn order_entries_are_read_in_order() {
    for operation in FIRST_THREE {
        let first = entry_with(
            None,
            None,
            Some(r#"{"numerator":33,"denominator":8}"#),
            None,
        );
        let second = entry_with(None, Some(r#"{"value":"0","note":"quarter"}"#), None, None);
        expect_invalid(
            &at_0_7(
                operation,
                &list(&[entry_at(2), first.clone(), second.clone()]),
            ),
            "allowed-range",
            "changes[1].meter.numerator",
        );
        // The second entry's own fault is found when the first is valid.
        expect_invalid(
            &at_0_7(operation, &list(&[entry_at(2), second])),
            "greater-than-zero",
            "changes[1].tempo.value",
        );
    }
}

#[test]
fn order_within_an_entry_it_is_at_then_tempo_then_meter_then_grouping() {
    for operation in FIRST_THREE {
        let bad_tempo = r#"{"value":"0","note":"quarter"}"#;
        let bad_meter = r#"{"numerator":33,"denominator":8}"#;
        let bad_group = "[2,2]";
        // Missing `at` beats a bad tempo.
        expect_invalid(
            &at_0_7(
                operation,
                &single(&entry_with(Some("-"), Some(bad_tempo), None, None)),
            ),
            "required",
            "changes[0].at",
        );
        // A bad `at.bar` beats a bad tempo, a bad meter and a bad grouping.
        expect_invalid(
            &at_0_7(
                operation,
                &single(&entry_with(
                    Some(r#"{"bar":0}"#),
                    Some(bad_tempo),
                    Some(bad_meter),
                    Some(bad_group),
                )),
            ),
            "allowed-range",
            "changes[0].at.bar",
        );
        // A bad tempo beats a bad meter and a bad grouping.
        expect_invalid(
            &at_0_7(
                operation,
                &single(&entry_with(
                    None,
                    Some(bad_tempo),
                    Some(bad_meter),
                    Some(bad_group),
                )),
            ),
            "greater-than-zero",
            "changes[0].tempo.value",
        );
        // A bad meter beats a bad grouping.
        expect_invalid(
            &at_0_7(
                operation,
                &single(&entry_with(None, None, Some(bad_meter), Some(bad_group))),
            ),
            "allowed-range",
            "changes[0].meter.numerator",
        );
    }
}

#[test]
fn order_changes_is_read_after_sample_rate_and_before_the_operations_own_fields() {
    let bad_changes = single(&entry_at(0));
    // After `sampleRate`: a bad sample rate is reported first.
    let bad_rate = TIMELINE.replace(r#""sampleRate":48000"#, r#""sampleRate":0"#);
    for operation in FIRST_THREE {
        let request = doc_with(
            "0.7",
            operation,
            &bad_rate,
            Some(&bad_changes),
            &members(operation),
        );
        expect_invalid(&request, "positive-whole-number", "sampleRate");
    }
    // And after the top-level meter.
    let bad_meter = TIMELINE.replace(r#""numerator":4"#, r#""numerator":33"#);
    for operation in FIRST_THREE {
        let request = doc_with(
            "0.7",
            operation,
            &bad_meter,
            Some(&bad_changes),
            &members(operation),
        );
        expect_invalid(&request, "allowed-range", "meter.numerator");
    }
    // Before the operation's own fields.
    let bad_grid = r#""startBar":1,"barCount":0,"divisions":[]"#;
    let request = doc_with(
        "0.7",
        Operation::Grid,
        TIMELINE,
        Some(&bad_changes),
        bad_grid,
    );
    expect_invalid(&request, "allowed-range", "changes[0].at.bar");
    let bad_points = r#""points":5"#;
    let request = doc_with(
        "0.7",
        Operation::Resolve,
        TIMELINE,
        Some(&bad_changes),
        bad_points,
    );
    expect_invalid(&request, "allowed-range", "changes[0].at.bar");
    // With valid changes the operation's own fault is still found.
    let request = doc_with(
        "0.7",
        Operation::Resolve,
        TIMELINE,
        Some(&single(ENTRY)),
        bad_points,
    );
    expect_invalid(&request, "wrong-type", "points");
}
