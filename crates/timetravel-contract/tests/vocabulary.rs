//! Tests for the contract's complete vocabulary and wording (BR6.3, BR1.8;
//! AC5.1.3, AC5.1.4): every error U2 adds has a constructor and a plain-language
//! message in the contract's own words, every rule named in the contract
//! summary is one the crate can produce, and the contract summary documents what
//! a position means and how versions may change. Written before the behaviour.

use std::collections::BTreeSet;

use timetravel_contract::{
    ContractError, ErrorCode, SUPPORTED_VERSIONS, decode_request, encode_error, limits,
};

const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md"
);

fn summary() -> String {
    std::fs::read_to_string(SUMMARY).expect("the contract summary is readable")
}

#[test]
fn vocabulary_tempo_text_and_greater_than_zero() {
    assert_eq!(
        encode_error(&ContractError::tempo_text()),
        r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"tempo-text","message":"Tempo must be written as digits with an optional decimal point and digits, such as 120 or 133.3."}"#
    );
    assert_eq!(
        encode_error(&ContractError::greater_than_zero()),
        r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"tempo.value","rule":"greater-than-zero","message":"Tempo must be greater than zero."}"#
    );
}

#[test]
fn vocabulary_allowed_value_names_the_allowed_words() {
    let message = |path: &str| ContractError::allowed_value(path).message.clone();
    assert_eq!(
        message("tempo.note"),
        "Tempo note must be one of whole, half, quarter, eighth, sixteenth or thirty-second."
    );
    assert_eq!(
        message("meter.denominator"),
        "Meter denominator must be one of 1, 2, 4, 8, 16 or 32."
    );
    assert_eq!(message("frameRounding"), "Frame rounding must be nearest.");
    let error = ContractError::allowed_value("tempo.note");
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.field.as_deref(), Some("tempo.note"));
    assert_eq!(error.rule.as_deref(), Some("allowed-value"));
    assert_eq!(error.version, "0.1");
}

#[test]
fn vocabulary_allowed_range_and_grouping_sum() {
    let error = ContractError::allowed_range("meter.numerator");
    assert_eq!(
        encode_error(&error),
        r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"meter.numerator","rule":"allowed-range","message":"Meter numerator must be from 1 to 32."}"#
    );
    let error = ContractError::grouping_sum(7);
    assert_eq!(
        encode_error(&error),
        r#"{"kind":"error","version":"0.1","code":"invalid-field","field":"beatGrouping","rule":"grouping-sum","message":"Beat grouping must add up to the meter numerator, 7, with every part 1 or more."}"#
    );
}

#[test]
fn vocabulary_positive_whole_number_uses_the_label_function() {
    let cases = [
        (
            "sampleRate",
            "Sample rate must be a whole number of 1 or more.",
        ),
        ("startBar", "Start bar must be a whole number of 1 or more."),
        ("barCount", "Bar count must be a whole number of 1 or more."),
        (
            "divisions[2]",
            "Divisions[2] must be a whole number of 1 or more.",
        ),
        (
            "beatGrouping[0]",
            "Each beat grouping entry must be a whole number of 1 or more.",
        ),
        (
            "beatGrouping[3]",
            "Each beat grouping entry must be a whole number of 1 or more.",
        ),
    ];
    for (path, message) in cases {
        let error = ContractError::positive_whole_number(path);
        assert_eq!(error.code, ErrorCode::InvalidField, "{path}");
        assert_eq!(error.field.as_deref(), Some(path));
        assert_eq!(error.rule.as_deref(), Some("positive-whole-number"));
        assert_eq!(error.message, message, "{path}");
    }
}

