//! Every committed outcome schema against version-specific positive and negative corpora,
//! generated at run time.
//!
//! The answers are the library's own: every request of the corpus (the refused ones too, so
//! every kind of error is in it) is put to the engine's public entry and the answer is
//! encoded as the wire document. The fixtures' recorded expected documents are added. The
//! expectation for each document comes from the library, the reader of the contract crate
//! and the version table in `support`, never from the schema under test:
//!
//! * every answer and error produced for a request of a version validates against the
//!   outcome schema of that version and of every later one;
//! * an outcome of a kind introduced after a version (`pulses-result` against 0.7) is
//!   refused by that version's schema, and so is one that names a later version where the
//!   schema types the version as a list (from 0.4);
//! * a seeded structural mutation the contract's own reader refuses is refused by the schema;
//! * what the outcome schemas leave open on purpose (the version is only a pattern before
//!   0.4, unknown members are ignored, the result invariants) is counted, never asserted.

mod support;

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use support::judges;
use support::{
    Accepted, Answered, CAP_BYTES, Findings, KIND_INTRO, Lcg, MINORS, Validators, answer_of, brief,
    kind_intro, minor_of, needed_version, outcome_schema_name, sample_per_operation, version_text,
    with_version,
};

/// The library's answer to every request of the corpus, the refused ones included, and the
/// number skipped for size (built once for the whole test binary).
fn answers() -> (&'static [Answered], usize) {
    let (kept, skipped) = support::shared_answers();
    (kept.as_slice(), *skipped)
}

/// The answers to a seeded sample of requests replayed at each version, so every version has
/// answers of its own (with its own version number) and not only the ones the corpus
/// names. Answers are made for requests the library answers with a result.
fn replayed_answers(accepted: &[Accepted<'_>], rng: &mut Lcg) -> Vec<(u32, Answered)> {
    let mut out = Vec::new();
    for minor in MINORS {
        let bases = sample_per_operation(
            accepted,
            |item| !item.heavy && needed_version(item.value) <= minor,
            6,
            rng,
        );
        for base in bases {
            let replay = with_version(base, minor);
            let source = format!("replay@{}", version_text(minor));
            if let Some(answer) = answer_of(&source, replay.to_string().as_bytes(), CAP_BYTES) {
                out.push((minor, answer));
            }
        }
    }
    out
}

/// The corpus is not vacuous: answers of all thirteen kinds are in it, with the sizes of
/// what was skipped, and the recorded fixtures add their expected documents.
#[test]
fn the_answer_corpus_holds_every_kind_of_outcome() {
    let (answers, skipped) = answers();
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for answer in answers {
        *kinds.entry(answer.kind.as_str()).or_default() += 1;
    }
    let largest = answers.iter().map(|a| a.bytes).max().unwrap_or(0);
    println!(
        "answers: {} validated-size ({skipped} over {CAP_BYTES} bytes skipped, largest kept {largest} bytes), by kind {kinds:?}",
        answers.len()
    );
    assert!(answers.len() >= 3_000, "few answers: {}", answers.len());
    assert!(skipped <= 120, "many answers skipped: {skipped}");
    for (kind, _) in KIND_INTRO {
        assert!(kinds.contains_key(kind), "no answer of kind {kind}");
    }
    let recorded = support::recorded_outcomes();
    println!("recorded expected documents: {}", recorded.len());
    assert!(recorded.len() >= 400, "few recorded documents");
}

/// Positive corpus: every answer and error produced for a request of a version, and every
/// expected document the fixtures record, validates against the outcome schema of that
/// version and of every later one; replayed answers validate against their own version's.
#[test]
fn every_answer_and_error_validates_against_the_outcome_schema_from_its_version_on() {
    let validators = Validators::load();
    let (answers, _) = answers();
    let accepted = support::shared_accepted();
    let mut rng = Lcg::new(0x0DD5_0001);
    let replays = replayed_answers(accepted, &mut rng);
    let mut defects = Findings::default();
    let mut checked: BTreeMap<u32, usize> = BTreeMap::new();

    let mut build_dependent = 0_usize;
    let mut check = |source: &str, document: &Value, version: u32, kind: &str| {
        match kind_intro(kind) {
            Some(intro) if intro <= version => {}
            _ => defects.push(format!(
                "{source}: a {kind} document at {} breaks the kind table",
                version_text(version)
            )),
        }
        // An `unsupported-version` error lists the versions of the build that made it, so a
        // schema of an earlier version, which lists only the versions it knows, cannot be
        // expected to accept a list that names a later one. The floor is read from the
        // document's own list; the exclusion is counted and printed.
        let listed = document
            .get("supportedVersions")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|v| v.as_str().and_then(minor_of))
                    .max()
            })
            .and_then(|latest| latest);
        let floor = listed.map_or(version, |latest| latest.max(version));
        build_dependent += (floor - version) as usize;
        for minor in floor..=8 {
            *checked.entry(minor).or_default() += 1;
            if !validators.outcome(minor).is_valid(document) {
                defects.push(format!(
                    "{source} at {}: {} refuses the {kind} the library gave: {}",
                    version_text(minor),
                    outcome_schema_name(minor),
                    brief(&document.to_string())
                ));
            }
        }
    };
    for answer in answers {
        check(&answer.source, &answer.value, answer.version, &answer.kind);
    }
    for (minor, answer) in &replays {
        assert_eq!(
            answer.version, *minor,
            "{}: the answer names another version",
            answer.source
        );
        check(&answer.source, &answer.value, answer.version, &answer.kind);
    }
    for (source, expected) in support::recorded_outcomes() {
        let kind = expected["kind"].as_str().unwrap_or("<none>").to_owned();
        let version = expected["version"]
            .as_str()
            .and_then(minor_of)
            .unwrap_or_else(|| panic!("{source}: no version"));
        check(&source, &expected, version, &kind);
    }
    println!(
        "positive validations per version: {checked:?}; replayed answers: {}; validations not expected because an unsupported-version error lists a later build's versions: {build_dependent}",
        replays.len()
    );
    assert!(
        build_dependent > 0,
        "no unsupported-version error was in the corpus, so the build-dependence carve-out is dead"
    );
    for minor in MINORS {
        assert!(
            checked.get(&minor).copied().unwrap_or(0) >= 500,
            "too few positives at {}",
            version_text(minor)
        );
    }
    defects.assert_none("outcome schema refuses a document the library produced");
}

