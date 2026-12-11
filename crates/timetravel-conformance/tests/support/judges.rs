//! The judgments of the corpus tests, as functions of a set of validators, so that the same
//! judgment can be run on the committed schemas (the corpus tests) and on a deliberately
//! weakened copy (`tests/sensitivity.rs`), which must make it find something.
//!
//! Every expectation comes from the library and the version table, never from a validator.
//! A rule a schema cannot express (`docs/wire-reference.md`, "What the schemas cannot
//! express") is a counted gap, not a finding.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use timetravel_contract::decode_answer;

use super::{
    Accepted, Answered, Doc, Findings, MINORS, Refusal, Validators, brief, decode_value,
    library_accepts_value, library_verdict, load_schema, needed_version, node_pointers,
    object_pointers, operation_of, outcome_schema_name, request_schema_name, version_text,
    with_version,
};

/// The rules `docs/wire-reference.md` lists under "What the schemas cannot express": a refusal
/// with one of these codes or rules may be accepted by the schema.
pub fn is_documented_gap(refusal: &Refusal) -> bool {
    matches!(
        refusal.code.as_str(),
        "limit-exceeded"
            | "unrepresentable-value"
            | "unsupported-version"
            | "malformed-request"
            | "not-yet-supported"
            | "internal-failure"
    ) || matches!(
        refusal.rule.as_deref(),
        Some(
            "whole-number"
                | "greater-than-zero"
                | "grouping-sum"
                | "allowed-range"
                | "positive-whole-number"
                | "before-origin"
                | "change-order"
                | "unit-mix"
                | "tempo-ratio-denominator"
        )
    )
}

/// Refusals of a kind a schema can express (a missing member, a wrong type, an unknown member,
/// a bad spelling, a value outside an enumeration) must be refused by the schema.
pub fn is_expressible(refusal: &Refusal) -> bool {
    matches!(
        refusal.rule.as_deref(),
        Some(
            "required"
                | "wrong-type"
                | "unknown-field"
                | "tempo-text"
                | "tempo-ratio-text"
                | "decimal-text"
                | "version-format"
                | "allowed-value"
                | "item-form"
        )
    )
}