#[test]
fn vocabulary_each_field_limit_names_its_field_limit_and_value() {
    let cases = [
        (
            ContractError::sample_rate_limit(),
            "sampleRate",
            "sample-rate",
            "1000000",
            "Sample rate is above the limit of 1000000.",
        ),
        (
            ContractError::start_bar_limit(),
            "startBar",
            "start-bar",
            "1000000",
            "Start bar is above the limit of 1000000.",
        ),
        (
            ContractError::bar_count_limit(),
            "barCount",
            "bar-count",
            "10000",
            "Bar count is above the limit of 10000.",
        ),
        (
            ContractError::division_limit(0),
            "divisions[0]",
            "division",
            "1000000",
            "Divisions[0] is above the limit of 1000000.",
        ),
        (
            ContractError::division_limit(63),
            "divisions[63]",
            "division",
            "1000000",
            "Divisions[63] is above the limit of 1000000.",
        ),
    ];
    for (error, field, name, value, message) in cases {
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{name}");
        assert_eq!(error.field.as_deref(), Some(field));
        let limit = error.limit.as_ref().expect("a limit");
        assert_eq!((limit.name.as_str(), limit.value.as_str()), (name, value));
        assert_eq!(error.message, message);
        assert_eq!(error.rule, None);
        assert_eq!(error.suggestion, None);
    }
    // The values are the documented constants, not copies.
    assert_eq!(limits::SAMPLE_RATE.to_string(), "1000000");
    assert_eq!(limits::START_BAR.to_string(), "1000000");
    assert_eq!(limits::BAR_COUNT.to_string(), "10000");
    assert_eq!(limits::DIVISION.to_string(), "1000000");
}

#[test]
fn vocabulary_positions_limit_has_the_suggestion_and_no_field() {
    assert_eq!(
        encode_error(&ContractError::positions_limit()),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"positions","value":"200000"},"message":"This request would produce more than 200000 positions.","suggestion":"Use a narrower range, fewer subdivision rows or a coarser division."}"#
    );
    assert_eq!(limits::POSITIONS, 200_000);
}

#[test]
fn vocabulary_the_u1_texts_are_unchanged() {
    assert_eq!(
        ContractError::unrepresentable_value().message,
        "A required exact value is too large to represent."
    );
    assert_eq!(
        ContractError::tempo_whole_digits().message,
        "Tempo has more than 6 digits before the decimal point."
    );
    assert_eq!(
        ContractError::tempo_decimal_digits().message,
        "Tempo has more than 6 digits after the decimal point."
    );
    assert_eq!(
        ContractError::divisions_per_request().message,
        "The request lists more than 64 divisions."
    );
    assert_eq!(
        ContractError::engine_failure().message,
        "The engine failed. Try again."
    );
}

#[test]
fn vocabulary_not_yet_supported_stays_reserved_in_the_vocabulary() {
    // The code and its rule stay in the vocabulary (BR1.8, BR6.1); the engine
    // never returns them from U2, but the wire can still carry them.
    let error = ContractError::not_yet_supported();
    assert_eq!(error.code, ErrorCode::NotYetSupported);
    assert_eq!(error.code.as_str(), "not-yet-supported");
    assert_eq!(error.rule.as_deref(), Some("first-slice-subset"));
}

#[test]
fn vocabulary_the_supported_versions_are_exactly_0_1_to_0_8() {
    assert_eq!(
        SUPPORTED_VERSIONS.as_slice(),
        ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
    );
    let unsupported = ContractError::unsupported_version("99.0");
    assert_eq!(unsupported.version, "0.1");
    assert_eq!(unsupported.requested_version.as_deref(), Some("99.0"));
    assert_eq!(
        unsupported.supported_versions.as_deref(),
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
        unsupported.message,
        "Contract version 99.0 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8."
    );
    let malformed = ContractError::version_format("99");
    assert_eq!(malformed.version, "0.1");
    assert_eq!(malformed.requested_version.as_deref(), Some("99"));
    assert_eq!(malformed.rule.as_deref(), Some("version-format"));
}