/// Negative corpus (a): an outcome of a kind introduced after a version is refused by that
/// version's schema (the answer is named with that version, so the kind is the only thing
/// wrong with it), and every pair of (kind, earlier version) is exercised. From 0.4 the
/// outcome schemas type `version` as a list, so an outcome that names a later version is
/// refused too; before 0.4 the version is only a pattern, which is counted and printed.
#[test]
fn outcomes_of_a_kind_or_version_introduced_later_are_refused() {
    let validators = Validators::load();
    let (answers, _) = answers();
    let mut defects = Findings::default();
    let mut exercised: BTreeSet<(String, u32)> = BTreeSet::new();
    let mut later_version_refused = 0_usize;
    let mut later_version_open: BTreeMap<u32, usize> = BTreeMap::new();
    for answer in answers {
        let intro = kind_intro(&answer.kind).expect("a known kind");
        for minor in MINORS {
            if intro > minor {
                let named = with_version(&answer.value, minor);
                exercised.insert((answer.kind.clone(), minor));
                if validators.outcome(minor).is_valid(&named) {
                    defects.push(format!(
                        "{} at {}: {} accepts a {} (introduced in {})",
                        answer.source,
                        version_text(minor),
                        outcome_schema_name(minor),
                        answer.kind,
                        version_text(intro)
                    ));
                }
            }
            if answer.version > minor && intro <= minor {
                // A kind the schema has, naming a version after the schema's own.
                let accepts = validators.outcome(minor).is_valid(&answer.value);
                if minor >= 4 {
                    later_version_refused += 1;
                    if accepts {
                        defects.push(format!(
                            "{} names {} and {} accepts it",
                            answer.source,
                            version_text(answer.version),
                            outcome_schema_name(minor)
                        ));
                    }
                } else if accepts {
                    *later_version_open.entry(minor).or_default() += 1;
                }
            }
        }
    }
    println!(
        "later-version outcomes refused by the 0.4+ schemas: {later_version_refused}; accepted by the pattern-only schemas (a recorded gap): {later_version_open:?}"
    );
    let required: BTreeSet<(String, u32)> = KIND_INTRO
        .iter()
        .flat_map(|(kind, intro)| (1..*intro).map(move |m| ((*kind).to_owned(), m)))
        .collect();
    let missing: Vec<&(String, u32)> = required.difference(&exercised).collect();
    assert!(
        missing.is_empty(),
        "no negative for these (kind, version) pairs: {missing:?}"
    );
    assert!(
        later_version_refused >= 500,
        "too few later-version negatives"
    );
    defects.assert_none("outcome version gates");
}

