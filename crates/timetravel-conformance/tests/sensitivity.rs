//! The sensitivity check: the corpus judgments can fail.
//!
//! Each case weakens an in-memory copy of one committed schema (nothing is written) in a way a
//! careless edit could, runs the judgment that is meant to notice it, and requires at least one
//! finding. The same judgment on the unweakened schemas must find nothing (the control). The
//! weakenings are widened enumerations (a finer note, a beat-note denominator, an assignment, a
//! rounding), loosened bounds (a maximum, a minimum, a minimum number of items), a dropped
//! required member, and an opened object, in different versions, for requests and for outcomes.
//!
//! To repeat one by hand, add its `Weakening` to `Validators::load_weakened` in a scratch test, or
//! run this file: `cargo test -p timetravel-conformance --locked --test sensitivity`.

mod support;

use std::collections::BTreeMap;

use serde_json::json;
use support::judges;
use support::{Edit, Findings, Validators, Weakening};

/// The judgment a weakening is meant to be noticed by.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Judge {
    /// `judges::substitutions`: unlisted values, bad spellings, out-of-bound numbers, empty arrays.
    Substitutions,
    /// `judges::structural`: wrong types, missing members, unknown members.
    Structural,
    /// `judges::replayed_refusals`: every document, refused ones included, replayed at a version.
    Replay,
    /// `judges::answer_mutations`: the outcome schemas.
    Answers,
}

fn run(judge: Judge, validators: &Validators, minor: u32) -> Findings {
    let minors = [minor];
    match judge {
        Judge::Substitutions => {
            judges::substitutions(validators, support::shared_accepted(), &minors).0
        }
        Judge::Structural => judges::structural(validators, support::shared_accepted(), &minors).0,
        Judge::Replay => {
            judges::replayed_refusals(
                validators,
                support::shared_corpus(),
                support::shared_accepted(),
                &minors,
            )
            .0
        }
        Judge::Answers => {
            judges::answer_mutations(validators, &support::shared_answers().0, &minors).0
        }
    }
}

/// A case: a name, the weakening, the judgment and the version it is run at.
struct Case {
    name: &'static str,
    weakening: Weakening,
    judge: Judge,
    minor: u32,
}

fn case(
    name: &'static str,
    schema: &'static str,
    pointer: &'static str,
    edit: Edit,
    judge: Judge,
    minor: u32,
) -> Case {
    Case {
        name,
        weakening: Weakening {
            schema,
            pointer,
            edit,
        },
        judge,
        minor,
    }
}

/// Runs every case: the weakened schema must make the judgment find something, and the same
/// judgment on the committed schemas must find nothing.
fn require_caught(cases: Vec<Case>) {
    let mut controls: BTreeMap<(Judge, u32), usize> = BTreeMap::new();
    let mut missed = Vec::new();
    for case in cases {
        let control = *controls
            .entry((case.judge, case.minor))
            .or_insert_with(|| run(case.judge, &Validators::load(), case.minor).count());
        assert_eq!(
            control, 0,
            "{}: the unweakened control finds something at 0.{}",
            case.name, case.minor
        );
        let weakened = Validators::load_weakened(&[case.weakening]);
        let found = run(case.judge, &weakened, case.minor);
        println!(
            "{}: {:?} at 0.{} found {} ({})",
            case.name,
            case.judge,
            case.minor,
            found.count(),
            found
                .first()
                .map_or("nothing", |first| &first[..first.len().min(110)])
        );
        if found.count() == 0 {
            missed.push(case.name);
        }
    }
    assert!(missed.is_empty(), "weakenings nobody noticed: {missed:?}");
}