#[test]
fn vocabulary_the_0_2_rules_and_limits_are_documented_and_constructible() {
    // `decimal-text` and `item-form` are rules of `invalid-field`; the three new
    // limits are `limit-exceeded`, with the values the summary's table gives.
    let decimal_text = ContractError::decimal_text("points[3].frame");
    assert_eq!(decimal_text.code, ErrorCode::InvalidField);
    assert_eq!(decimal_text.field.as_deref(), Some("points[3].frame"));
    assert_eq!(decimal_text.rule.as_deref(), Some("decimal-text"));
    let item_form = ContractError::item_form("points[3]");
    assert_eq!(item_form.rule.as_deref(), Some("item-form"));
    let text = summary();
    for needle in [
        "| `points-per-request` | 10,000 |",
        "| `bar-number` | 1,010,000 |",
        "| `sample-rates-per-request` | 8 |",
    ] {
        assert!(text.contains(needle), "the limits table lacks {needle:?}");
    }
    for (error, name, value) in [
        (
            ContractError::points_per_request(),
            "points-per-request",
            "10000",
        ),
        (
            ContractError::bar_number_limit("points[0].bar"),
            "bar-number",
            "1010000",
        ),
        (
            ContractError::sample_rates_per_request(),
            "sample-rates-per-request",
            "8",
        ),
    ] {
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{name}");
        let limit = error.limit.as_ref().expect("a limit");
        assert_eq!((limit.name.as_str(), limit.value.as_str()), (name, value));
    }
    assert_eq!(limits::POINTS_PER_REQUEST.to_string(), "10000");
    assert_eq!(limits::BAR_NUMBER.to_string(), "1010000");
    assert_eq!(limits::SAMPLE_RATES_PER_REQUEST.to_string(), "8");
    // The field paths of an item use the same label function as the others.
    for (path, message) in [
        (
            "points[0].bar",
            "Points[0] bar must be a whole number of 1 or more.",
        ),
        (
            "points[12].fraction.denominator",
            "Points[12] fraction denominator must be a whole number of 1 or more.",
        ),
        (
            "sampleRates[2]",
            "Sample rates[2] must be a whole number of 1 or more.",
        ),
    ] {
        assert_eq!(ContractError::positive_whole_number(path).message, message);
    }
}

#[test]
fn vocabulary_the_0_3_rule_limits_and_field_paths_are_documented_and_constructible() {
    // One new rule, `before-origin`, under `invalid-field`; no new limit name.
    let error = ContractError::before_origin("items[0].by");
    assert_eq!(error.code, ErrorCode::InvalidField);
    assert_eq!(error.field.as_deref(), Some("items[0].by"));
    assert_eq!(error.rule.as_deref(), Some("before-origin"));
    let text = summary();
    assert!(
        text.contains("| | `before-origin` |"),
        "the rule table lacks before-origin"
    );
    // `points-per-request` counts times and items; `bar-number` has three new paths.
    for needle in [
        "| `points-per-request` | 10,000 |",
        "| `bar-number` | 1,010,000 |",
    ] {
        let row = text
            .lines()
            .find(|line| line.starts_with(needle))
            .unwrap_or_else(|| panic!("the limits table lacks {needle:?}"));
        assert!(
            row.contains("from 0.3"),
            "the row does not mention 0.3: {row}"
        );
    }
    for (error, field, name) in [
        (
            ContractError::entries_per_request("times"),
            "times",
            "points-per-request",
        ),
        (
            ContractError::entries_per_request("items"),
            "items",
            "points-per-request",
        ),
        (
            ContractError::located_bar_limit("times[0]"),
            "times[0]",
            "bar-number",
        ),
        (
            ContractError::tick_bar_limit("times[0]"),
            "times[0]",
            "bar-number",
        ),
        (
            ContractError::offset_bar_limit("items[0].by"),
            "items[0].by",
            "bar-number",
        ),
    ] {
        assert_eq!(error.code, ErrorCode::LimitExceeded, "{field}");
        assert_eq!(error.field.as_deref(), Some(field));
        assert_eq!(
            error.limit.as_ref().map(|limit| limit.name.as_str()),
            Some(name)
        );
    }
    // The field paths of the summary's vocabulary list the new entries.
    let paths = text
        .split("**`limit.name` values:**")
        .nth(1)
        .expect("the field paths paragraph")
        .split("\n### ")
        .next()
        .expect("the paragraph");
    for path in [
        "times[0]",
        "times[0].frame",
        "times[0].remainder.numerator",
        "times[0].remainder.denominator",
        "times[0].seconds",
        "times[0].seconds.numerator",
        "times[0].seconds.denominator",
        "items[0]",
        "items[0].from.bar",
        "items[0].from.span",
        "items[0].from.fraction.numerator",
        "items[0].by",
        "items[0].by.amount.numerator",
        "items[0].by.amount.denominator",
        "items[0].by.unit",
    ] {
        assert!(
            paths.contains(&format!("`{path}`")),
            "the paths lack {path}"
        );
    }
    // Every new path produces a label in the contract's words.
    for (path, message) in [
        (
            "times[2].seconds.numerator",
            "Times[2] seconds numerator must be a whole number of 1 or more.",
        ),
        (
            "items[4].from.span",
            "Items[4] from span must be a whole number of 1 or more.",
        ),
        (
            "items[4].by.amount.denominator",
            "Items[4] amount denominator must be a whole number of 1 or more.",
        ),
    ] {
        assert_eq!(ContractError::positive_whole_number(path).message, message);
    }
}

