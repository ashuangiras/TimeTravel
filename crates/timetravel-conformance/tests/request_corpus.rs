//! Every committed request schema against version-specific positive and negative corpora,
//! generated at run time.
//!
//! The documents come from the committed fixtures (read, never written) and from pulse
//! cases built here. The expectation for each document comes from the library (the
//! decoder, then the engine's value rules) and the version table in `support`, never from
//! the schema under test:
//!
//! * a request the library answers must validate (a schema stricter than the library is a
//!   defect);
//! * a request that uses something a version does not have (an operation, `changes`, a
//!   ratio tempo, a position before bar 1) must be refused by that version's schema;
//! * a seeded structural mutation (a wrong type, a missing member, an unknown member, a value
//!   beyond a limit the schema states) the library refuses must be refused by the schema;
//! * a rule the schemas cannot express (`docs/wire-reference.md`, "What the schemas cannot
//!   express") is counted and printed, never asserted.

mod support;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use support::judges;
use support::{
    Accepted, Findings, Lcg, MINORS, Validators, accepted_requests, brief, features,
    library_accepts_value, library_verdict, needed_version, operation_of, request_corpus,
    request_schema_name, sample_per_operation, version_text, with_version,
};

/// The base documents of a version's limit rows: library-accepted requests that need no more
/// than that version and are quick to answer, named by it, a fixed number per operation.
fn bases_for(
    accepted: &[Accepted<'_>],
    minor: u32,
    per_operation: usize,
    rng: &mut Lcg,
) -> Vec<Value> {
    sample_per_operation(
        accepted,
        |item| !item.heavy && needed_version(item.value) <= minor,
        per_operation,
        rng,
    )
    .into_iter()
    .map(|value| with_version(value, minor))
    .collect()
}

/// The corpus is not vacuous: it is large, every one of the twelve operations is in it as a
/// request the library answers, and so is each feature the table gates.
#[test]
fn the_corpus_holds_answered_requests_of_every_operation_and_every_gated_feature() {
    let corpus = request_corpus();
    let accepted = accepted_requests(&corpus);
    let heavy = accepted.iter().filter(|item| item.heavy).count();
    println!(
        "request corpus: {} documents, {} answered by the library ({heavy} heavy)",
        corpus.len(),
        accepted.len()
    );
    assert!(corpus.len() >= 2_500, "the corpus shrank: {}", corpus.len());
    assert!(
        accepted.len() >= 1_800,
        "few answered requests: {}",
        accepted.len()
    );

    let mut operations: BTreeMap<String, usize> = BTreeMap::new();
    let mut gated: BTreeMap<String, usize> = BTreeMap::new();
    for item in &accepted {
        *operations.entry(operation_of(item.value)).or_default() += 1;
        for (feature, _) in features(item.value) {
            *gated.entry(feature).or_default() += 1;
        }
    }
    println!("answered by operation: {operations:?}");
    println!("answered by gated feature: {gated:?}");
    for (name, _) in support::OPERATION_INTRO {
        assert!(operations.contains_key(name), "no answered {name} request");
    }
    for feature in [
        "changes",
        "ratio-tempo",
        "signed-position",
        "operation-member",
    ] {
        assert!(
            gated.contains_key(feature),
            "no answered request uses {feature}"
        );
    }
    for pulse in ["pulses", "pulse-count"] {
        assert!(
            operations.get(pulse).copied().unwrap_or(0) >= 20,
            "too few built {pulse} cases are answered: {operations:?}"
        );
    }
}

/// Positive corpus: every request the library answers validates against the schema of the
/// version it names and of every later version (replayed with that version, as the earlier
/// one-off checks did), and against an earlier version's schema whenever the library still
/// answers it there. A request the library answers and a schema refuses is a schema
/// stricter than the library.
#[test]
fn every_request_the_library_answers_validates_against_the_schema_of_that_version() {
    let validators = Validators::load();
    let corpus = request_corpus();
    let accepted = accepted_requests(&corpus);
    let mut defects = Findings::default();
    let mut checked: BTreeMap<u32, usize> = BTreeMap::new();
    for item in &accepted {
        for minor in MINORS {
            if item.heavy && minor != item.native {
                continue;
            }
            let replay = with_version(item.value, minor);
            if !library_accepts_value(&replay) {
                continue;
            }
            *checked.entry(minor).or_default() += 1;
            if !validators.request(minor).is_valid(&replay) {
                defects.push(format!(
                    "{} at {}: {} refuses what the library answers: {}",
                    item.doc.source,
                    version_text(minor),
                    request_schema_name(minor),
                    brief(&replay.to_string())
                ));
            }
        }
    }
    println!("positive validations per version: {checked:?}");
    for minor in MINORS {
        assert!(
            checked.get(&minor).copied().unwrap_or(0) >= 100,
            "too few positives at {}: {checked:?}",
            version_text(minor)
        );
    }
    defects.assert_none("schema stricter than the library");
}

/// Negative corpus (a): a request that uses an operation or a member introduced after a
/// version is refused by that version's schema. The library, replayed at each version,
/// must agree with the version table first, so the table is checked against the library
/// and the schema against the table. Every pair of (feature, earlier version) must be
/// exercised by at least one document.
#[test]
fn features_introduced_after_a_schemas_version_are_refused_by_that_schema() {
    let validators = Validators::load();
    let corpus = request_corpus();
    let accepted = accepted_requests(&corpus);
    let mut defects = Findings::default();
    let mut exercised: BTreeSet<(String, u32)> = BTreeSet::new();
    let mut negatives = 0_usize;
    let mut derived_gaps = 0_usize;
    for item in &accepted {
        let needed = needed_version(item.value);
        let used = features(item.value);
        for minor in MINORS {
            if item.heavy && minor >= needed && minor != item.native {
                continue;
            }
            let replay = with_version(item.value, minor);
            let verdict = library_verdict(replay.to_string().as_bytes());
            let accepts = verdict.is_ok();
            // A target the request derives before bar 1 (an offset or unphase that lands
            // before the origin) is `before-origin` below 0.6 whatever the request's
            // spelling: a derived value, which a schema cannot express (documented gap).
            let derived_gate = !accepts
                && minor >= needed
                && minor < support::SIGNED_POSITION_INTRO
                && verdict
                    .as_ref()
                    .is_err_and(|refusal| refusal.rule.as_deref() == Some("before-origin"));
            if derived_gate {
                derived_gaps += 1;
                continue;
            }
            if accepts != (minor >= needed) {
                defects.push(format!(
                    "{} at {}: the table needs {} but the library {}",
                    item.doc.source,
                    version_text(minor),
                    version_text(needed),
                    if accepts { "answers it" } else { "refuses it" }
                ));
                continue;
            }
            if minor >= needed {
                continue;
            }
            negatives += 1;
            for (feature, intro) in &used {
                if *intro > minor {
                    exercised.insert((feature.clone(), minor));
                }
            }
            if validators.request(minor).is_valid(&replay) {
                defects.push(format!(
                    "{} at {}: {} accepts a request that needs {} ({})",
                    item.doc.source,
                    version_text(minor),
                    request_schema_name(minor),
                    version_text(needed),
                    used.iter()
                        .map(|(feature, _)| feature.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
    }
    println!(
        "version-gate negatives checked: {negatives}; derived before-origin gaps recorded: {derived_gaps}"
    );
    assert!(
        derived_gaps > 0,
        "the derived-gate gap was never seen, so the carve-out is dead"
    );

    let mut required: BTreeSet<(String, u32)> = BTreeSet::new();
    for (name, intro) in support::OPERATION_INTRO {
        required.extend((1..intro).map(|m| (format!("operation:{name}"), m)));
    }
    required
        .extend((1..support::OPERATION_MEMBER_INTRO).map(|m| ("operation-member".to_owned(), m)));
    required.extend((1..support::RATIO_TEMPO_INTRO).map(|m| ("ratio-tempo".to_owned(), m)));
    required.extend((1..support::SIGNED_POSITION_INTRO).map(|m| ("signed-position".to_owned(), m)));
    required.extend((1..support::CHANGES_INTRO).map(|m| ("changes".to_owned(), m)));
    let missing: Vec<&(String, u32)> = required.difference(&exercised).collect();
    assert!(
        missing.is_empty(),
        "no negative for these (feature, version) pairs: {missing:?}"
    );
    defects.assert_none("version gates");
}

/// The three cases the plan names, by fixture, so each is tested on its own: `pulses`
/// against 0.7, `changes` against 0.6 and `locate` against 0.2, each also accepted by the
/// first schema that has it.
#[test]
fn the_named_gate_cases_are_refused_one_version_before_they_exist() {
    let validators = Validators::load();
    let fixture = |path: &str| -> Value {
        let text = std::fs::read_to_string(support::repo_root().join(path)).expect("a fixture");
        let fixture: Value = serde_json::from_str(&text).expect("JSON");
        fixture["request"].clone()
    };
    let cases = [
        (
            "pulses",
            fixture("fixtures/contract-0.8/ops/pulses-3-8-whole-notes-from-bar-1-one-tempo.json"),
            8,
        ),
        (
            "changes",
            fixture("fixtures/contract-0.7/ops/changes-at-bar-2-is-accepted.json"),
            7,
        ),
        (
            "locate",
            fixture("fixtures/locate/locate-bar-line-between-frames.json"),
            3,
        ),
    ];
    for (name, request, intro) in cases {
        assert_eq!(
            needed_version(&request),
            intro,
            "{name}: the table disagrees"
        );
        let before = with_version(&request, intro - 1);
        let at = with_version(&request, intro);
        assert!(
            !library_accepts_value(&before),
            "{name}: the library answers it before {intro}"
        );
        assert!(
            library_accepts_value(&at),
            "{name}: the library refuses it at {intro}"
        );
        assert!(
            !validators.request(intro - 1).is_valid(&before),
            "{name}: {} accepts it",
            request_schema_name(intro - 1)
        );
        assert!(
            validators.request(intro).is_valid(&at),
            "{name}: {} refuses it",
            request_schema_name(intro)
        );
    }
}

/// Negative corpus (b): structural mutations the schema can express, of a seeded sample of
/// requests, every node of each. A mutant the decoder refuses (a wrong type, a missing
/// required member, an unknown member) must be refused by the schema. A mutant the decoder
/// accepts and the library answers (a missing optional member) must be accepted by the
/// schema. An unknown member must be refused by the decoder too, because every request
/// object is closed.
#[test]
fn structural_mutations_of_every_member_of_sampled_requests_are_judged_as_the_library_judges_them()
{
    let validators = Validators::load();
    let (defects, totals) = judges::structural(&validators, support::shared_accepted(), &MINORS);
    println!("structural mutants (total, decoder refuses, answered, value-refused): {totals:?}");
    for kind in ["wrong-type", "missing", "unknown"] {
        let (total, refused, ..) = totals.get(kind).copied().unwrap_or_default();
        assert!(
            total >= 300 && refused >= 150,
            "{kind}: too few mutants {total}/{refused}"
        );
    }
    defects.assert_none("structural mutations");
}

/// Negative corpus (b), substituted values. In a sample of requests chosen to cover every member
/// the corpus holds for each operation at each version, a value is replaced by one the library
/// refuses, and the schema must refuse it wherever it can say so: every enumerated position (found
/// by asking the library, not the schema) gets every string or integer the position does not
/// list; every other string gets the spellings the contract refuses; every integer gets the values
/// just outside and on the bounds; every array is emptied. A refused document the schema accepts is
/// a failure unless it is a documented gap, which is counted and printed.
#[test]
fn unlisted_values_bad_spellings_and_out_of_bound_numbers_are_refused_wherever_the_schema_can_say_so()
 {
    let validators = Validators::load();
    let started = std::time::Instant::now();
    let (defects, stats) = judges::substitutions(&validators, support::shared_accepted(), &MINORS);
    println!(
        "substitutions in {:?}: (mutants, refused by the library) {:?}; documented gaps {:?}; enumerated positions found {}",
        started.elapsed(),
        stats.kinds,
        stats.gaps,
        stats.enum_positions.len()
    );
    for (kind, floor) in [
        ("unlisted-enum", 5_000),
        ("bad-spelling", 2_000),
        ("bound", 2_000),
        ("array-empty", 100),
    ] {
        let (total, refused) = stats.kinds.get(kind).copied().unwrap_or_default();
        assert!(
            total >= floor && refused >= floor / 2,
            "{kind}: too few mutants {total}/{refused}"
        );
    }
    // The enumerations the plan names are found at every version that has them.
    for minor in MINORS {
        for position in ["/tempo/note", "/meter/denominator"] {
            assert!(
                stats
                    .enum_positions
                    .contains(&format!("{minor}:{position}")),
                "no enumerated position {position} found at {}",
                version_text(minor)
            );
        }
    }
    for minor in [4, 8] {
        assert!(
            stats
                .enum_positions
                .contains(&format!("{minor}:/frameRounding")),
            "no enumerated frameRounding found at {}",
            version_text(minor)
        );
    }
    assert!(
        stats.enum_positions.contains("8:/assign"),
        "no enumerated assign found at 0.8"
    );
    defects.assert_none("substituted values");
}

/// Negative corpus (b), limits: a value beyond a limit the schema itself states with a
/// keyword (`minimum`, `maximum` or `maxItems`) is refused by the schema, and the library
/// refuses it too (so each row of the table is right).
#[test]
fn values_beyond_a_limit_the_schema_states_are_refused() {
    let validators = Validators::load();
    let corpus = request_corpus();
    let accepted = accepted_requests(&corpus);
    let mut rng = Lcg::new(0x00C0_FFEE_0002);
    let mut defects = Findings::default();
    let mut exercised: BTreeMap<String, usize> = BTreeMap::new();

    let change = |bar: usize| {
        json!({"at":{"bar":bar},"tempo":{"value":"120","note":"quarter"},
               "meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1]})
    };
    let too_many: Vec<Value> = (2..=258).map(change).collect();

    for minor in MINORS {
        let lowest_start = if minor >= 6 { -999 } else { 1 };
        // (name, pointer, replacement): a row applies where the pointer exists.
        let rows: Vec<(&str, &str, Value)> = vec![
            ("meter numerator above 32", "/meter/numerator", json!(33)),
            ("sample rate below 1", "/sampleRate", json!(0)),
            ("beat grouping entry below 1", "/beatGrouping/0", json!(0)),
            ("bar count below 1", "/barCount", json!(0)),
            (
                "start bar below its minimum",
                "/startBar",
                json!(lowest_start - 1),
            ),
            ("change at bar 1", "/changes/0/at/bar", json!(1)),
        ];
        for base in bases_for(&accepted, minor, 8, &mut rng) {
            let mut mutants: Vec<(String, Value)> = Vec::new();
            for (name, pointer, replacement) in &rows {
                if base.pointer(pointer).is_some() {
                    let mut mutant = base.clone();
                    *mutant.pointer_mut(pointer).expect("present") = replacement.clone();
                    mutants.push(((*name).to_owned(), mutant));
                }
            }
            if minor >= support::CHANGES_INTRO {
                let mut mutant = base.clone();
                mutant["changes"] = Value::Array(too_many.clone());
                mutants.push(("257 changes".to_owned(), mutant));
            }
            for (name, mutant) in mutants {
                *exercised.entry(format!("{name} @0.{minor}")).or_default() += 1;
                if library_accepts_value(&mutant) {
                    defects.push(format!(
                        "{name} at {}: the library answers {}",
                        version_text(minor),
                        brief(&mutant.to_string())
                    ));
                } else if validators.request(minor).is_valid(&mutant) {
                    defects.push(format!(
                        "{name} at {}: the schema accepts {}",
                        version_text(minor),
                        brief(&mutant.to_string())
                    ));
                }
            }
        }
    }
    println!("limit mutants per row and version: {exercised:?}");
    for row in [
        "meter numerator above 32",
        "sample rate below 1",
        "beat grouping entry below 1",
        "bar count below 1",
        "start bar below its minimum",
    ] {
        for minor in MINORS {
            assert!(
                exercised.contains_key(&format!("{row} @0.{minor}")),
                "{row} was never exercised at {}",
                version_text(minor)
            );
        }
    }
    for minor in support::CHANGES_INTRO..=8 {
        assert!(exercised.contains_key(&format!("257 changes @0.{minor}")));
        assert!(exercised.contains_key(&format!("change at bar 1 @0.{minor}")));
    }
    defects.assert_none("limits the schemas state");
}

/// The whole corpus, the documents the library refuses included, judged by the schema of
/// every version: each document is judged as written by the schema of the version it names
/// and, replayed with each other version, by that version's schema. The schema is never
/// stricter than the library, the refusals a schema can express are refused (at every
/// version, so a weakened enumeration or requirement in any one file shows), and the rest is
/// the census of known gaps. Documents with a heavy answer (a size, not a time) are replayed
/// at their own version only.
#[test]
fn the_known_gaps_are_recorded_and_the_expressible_refusals_are_refused() {
    let validators = Validators::load();
    let (defects, stats) = judges::replayed_refusals(
        &validators,
        support::shared_corpus(),
        support::shared_accepted(),
        &MINORS,
    );
    println!(
        "census: {} agree, {} not a document, {} other version; known gaps (accepted by the schema, refused by the library):",
        stats.agreed, stats.below_document, stats.other_version
    );
    for (gap, count) in &stats.gaps {
        println!("  {count:5}  {gap}");
    }
    assert!(stats.agreed >= 20_000, "few judgments: {}", stats.agreed);
    defects.assert_none("schema versus library over the whole corpus");
}