/// Widened enumerations: a note finer than the contract has, a beat-note denominator it does not
/// list, an assignment and a rounding it does not offer; in 0.8, and one in 0.5 and one in 0.4.
#[test]
fn widened_enumerations_are_noticed() {
    require_caught(vec![
        case(
            "request-0.8 note gains sixty-fourth",
            "request-0.8",
            "/definitions/Tempo/properties/note/enum",
            Edit::Push(json!("sixty-fourth")),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 beat-note denominator gains 64",
            "request-0.8",
            "/definitions/Meter/properties/denominator/enum",
            Edit::Push(json!(64)),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 assign gains floor",
            "request-0.8",
            "/definitions/Assign/enum",
            Edit::Push(json!("floor")),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 frameRounding gains floor (by substitution)",
            "request-0.8",
            "/definitions/FrameRounding/enum",
            Edit::Push(json!("floor")),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 frameRounding gains floor (by replayed refusal)",
            "request-0.8",
            "/definitions/FrameRounding/enum",
            Edit::Push(json!("floor")),
            Judge::Replay,
            8,
        ),
        case(
            "request-0.5 note gains sixty-fourth",
            "request-0.5",
            "/definitions/Tempo/properties/note/enum",
            Edit::Push(json!("sixty-fourth")),
            Judge::Substitutions,
            5,
        ),
        case(
            "request-0.4 beat-note denominator gains 3",
            "request-0.4",
            "/definitions/Meter/properties/denominator/enum",
            Edit::Push(json!(3)),
            Judge::Substitutions,
            4,
        ),
    ]);
}

/// Loosened bounds: a maximum raised, a minimum lowered, a minimum number of items dropped; in
/// different versions.
#[test]
fn loosened_bounds_are_noticed() {
    require_caught(vec![
        case(
            "request-0.8 meter numerator maximum 32 becomes 64",
            "request-0.8",
            "/definitions/Meter/properties/numerator/maximum",
            Edit::Set(json!(64)),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 sampleRates minItems 1 becomes 0",
            "request-0.8",
            "/definitions/ReexpressRequest/properties/sampleRates/minItems",
            Edit::Set(json!(0)),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 coincidence count minimum 0 becomes -5",
            "request-0.8",
            "/definitions/CoincidenceRequest/properties/count/minimum",
            Edit::Set(json!(-5)),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.8 change bar minimum 2 becomes 0",
            "request-0.8",
            "/definitions/ChangeAt/properties/bar/minimum",
            Edit::Set(json!(0)),
            Judge::Substitutions,
            8,
        ),
        case(
            "request-0.6 barCount minimum 1 becomes 0",
            "request-0.6",
            "/definitions/GridRequest/properties/barCount/minimum",
            Edit::Set(json!(0)),
            Judge::Substitutions,
            6,
        ),
        case(
            "request-0.3 sampleRate minimum 1 becomes 0",
            "request-0.3",
            "/definitions/SampleRate/minimum",
            Edit::Set(json!(0)),
            Judge::Substitutions,
            3,
        ),
    ]);
}

/// A dropped required member and an opened object, for requests and for outcomes.
#[test]
fn dropped_requirements_and_opened_objects_are_noticed() {
    require_caught(vec![
        case(
            "request-0.8 pulses request stops requiring cycleLength",
            "request-0.8",
            "/definitions/PulsesRequest/required",
            Edit::RemoveItem(json!("cycleLength")),
            Judge::Structural,
            8,
        ),
        case(
            "request-0.8 pulses request accepts unknown members",
            "request-0.8",
            "/definitions/PulsesRequest/additionalProperties",
            Edit::RemoveMember,
            Judge::Structural,
            8,
        ),
        case(
            "outcome-0.8 pulse-count result stops requiring count",
            "outcome-0.8",
            "/definitions/PulseCountResult/required",
            Edit::RemoveItem(json!("count")),
            Judge::Answers,
            8,
        ),
        case(
            "outcome-0.8 error code gains not-a-code",
            "outcome-0.8",
            "/definitions/ContractError/properties/code/enum",
            Edit::Push(json!("not-a-code")),
            Judge::Answers,
            8,
        ),
    ]);
}