#[test]
fn vocabulary_unexpected_argument_shows_the_invocation_and_names_no_argument() {
    let error = ContractError::unexpected_argument();
    assert_eq!(error.code, ErrorCode::MalformedRequest);
    assert_eq!(error.rule.as_deref(), Some("unexpected-argument"));
    assert_eq!(error.field, None);
    assert_eq!(error.limit, None);
    assert_eq!(error.version, "0.1");
    assert!(error.message.contains("timetravel < request.json"));
    assert_eq!(
        encode_error(&error),
        r#"{"kind":"error","version":"0.1","code":"malformed-request","rule":"unexpected-argument","message":"The tool takes no arguments. Send the request on standard input: timetravel < request.json"}"#
    );
}

/// Every rule name of the contract summary's vocabulary table.
fn documented_rules() -> BTreeSet<String> {
    let text = summary();
    let table = text
        .split("**`rule` names**")
        .nth(1)
        .expect("the rule names table")
        .split("**`limit.name` values:**")
        .next()
        .expect("the end of the table");
    table
        .lines()
        .filter_map(|line| {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            let rule = cells.get(2)?.strip_prefix('`')?.strip_suffix('`')?;
            Some(rule.to_owned())
        })
        .collect()
}

#[test]
fn vocabulary_every_documented_rule_can_be_produced_and_no_other_exists() {
    let mut produced: BTreeSet<String> = BTreeSet::new();
    let mut add = |error: ContractError| {
        produced.insert(error.rule.clone().expect("an error with a rule"));
    };
    add(ContractError::empty_input());
    add(ContractError::not_utf8());
    add(ContractError::not_json());
    add(ContractError::duplicate_key("version"));
    add(ContractError::not_an_object());
    add(ContractError::unexpected_argument());
    add(ContractError::required("tempo"));
    // wrong-type is built by the decoder only.
    add(decode_request(br#"{"version":1}"#).unwrap_err());
    add(ContractError::unknown_field("bogus"));
    add(ContractError::version_format("99"));
    add(ContractError::whole_number("sampleRate"));
    add(ContractError::positive_whole_number("barCount"));
    add(ContractError::tempo_text());
    add(ContractError::greater_than_zero());
    add(ContractError::allowed_value("tempo.note"));
    add(ContractError::allowed_range("meter.numerator"));
    add(ContractError::grouping_sum(4));
    add(ContractError::decimal_text("points[0].fraction.numerator"));
    add(ContractError::item_form("points[0]"));
    add(ContractError::before_origin("items[0].by"));
    // From 0.4: the contract crate defines `unit-mix` and its message; the
    // engine raises it (it needs the meter to tell equal spans from unequal).
    add(ContractError::unit_mix("cycleLengths[1].unit"));
    add(ContractError::unrepresentable_value());
    add(ContractError::not_yet_supported());
    add(ContractError::engine_failure());
    add(ContractError::wasm_start_failure());
    assert_eq!(produced, documented_rules());
}

// ---------------------------------------------------------------------------
// AC5.1.3 and AC5.1.4: the contract summary documents the meaning of a result
// and how versions may change
// ---------------------------------------------------------------------------

#[test]
fn documentation_the_summary_defines_what_a_position_and_a_range_mean() {
    let text = summary();
    // AC5.1.3: musical coordinates, sample addresses, range boundaries including
    // the exclusive end, and division membership.
    let section = text
        .split("### What each position and field means")
        .nth(1)
        .expect("the section 'What each position and field means'")
        .split("\n### ")
        .next()
        .expect("the section body");
    for needle in [
        "Positions are shared",
        "`divisions` lists every requested division that reaches it",
        "`firstFrame`",
        "`endFrameExclusive`",
        "[firstFrame, endFrameExclusive)",
        "Adjacent ranges meet with no gap and no overlap",
        "`frames`",
        "`remainder`",
        "`nearestFrame`",
        "Unavailable spans",
    ] {
        assert!(section.contains(needle), "the section lacks {needle:?}");
    }
    // The schema names the musical coordinate and the range.
    for needle in ["MusicalCoordinate:", "endFrameExclusive:", "FramePosition:"] {
        assert!(text.contains(needle), "the schema lacks {needle:?}");
    }
}

#[test]
fn documentation_the_summary_states_the_version_policy() {
    let text = summary();
    let section = text
        .split("### Versioning and breaking changes")
        .nth(1)
        .expect("the section 'Versioning and breaking changes'")
        .split("\n## ")
        .next()
        .expect("the section body");
    // AC5.1.4: before 1.0 a new version may break compatibility; from 1.0 a
    // breaking change needs a new major version.
    assert!(
        section.contains(
            "Until the owner declares `1.0`, a new version may break compatibility. From `1.0` a change that breaks callers needs a new major version."
        ),
        "the version policy sentence is missing"
    );
    assert!(section.contains("An unsupported version is refused with the supported set."));
}

fn schema(name: &str) -> String {
    let path = format!(
        "{}/../../docs/schema/{name}.schema.json",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

#[test]
fn documentation_the_0_8_schemas_name_the_pulse_operations_kinds_and_limit() {
    let request = schema("request-0.8");
    let outcome = schema("outcome-0.8");
    for text in [&request, &outcome] {
        serde_json::from_str::<serde_json::Value>(text).expect("a JSON document");
        assert!(text.contains("contract version 0.8"));
    }
    for needle in [
        r#""enum": ["grid", "resolve", "reexpress", "locate", "offset", "phase", "unphase", "coincidence", "window", "count", "pulses", "pulse-count"]"#,
        r#""PulsesRequest": {"#,
        r#""PulseCountRequest": {"#,
        r##"{ "$ref": "#/definitions/PulsesRequest" }"##,
        r##"{ "$ref": "#/definitions/PulseCountRequest" }"##,
        r#""operation": { "const": "pulses" }"#,
        r#""operation": { "const": "pulse-count" }"#,
        r#""cycleLength""#,
        r#""anchor""#,
        "limit pulses",
    ] {
        assert!(request.contains(needle), "request-0.8 lacks {needle:?}");
    }
    for needle in [
        r#""kind": { "const": "pulses-result" }"#,
        r#""kind": { "const": "pulse-count-result" }"#,
        r##"{ "$ref": "#/definitions/PulsesResult" }"##,
        r##"{ "$ref": "#/definitions/PulseCountResult" }"##,
        r#""PulsePosition": {"#,
        r#""cycle""#,
        r#""maxItems": 10000"#,
        r#""enum": ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]"#,
        "also pulses (value 10000",
    ] {
        assert!(outcome.contains(needle), "outcome-0.8 lacks {needle:?}");
    }
}

#[test]
fn vocabulary_the_pulses_limit_names_the_count_a_shorter_window_and_pulse_count() {
    let error = ContractError::pulses_limit("10001");
    assert_eq!(error.code, ErrorCode::LimitExceeded);
    assert_eq!(error.field, None);
    assert_eq!(error.version, "0.1");
    assert_eq!(
        encode_error(&error),
        r#"{"kind":"error","version":"0.1","code":"limit-exceeded","limit":{"name":"pulses","value":"10000"},"message":"This request would list 10001 pulses; at most 10000 are listed.","suggestion":"Use a shorter window or a longer cycle length, or ask pulse-count, which answers 10001."}"#
    );
}
