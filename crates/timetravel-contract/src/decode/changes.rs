//! The `changes` member of a contract 0.7 request (proposal 3.1), read by the
//! shared decoder.
//!
//! `changes` is optional. It is read after `sampleRate` and before the
//! operation's own fields, in this order: the type of the list, the count as
//! supplied (`changes-per-request`, before any entry is read), then each entry in
//! order. Inside an entry the order is: the entry is an object, its unknown
//! members, then `at` (an object with only `bar`; the bar is a whole number, then
//! 2 or more, then at most 1,010,000, then greater than the previous entry's),
//! `tempo`, `meter` and `beatGrouping`. Each of the last three is read in its
//! written form and then judged with the rules of the top-level member of the same
//! name, and a fault is reported at the entry's own path
//! (`changes[1].tempo.value`); the beat grouping adds up to **that entry's**
//! meter numerator.
//!
//! The engine owns the top-level value checks, and the contract cannot depend on
//! it, so the written-form rules of a tempo, meter and beat grouping are applied
//! here as well (`check_tempo`, `check_meter`, `check_grouping`). They are the
//! same rules, in the same order, with the same constructors for the errors; a
//! fault in the request's own top-level definition is still reported first
//! (`check_top_level`), because it is the one the engine reports first.

use crate::error::ContractError;
use crate::limits;
use crate::number::WholeNumber;
use crate::request::{Meter, Operation, Tempo, TimelineChange};
use crate::version::TempoForms;

use super::{
    METER_FIELDS, Members, Node, TEMPO_FIELDS, list, member, object, read_beat_grouping,
    read_meter, read_tempo, reject_unknown, required, whole_number,
};

const CHANGE_FIELDS: [&str; 4] = ["at", "tempo", "meter", "beatGrouping"];
const AT_FIELDS: [&str; 1] = ["bar"];
/// The counted notes a tempo may name.
const NOTES: [&str; 6] = [
    "whole",
    "half",
    "quarter",
    "eighth",
    "sixteenth",
    "thirty-second",
];
/// The first bar a change may start at: bar 1 is covered by the request's own
/// definition.
const FIRST_CHANGE_BAR: u64 = 2;
/// The largest meter numerator.
const MAX_METER_NUMERATOR: u64 = 32;

/// Reads `changes` from the root members: an empty list when the member is
/// absent or `[]`. The caller has already checked that the version defines it.
pub(super) fn read_changes(
    root: &Members,
    operation: Operation,
    forms: TempoForms,
) -> Result<Vec<TimelineChange>, ContractError> {
    let Some(node) = member(root, "changes") else {
        return Ok(Vec::new());
    };
    let entries = list(node, "changes")?;
    if entries.len() > limits::CHANGES_PER_REQUEST {
        return Err(ContractError::changes_per_request());
    }
    let mut changes = Vec::with_capacity(entries.len());
    let mut previous_bar = None;
    for (index, entry) in entries.iter().enumerate() {
        let (change, bar) = read_change(entry, index, previous_bar, operation, forms)?;
        previous_bar = Some(bar);
        changes.push(change);
    }
    Ok(changes)
}

/// The judgement of the request's own tempo, meter, beat grouping and sample rate
/// in the order of the engine's checks, for a request whose `changes` has a fault.
pub(super) fn check_top_level(
    tempo: &Tempo,
    meter: &Meter,
    beat_grouping: &[WholeNumber],
    sample_rate: &WholeNumber,
    forms: TempoForms,
) -> Result<(), ContractError> {
    check_tempo("", tempo, forms)?;
    let numerator = check_meter("", meter)?;
    check_grouping("", beat_grouping, numerator)?;
    check_sample_rate(sample_rate)
}