/// A pointer with its array indices replaced by `*`: the position of a node in the schema's
/// terms, not in one document's.
fn signature(pointer: &str) -> String {
    pointer
        .split('/')
        .map(|part| {
            if !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()) {
                "*"
            } else {
                part
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

/// The request documents of a version's mutations, chosen by coverage and not by chance: the
/// library-answered, quick requests that need no more than that version, taken in corpus order,
/// each kept if it shows a position (per operation) no earlier one showed. Every member the corpus
/// holds for an operation at that version is therefore in some chosen document.
pub fn coverage_sample(accepted: &[Accepted<'_>], minor: u32) -> Vec<Value> {
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut chosen = Vec::new();
    for item in accepted
        .iter()
        .filter(|item| !item.heavy && needed_version(item.value) <= minor)
    {
        let operation = operation_of(item.value);
        let mut fresh = false;
        for pointer in node_pointers(item.value) {
            if covered.insert(format!("{operation}:{}", signature(&pointer))) {
                fresh = true;
            }
        }
        if fresh {
            chosen.push(with_version(item.value, minor));
        }
    }
    chosen
}

// ---------------------------------------------------------------------------------------
// Structural mutations: wrong type, missing member, unknown member
// ---------------------------------------------------------------------------------------

/// (mutants, refused by the decoder, still answered, shape-valid but refused by a value rule)
pub type StructuralTotals = BTreeMap<&'static str, (usize, usize, usize, usize)>;

/// Every node of each sampled request is given a wrong type and removed in turn, and every object
/// gets an unknown member. A mutant the decoder refuses must be refused by the schema. A mutant
/// the decoder accepts and the library answers (a missing optional member) must be accepted. An
/// unknown member must be refused by the decoder too, because every request object is closed.
pub fn structural(
    validators: &Validators,
    accepted: &[Accepted<'_>],
    minors: &[u32],
) -> (Findings, StructuralTotals) {
    let mut defects = Findings::default();
    let mut totals = StructuralTotals::new();
    for &minor in minors {
        for base in coverage_sample(accepted, minor) {
            let mut mutants: Vec<(&'static str, Value)> = Vec::new();
            for pointer in node_pointers(&base) {
                mutants.push(("wrong-type", super::mutate_wrong_type(&base, &pointer)));
                if let Some(removed) = super::mutate_remove_member(&base, &pointer) {
                    mutants.push(("missing", removed));
                }
            }
            for pointer in object_pointers(&base) {
                if let Some(extra) = super::mutate_add_unknown_member(&base, &pointer) {
                    mutants.push(("unknown", extra));
                }
            }
            for (kind, mutant) in mutants {
                let schema_accepts = validators.request(minor).is_valid(&mutant);
                let entry = totals.entry(kind).or_default();
                entry.0 += 1;
                let problem = match decode_value(&mutant) {
                    Err(_) => {
                        entry.1 += 1;
                        schema_accepts.then_some("the schema accepts what the decoder refuses")
                    }
                    Ok(()) if kind == "unknown" => Some("the decoder accepts an unknown member"),
                    Ok(()) if library_accepts_value(&mutant) => {
                        entry.2 += 1;
                        (!schema_accepts).then_some("the schema refuses what the library answers")
                    }
                    Ok(()) => {
                        entry.3 += 1;
                        None
                    }
                };
                if let Some(problem) = problem {
                    defects.push(format!(
                        "{kind} at {}: {problem}: {}",
                        version_text(minor),
                        brief(&mutant.to_string())
                    ));
                }
            }
        }
    }
    (defects, totals)
}

// ---------------------------------------------------------------------------------------
// Value substitutions: an unlisted enumerated value, a bad spelling, a value just outside a bound
// ---------------------------------------------------------------------------------------

/// Words near the enumerations of the contract that are in none of them (a finer note, a
/// rounding that is not offered, other spellings of an assignment or a unit).
const NEAR_MISSES: [&str; 22] = [
    "sixty-fourth",
    "sixty-fourth-note",
    "hundred-twenty-eighth",
    "floor",
    "ceil",
    "ceiling",
    "round",
    "down",
    "up",
    "nearest-tick",
    "Time",
    "Nearest-Frame",
    "NEAREST-FRAME",
    "quarter ",
    "beats",
    "ticks",
    "minutes",
    "pulse",
    "pulse-train",
    "frobnicate",
    "",
    "zz-unlisted",
];

/// Spellings of a number the contract refuses (and a schema's pattern can refuse).
const BAD_SPELLINGS: [&str; 15] = [
    "", "01", "-0", "+1", "1.0", " 1", "1 ", "0x1", "1e1", "-", "--1", "1_0", "\u{661}", "\u{663}",
    "1,5",
];

/// Integers just outside, and on, the bounds the schemas state (and the contract's own).
const BOUND_INTS: [i64; 18] = [
    -1000, -999, -998, -2, -1, 0, 1, 2, 31, 32, 33, 64, 65, 255, 256, 257, 1000, 1001,
];

/// Every string an `enum` or `const` of any of the committed schemas lists, plus the near
/// misses: the unlisted values tried at an enumerated position (the position itself rejects the
/// ones it lists). Read from the files on disk, never from a weakened copy.
fn string_pool() -> Vec<String> {
    fn collect(value: &Value, out: &mut BTreeSet<String>) {
        match value {
            Value::Object(members) => {
                for (key, child) in members {
                    if key == "enum" || key == "const" {
                        match child {
                            Value::Array(items) => out
                                .extend(items.iter().filter_map(Value::as_str).map(str::to_owned)),
                            Value::String(text) => {
                                out.insert(text.clone());
                            }
                            _ => {}
                        }
                    } else {
                        collect(child, out);
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|item| collect(item, out)),
            _ => {}
        }
    }
    let mut pool: BTreeSet<String> = NEAR_MISSES.iter().map(|word| (*word).to_owned()).collect();
    for minor in MINORS {
        collect(&load_schema(&request_schema_name(minor)), &mut pool);
        collect(&load_schema(&outcome_schema_name(minor)), &mut pool);
    }
    pool.into_iter().collect()
}

/// The integers tried at a numerically enumerated position: 0 to 70 and the round numbers above.
fn int_pool() -> Vec<i64> {
    let mut pool: Vec<i64> = (-8..=70).collect();
    pool.extend([99, 100, 127, 128, 255, 256, 257, 1000, 1001]);
    pool
}

/// What a substitution run counted.
#[derive(Default)]
pub struct SubstitutionStats {
    /// kind -> (mutants, refused by the library)
    pub kinds: BTreeMap<&'static str, (usize, usize)>,
    /// accepted by the schema, refused by the library, in a documented gap: key -> count
    pub gaps: BTreeMap<String, usize>,
    /// the enumerated positions found by probing the library, as `schema position`
    pub enum_positions: BTreeSet<String>,
}

/// Whether a refusal the schema accepts is one the schemas are documented not to express, for a
/// substituted value `candidate` at `field`. An integer below a stated minimum or above a stated
/// maximum is expressible; the one documented exception among the bound rules is a coordinate's
/// `span` above the number of beat spans.
fn is_gap_for(refusal: &Refusal, candidate: &Value) -> bool {
    if is_expressible(refusal) {
        return false;
    }
    match refusal.rule.as_deref() {
        Some("allowed-range" | "positive-whole-number") => {
            // `points[0].coordinate.span` -> `points.coordinate.span`
            let mut field = String::new();
            let mut inside = false;
            for ch in refusal.field.clone().unwrap_or_default().chars() {
                match ch {
                    '[' => inside = true,
                    ']' => inside = false,
                    _ if !inside => field.push(ch),
                    _ => {}
                }
            }
            field.ends_with(".span") && candidate.as_i64().is_some_and(|n| n >= 1)
        }
        _ => is_documented_gap(refusal),
    }
}

/// Replaces, in each sampled request, a value by one the library refuses, and requires the schema
/// to refuse it too wherever the schema can say so:
///
/// * an **enumerated position** (found by asking the library: a replacement it refuses as
///   `allowed-value`) gets every string or integer of the pool that the position does not list;
/// * every **other string** gets the spellings the contract refuses;
/// * every **integer** gets the values just outside and on the bounds;
/// * every **array** is emptied.
///
/// A refused mutant the schema accepts is a finding unless it is a documented gap (counted).
pub fn substitutions(
    validators: &Validators,
    accepted: &[Accepted<'_>],
    minors: &[u32],
) -> (Findings, SubstitutionStats) {
    let strings = string_pool();
    let ints = int_pool();
    let mut findings = Findings::default();
    let mut stats = SubstitutionStats::default();
    let mut done: BTreeSet<String> = BTreeSet::new();
    for &minor in minors {
        let schema = validators.request(minor);
        for base in coverage_sample(accepted, minor) {
            let check = |findings: &mut Findings,
                         stats: &mut SubstitutionStats,
                         kind: &'static str,
                         pointer: &str,
                         mutant: Value| {
                let entry = stats.kinds.entry(kind).or_default();
                entry.0 += 1;
                let accepts = schema.is_valid(&mutant);
                match library_verdict(mutant.to_string().as_bytes()) {
                    Ok(()) if !accepts => findings.push(format!(
                        "{kind} at {} {pointer}: the schema refuses what the library answers: {}",
                        version_text(minor),
                        brief(&mutant.to_string())
                    )),
                    Ok(()) => {}
                    Err(_) if !accepts => entry.1 += 1,
                    Err(refusal) => {
                        entry.1 += 1;
                        let candidate = mutant.pointer(pointer).cloned().unwrap_or(Value::Null);
                        if is_gap_for(&refusal, &candidate) {
                            *stats
                                .gaps
                                .entry(format!("{kind}: {}", refusal.describe()))
                                .or_default() += 1;
                        } else {
                            findings.push(format!(
                                "{kind} at {} {pointer}: the schema accepts what the library refuses ({}): {}",
                                version_text(minor),
                                refusal.describe(),
                                brief(&mutant.to_string())
                            ));
                        }
                    }
                }
            };
            let set = |pointer: &str, value: Value| {
                let mut mutant = base.clone();
                *mutant.pointer_mut(pointer).expect("a node") = value;
                mutant
            };
            let refused_as_enum = |mutant: &Value| {
                matches!(library_verdict(mutant.to_string().as_bytes()),
                    Err(refusal) if refusal.rule.as_deref() == Some("allowed-value"))
            };
            for pointer in node_pointers(&base) {
                // Each position (per version and operation) is substituted once, in the first
                // sampled document that shows it: the sample covers every position, and the
                // same position in another document would repeat the same substitutions.
                let position = format!("{minor}|{}|{}", operation_of(&base), signature(&pointer));
                if !done.insert(position) {
                    continue;
                }
                match base.pointer(&pointer).expect("a node") {
                    Value::String(current) => {
                        if refused_as_enum(&set(&pointer, json!("zz-unlisted"))) {
                            stats
                                .enum_positions
                                .insert(format!("{minor}:{}", signature(&pointer)));
                            for word in strings.iter().filter(|word| *word != current) {
                                let mutant = set(&pointer, json!(word));
                                check(&mut findings, &mut stats, "unlisted-enum", &pointer, mutant);
                            }
                        } else {
                            for spelling in BAD_SPELLINGS {
                                if spelling != current {
                                    let mutant = set(&pointer, json!(spelling));
                                    check(
                                        &mut findings,
                                        &mut stats,
                                        "bad-spelling",
                                        &pointer,
                                        mutant,
                                    );
                                }
                            }
                        }
                    }
                    Value::Number(number) if number.is_i64() => {
                        let current = number.as_i64().expect("an integer");
                        if refused_as_enum(&set(&pointer, json!(3))) {
                            stats
                                .enum_positions
                                .insert(format!("{minor}:{}", signature(&pointer)));
                            for candidate in ints.iter().filter(|n| **n != current) {
                                let mutant = set(&pointer, json!(candidate));
                                check(&mut findings, &mut stats, "unlisted-enum", &pointer, mutant);
                            }
                        }
                        for candidate in BOUND_INTS.iter().filter(|n| **n != current) {
                            let mutant = set(&pointer, json!(candidate));
                            check(&mut findings, &mut stats, "bound", &pointer, mutant);
                        }
                    }
                    Value::Array(_) => {
                        let mutant = set(&pointer, json!([]));
                        check(&mut findings, &mut stats, "array-empty", &pointer, mutant);
                    }
                    _ => {}
                }
            }
        }
    }
    (findings, stats)
}

// ---------------------------------------------------------------------------------------
// The whole corpus, refused documents included, replayed at the versions
// ---------------------------------------------------------------------------------------

/// What the replay counted.
#[derive(Default)]
pub struct ReplayStats {
    pub agreed: usize,
    pub below_document: usize,
    pub other_version: usize,
    pub gaps: BTreeMap<String, usize>,
}

/// Each document is judged as written by the schema of the version it names and, replayed with
/// each other version in `minors`, by that version's schema. A request the library answers must
/// validate; a refusal a schema can express must be refused; the rest is the census of gaps. A
/// document whose answer is heavy (see `Accepted::heavy`) is replayed at its own version only.
pub fn replayed_refusals(
    validators: &Validators,
    corpus: &[Doc],
    accepted: &[Accepted<'_>],
    minors: &[u32],
) -> (Findings, ReplayStats) {
    let heavy: BTreeSet<&str> = accepted
        .iter()
        .filter(|item| item.heavy)
        .map(|item| item.doc.source.as_str())
        .collect();
    let mut defects = Findings::default();
    let mut stats = ReplayStats::default();
    for doc in corpus {
        let (Some(value), Some(native)) = (&doc.value, doc.version()) else {
            stats.below_document += 1;
            continue;
        };
        if !MINORS.contains(&native) || !value.is_object() {
            stats.other_version += 1;
            continue;
        }
        for &minor in minors {
            let replay = with_version(value, minor);
            let verdict = if minor == native {
                library_verdict(&doc.bytes)
            } else if heavy.contains(doc.source.as_str()) {
                continue;
            } else {
                library_verdict(replay.to_string().as_bytes())
            };
            let judged = if minor == native { value } else { &replay };
            let schema_accepts = validators.request(minor).is_valid(judged);
            match verdict {
                Ok(()) if !schema_accepts => defects.push(format!(
                    "{} at {}: {} refuses what the library answers",
                    doc.source,
                    version_text(minor),
                    request_schema_name(minor)
                )),
                Ok(()) => stats.agreed += 1,
                Err(_) if !schema_accepts => stats.agreed += 1,
                Err(refusal) => {
                    let key = format!("{} @{}", refusal.describe(), version_text(minor));
                    if is_expressible(&refusal) {
                        defects.push(format!(
                            "{}: {} accepts a refusal it can express ({key})",
                            doc.source,
                            request_schema_name(minor)
                        ));
                    } else if !is_documented_gap(&refusal) {
                        defects.push(format!(
                            "{}: {} accepts a refusal that is not a documented gap ({key})",
                            doc.source,
                            request_schema_name(minor)
                        ));
                    }
                    *stats.gaps.entry(refusal.describe()).or_default() += 1;
                }
            }
        }
    }
    (defects, stats)
}

// ---------------------------------------------------------------------------------------
// Answers
// ---------------------------------------------------------------------------------------

/// (mutants, refused by the oracle) per kind of mutation.
pub type AnswerTotals = BTreeMap<&'static str, (usize, usize)>;

/// Two small answers of each (kind, version) pair the corpus holds, chosen by the seeded
/// generator, have their first 60 nodes given a wrong type and removed in turn. The contract
/// crate's own reader is the oracle: a mutant it refuses must be refused by the schema; one it
/// accepts (an optional member removed) is counted, because the reader is lenient by design.
/// Added rows: a three-entry `frames` (the contract allows one or two), an error `code`
/// outside the list and a `kind` that names no outcome. The outcome schemas are open (callers
/// ignore unknown members) and type `rule` and `limit.name` only as strings, so no
/// enumeration of those exists for the library to refuse; an unknown member is not a mutation
/// here.
pub fn answer_mutations(
    validators: &Validators,
    answers: &[Answered],
    minors: &[u32],
) -> (Findings, AnswerTotals) {
    let mut defects = Findings::default();
    let mut totals = AnswerTotals::new();
    let mut rng = super::Lcg::new(0x0DD5_0002);
    let mut by_kind: BTreeMap<(&str, u32), Vec<&Answered>> = BTreeMap::new();
    for answer in answers
        .iter()
        .filter(|answer| answer.bytes <= 20_000 && minors.contains(&answer.version))
    {
        by_kind
            .entry((answer.kind.as_str(), answer.version))
            .or_default()
            .push(answer);
    }
    for group in by_kind.values() {
        let mut pool = group.clone();
        for _ in 0..2.min(pool.len()) {
            let answer = pool.swap_remove(rng.below(pool.len()));
            let schema = validators.outcome(answer.version);
            for pointer in node_pointers(&answer.value).iter().take(60) {
                let wrong = super::mutate_wrong_type(&answer.value, pointer);
                let missing = super::mutate_remove_member(&answer.value, pointer);
                for (kind, mutant) in [("wrong-type", Some(wrong)), ("missing", missing)] {
                    let Some(mutant) = mutant else { continue };
                    let entry = totals.entry(kind).or_default();
                    entry.0 += 1;
                    if decode_answer(&mutant.to_string()).is_err() {
                        entry.1 += 1;
                        if schema.is_valid(&mutant) {
                            defects.push(format!(
                                "{kind} of {} at {}: the reader refuses it and the schema accepts {}",
                                answer.source,
                                version_text(answer.version),
                                brief(&mutant.to_string())
                            ));
                        }
                    }
                }
            }
            let mut rows: Vec<(&'static str, Value)> = Vec::new();
            if let Some(frames) = answer
                .value
                .pointer("/positions/0/frames")
                .and_then(Value::as_array)
            {
                let mut mutant = answer.value.clone();
                let mut three = frames.clone();
                three.resize(3, json!("1"));
                *mutant.pointer_mut("/positions/0/frames").expect("present") = Value::Array(three);
                rows.push(("three frames", mutant));
            }
            let mut bad_kind = answer.value.clone();
            bad_kind["kind"] = json!("not-an-outcome");
            rows.push(("kind names no outcome", bad_kind));
            if answer.kind == "error" {
                let mut bad_code = answer.value.clone();
                bad_code["code"] = json!("not-a-code");
                rows.push(("error code outside the list", bad_code));
            }
            for (name, mutant) in rows {
                let entry = totals.entry(name).or_default();
                entry.0 += 1;
                entry.1 += 1;
                if schema.is_valid(&mutant) {
                    defects.push(format!(
                        "{name} of {} at {}: the schema accepts {}",
                        answer.source,
                        version_text(answer.version),
                        brief(&mutant.to_string())
                    ));
                }
            }
        }
    }
    (defects, totals)
}