/// Negative corpus (b): structural mutations the schema can express, of the answers the corpus
/// holds (see `judges::answer_mutations`). The contract crate's own reader is the oracle.
///
/// The outcome side has no enumerated position for the library to refuse an unlisted value of,
/// beyond the three rows this judgment already has (`kind`, an error `code`, and the number of
/// `frames`): the schemas type `rule`, `limit.name` and `field` only as strings and ignore
/// unknown members, as the reader does, so a widening of those cannot be told from the contract.
#[test]
fn seeded_structural_mutations_of_answers_are_refused_where_the_reader_refuses_them() {
    let validators = Validators::load();
    let (answers, _) = answers();
    let (defects, totals) = judges::answer_mutations(&validators, answers, &MINORS);
    println!("answer mutants (total, refused by the oracle): {totals:?}");
    for kind in ["wrong-type", "missing"] {
        let (total, refused) = totals.get(kind).copied().unwrap_or_default();
        assert!(
            total >= 300 && refused >= 100,
            "{kind}: too few mutants {total}/{refused}"
        );
    }
    for row in [
        "three frames",
        "kind names no outcome",
        "error code outside the list",
    ] {
        assert!(
            totals.contains_key(row),
            "the row {row} was never exercised"
        );
    }
    defects.assert_none("structural mutations of answers");
}

/// A recorded finding, printed and never asserted for the earlier versions: an
/// `unsupported-version` error lists the versions of the build that made it. The smallest
/// request that shows it is `{"version":"0.9"}`; this build answers with `version` 0.1 and
/// `supportedVersions` of every version in the table. The outcome schemas of 0.4 to 0.7 type
/// that list as the versions up to their own, so they refuse the latest build's error, while
/// 0.1 to 0.3 (a pattern only) and the latest accept it. The latest schema must accept it.
///
/// The versions are read from the version table (`MINORS`), and the request names the first
/// version after the table. When the contract gains a version the failure below says what to
/// update: the table in `tests/support/mod.rs` (checklist item 6 of the crate documentation).
#[test]
fn the_unsupported_version_error_of_this_build_is_judged_by_every_outcome_schema() {
    let validators = Validators::load();
    let latest = *MINORS.last().expect("a version table");
    let request = format!(r#"{{"version":"0.{}"}}"#, latest + 1);
    let answer = answer_of("smallest", request.as_bytes(), CAP_BYTES).expect("an answer");
    assert_eq!(answer.kind, "error");
    assert_eq!(answer.value["code"], json!("unsupported-version"));
    let table: Vec<String> = MINORS.iter().map(|m| version_text(*m)).collect();
    assert_eq!(
        answer.value["supportedVersions"],
        json!(table),
        "the build supports other versions than the version table in tests/support/mod.rs lists: \
         extend MINORS, OPERATION_INTRO and KIND_INTRO there (checklist item 6 of the crate documentation)"
    );
    let verdicts: Vec<(String, bool)> = MINORS
        .iter()
        .map(|m| {
            (
                outcome_schema_name(*m),
                validators.outcome(*m).is_valid(&answer.value),
            )
        })
        .collect();
    println!("unsupported-version error of this build, per outcome schema: {verdicts:?}");
    assert!(
        validators.outcome(latest).is_valid(&answer.value),
        "the latest schema must accept the latest build's error"
    );
}