fn read_change(
    entry: &Node,
    index: usize,
    previous_bar: Option<u64>,
    operation: Operation,
    forms: TempoForms,
) -> Result<(TimelineChange, u64), ContractError> {
    let path = format!("changes[{index}]");
    let prefix = format!("{path}.");
    let fields = object(entry, &path)?;
    reject_unknown(fields, &CHANGE_FIELDS, &prefix, operation)?;

    let bar = read_bar(fields, &prefix, previous_bar, operation)?;

    if let Node::Object(tempo_fields) = required(fields, "tempo", &format!("{prefix}tempo"))? {
        reject_unknown(
            tempo_fields,
            &TEMPO_FIELDS,
            &format!("{prefix}tempo."),
            operation,
        )?;
    }
    let tempo = read_tempo(fields, &prefix)?;
    check_tempo(&prefix, &tempo, forms)?;

    if let Node::Object(meter_fields) = required(fields, "meter", &format!("{prefix}meter"))? {
        reject_unknown(
            meter_fields,
            &METER_FIELDS,
            &format!("{prefix}meter."),
            operation,
        )?;
    }
    let meter = read_meter(fields, &prefix)?;
    let numerator = check_meter(&prefix, &meter)?;

    let beat_grouping = read_beat_grouping(fields, &prefix)?;
    check_grouping(&prefix, &beat_grouping, numerator)?;

    Ok((
        TimelineChange {
            bar: WholeNumber::from(bar),
            tempo,
            meter,
            beat_grouping,
        },
        bar,
    ))
}

/// `at.bar`: a whole number from 2 to 1,010,000, greater than the previous
/// entry's.
fn read_bar(
    fields: &Members,
    prefix: &str,
    previous_bar: Option<u64>,
    operation: Operation,
) -> Result<u64, ContractError> {
    let at_path = format!("{prefix}at");
    let at_node = required(fields, "at", &at_path)?;
    if let Node::Object(at_fields) = at_node {
        reject_unknown(at_fields, &AT_FIELDS, &format!("{at_path}."), operation)?;
    }
    let at = object(at_node, &at_path)?;
    let bar_path = format!("{at_path}.bar");
    let bar = whole_number(required(at, "bar", &bar_path)?, &bar_path)?;
    let value = match bar.to_u64() {
        Some(value) => value,
        None if bar.is_negative() => return Err(ContractError::change_bar_range(&bar_path)),
        None => return Err(ContractError::bar_number_limit(&bar_path)),
    };
    if value < FIRST_CHANGE_BAR {
        return Err(ContractError::change_bar_range(&bar_path));
    }
    if value > limits::BAR_NUMBER {
        return Err(ContractError::bar_number_limit(&bar_path));
    }
    if previous_bar.is_some_and(|previous| value <= previous) {
        return Err(ContractError::change_order(&bar_path));
    }
    Ok(value)
}

/// The error built for the top-level member `path`, reported at `prefix` + `path`
/// (the same error at the top level, where the prefix is empty).
fn repath(prefix: &str, path: &str, error: ContractError) -> ContractError {
    if prefix.is_empty() {
        error
    } else {
        error.at_field(&format!("{prefix}{path}"))
    }
}

fn all_digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_zero(digits: &str) -> bool {
    digits.bytes().all(|byte| byte == b'0')
}

/// The written form of a tempo text, counted as supplied: the text, the digit
/// limits, then zero. A text with a slash is a ratio only when `forms` reads one.
fn check_tempo_text(text: &str, forms: TempoForms) -> Result<(), ContractError> {
    if forms == TempoForms::DecimalOrRatio && text.contains('/') {
        let Some((numerator, denominator)) = text
            .split_once('/')
            .filter(|(numerator, denominator)| all_digits(numerator) && all_digits(denominator))
        else {
            return Err(ContractError::tempo_ratio_text());
        };
        if numerator.len() > limits::TEMPO_NUMERATOR_DIGITS {
            return Err(ContractError::tempo_numerator_digits());
        }
        if denominator.len() > limits::TEMPO_DENOMINATOR_DIGITS {
            return Err(ContractError::tempo_denominator_digits());
        }
        if is_zero(denominator) {
            return Err(ContractError::tempo_ratio_denominator());
        }
        if is_zero(numerator) {
            return Err(ContractError::greater_than_zero());
        }
        return Ok(());
    }
    let (whole, decimals) = match text.split_once('.') {
        Some((whole, decimals)) if all_digits(whole) && all_digits(decimals) => (whole, decimals),
        None if all_digits(text) => (text, ""),
        _ => return Err(ContractError::tempo_text()),
    };
    if whole.len() > limits::TEMPO_WHOLE_DIGITS {
        return Err(ContractError::tempo_whole_digits());
    }
    if decimals.len() > limits::TEMPO_DECIMAL_DIGITS {
        return Err(ContractError::tempo_decimal_digits());
    }
    if is_zero(whole) && is_zero(decimals) {
        return Err(ContractError::greater_than_zero());
    }
    Ok(())
}

fn check_tempo(prefix: &str, tempo: &Tempo, forms: TempoForms) -> Result<(), ContractError> {
    check_tempo_text(&tempo.value, forms).map_err(|error| repath(prefix, "tempo.value", error))?;
    if !NOTES.contains(&tempo.note.as_str()) {
        return Err(repath(
            prefix,
            "tempo.note",
            ContractError::allowed_value("tempo.note"),
        ));
    }
    Ok(())
}

/// The numerator (1 to 32), then the denominator (a note value). Returns the
/// numerator, which the beat grouping adds up to.
fn check_meter(prefix: &str, meter: &Meter) -> Result<u32, ContractError> {
    let numerator = meter
        .numerator
        .to_u64()
        .filter(|number| (1..=MAX_METER_NUMERATOR).contains(number))
        .and_then(|number| u32::try_from(number).ok())
        .ok_or_else(|| {
            repath(
                prefix,
                "meter.numerator",
                ContractError::allowed_range("meter.numerator"),
            )
        })?;
    meter
        .denominator
        .to_u64()
        .filter(|number| matches!(number, 1 | 2 | 4 | 8 | 16 | 32))
        .ok_or_else(|| {
            repath(
                prefix,
                "meter.denominator",
                ContractError::allowed_value("meter.denominator"),
            )
        })?;
    Ok(numerator)
}

/// Every entry is 1 or more (at its own place), then the entries add up to the
/// numerator. A running sum is never added past the numerator, so an entry of any
/// size is compared and never added.
fn check_grouping(
    prefix: &str,
    grouping: &[WholeNumber],
    numerator: u32,
) -> Result<(), ContractError> {
    for (index, entry) in grouping.iter().enumerate() {
        if entry.is_negative() || entry.digits() == "0" {
            let path = format!("beatGrouping[{index}]");
            return Err(repath(
                prefix,
                &path,
                ContractError::positive_whole_number(&path),
            ));
        }
    }
    let failed = || {
        repath(
            prefix,
            "beatGrouping",
            ContractError::grouping_sum(u64::from(numerator)),
        )
    };
    let mut running = 0_u32;
    for entry in grouping {
        let value = entry
            .to_u64()
            .and_then(|number| u32::try_from(number).ok())
            .filter(|number| *number <= numerator)
            .ok_or_else(failed)?;
        running = running
            .checked_add(value)
            .filter(|sum| *sum <= numerator)
            .ok_or_else(failed)?;
    }
    if grouping.is_empty() || running != numerator {
        return Err(failed());
    }
    Ok(())
}

fn check_sample_rate(rate: &WholeNumber) -> Result<(), ContractError> {
    if rate.is_negative() || rate.digits() == "0" {
        return Err(ContractError::positive_whole_number("sampleRate"));
    }
    match rate.to_u64() {
        Some(value) if value <= limits::SAMPLE_RATE => Ok(()),
        _ => Err(ContractError::sample_rate_limit()),
    }
}
