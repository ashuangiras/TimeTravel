//! The shared inverse fixtures (`fixtures/inverse/`), resolve side (decision
//! D13): every coordinate of every pair resolves exactly to the pair's time and
//! elapsed seconds, as a request of its own and as a batch, and where the grid
//! reaches the coordinate the grid's own position is the same. The operation
//! that locates a time, planned for 0.3, must reproduce the same pairs the
//! other way; the engine ships none, and the reference model checks both
//! directions when it writes the files (`reference_model.rs`).
//!
//! Written before the behaviour: until the dispatcher answers `resolve` this
//! file does not compile or fails, which is the red state.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use timetravel_contract::fixtures::{InverseCase, InversePair, parse_inverse_case};
use timetravel_contract::{Answer, ContractError, ResolveResult, limits};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

fn cases() -> Vec<InverseCase> {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/inverse");
    let mut paths: Vec<_> = fs::read_dir(directory)
        .expect("the inverse folder")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|path| {
            let text = fs::read_to_string(path).expect("a readable case");
            let case = parse_inverse_case(&text)
                .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
            assert_eq!(
                path.file_stem().and_then(|stem| stem.to_str()),
                Some(case.name.as_str())
            );
            case
        })
        .collect()
}

fn resolve(request: &str) -> Result<ResolveResult, ContractError> {
    match answer_any_encoded(request.as_bytes())? {
        Answer::Resolve(result) => Ok(result),
        other => panic!("a resolve result was expected, got {other:?}"),
    }
}

fn pair_key(pair: &InversePair) -> String {
    format!(
        "{}:{}:{}/{}",
        pair.coordinate.bar,
        pair.coordinate.span,
        pair.coordinate.fraction.numerator,
        pair.coordinate.fraction.denominator
    )
}

#[test]
fn inverse_the_three_files_hold_twenty_distinct_pairs() {
    let cases = cases();
    assert_eq!(cases.len(), 3);
    let mut keys = BTreeSet::new();
    for case in &cases {
        for pair in &case.pairs {
            // The same coordinate on a different timeline is a different pair.
            assert!(keys.insert(format!("{}|{}", case.name, pair_key(pair))));
        }
    }
    assert_eq!(keys.len(), 20);
}

#[test]
fn inverse_every_pair_resolves_to_its_time_and_seconds_as_a_request_of_its_own() {
    let mut used = 0;
    for case in cases() {
        for (index, pair) in case.pairs.iter().enumerate() {
            let request = case.resolve_request_text(&[index]);
            let result = resolve(&request)
                .unwrap_or_else(|error| panic!("{} pair {index}: {error:?}", case.name));
            let [point] = result.points.as_slice() else {
                panic!("one point for one coordinate");
            };
            assert_eq!(point.time, pair.time, "{} pair {index}", case.name);
            assert_eq!(
                point.elapsed_seconds, pair.elapsed_seconds,
                "{} pair {index}",
                case.name
            );
            assert_eq!(
                point.coordinate, pair.coordinate,
                "{} pair {index}",
                case.name
            );
            // `frames`: the frame when the time lies on one, else it and the next.
            let frame: u128 = pair.time.frame.parse().expect("a frame");
            let expected: Vec<String> = if pair.time.remainder.numerator == "0" {
                vec![frame.to_string()]
            } else {
                vec![frame.to_string(), (frame + 1).to_string()]
            };
            assert_eq!(point.frames, expected, "{} pair {index}", case.name);
            used += 1;
        }
    }
    assert_eq!(used, 20);
}

#[test]
fn inverse_each_file_resolves_as_one_batch_in_the_pairs_order() {
    for case in cases() {
        let all: Vec<usize> = (0..case.pairs.len()).collect();
        let result = resolve(&case.resolve_request_text(&all)).expect("a batch");
        assert_eq!(result.points.len(), case.pairs.len(), "{}", case.name);
        for (point, pair) in result.points.iter().zip(&case.pairs) {
            assert_eq!(point.time, pair.time, "{}", case.name);
            assert_eq!(point.elapsed_seconds, pair.elapsed_seconds, "{}", case.name);
        }
        // The same batch in the reverse order answers in the reverse order.
        let reversed: Vec<usize> = all.iter().rev().copied().collect();
        let result = resolve(&case.resolve_request_text(&reversed)).expect("a batch");
        for (point, pair) in result.points.iter().zip(case.pairs.iter().rev()) {
            assert_eq!(point.time, pair.time, "{}", case.name);
        }
    }
}

#[test]
fn inverse_a_coordinate_the_grid_reaches_gives_the_grids_own_position() {
    let mut compared = 0;
    for case in cases() {
        let timeline = &case.timeline;
        for (index, pair) in case.pairs.iter().enumerate() {
            let coordinate = &pair.coordinate;
            let denominator: u64 = coordinate.fraction.denominator.parse().expect("small");
            // The grid reaches a coordinate with the division that is its
            // denominator, when the bar can be a start bar and the division is
            // small enough to keep the grid small.
            if coordinate.bar > limits::START_BAR || denominator > 100 {
                continue;
            }
            let dotted = if timeline.tempo.dotted {
                r#","dotted":true"#
            } else {
                ""
            };
            let grouping: Vec<String> = timeline
                .beat_grouping
                .iter()
                .map(ToString::to_string)
                .collect();
            let grid_text = format!(
                r#"{{"version":"0.1","tempo":{{"value":"{}","note":"{}"{dotted}}},"meter":{{"numerator":{},"denominator":{}}},"beatGrouping":[{}],"sampleRate":{},"startBar":{},"barCount":1,"divisions":[{denominator}]}}"#,
                timeline.tempo.value,
                timeline.tempo.note,
                timeline.meter.numerator,
                timeline.meter.denominator,
                grouping.join(","),
                timeline.sample_rate,
                coordinate.bar,
            );
            let grid = answer_encoded(grid_text.as_bytes()).expect("a grid");
            let Some(position) = grid.positions.iter().find(|p| p.coordinate == *coordinate) else {
                // The division is unavailable in that span: the grid says so.
                assert!(
                    grid.unavailable_spans
                        .iter()
                        .any(|entry| entry.span == coordinate.span),
                    "{}: {} is neither a position nor unavailable",
                    case.name,
                    pair_key(pair)
                );
                continue;
            };
            assert_eq!(
                position.time,
                pair.time,
                "{}: {}",
                case.name,
                pair_key(pair)
            );
            assert_eq!(position.elapsed_seconds, pair.elapsed_seconds);

            // Resolving it, with the same divisions, gives the grid's position.
            let request = case.resolve_request_text(&[index]).replace(
                r#""points":["#,
                &format!(r#""divisions":[{denominator}],"points":["#),
            );
            let resolved = resolve(&request).expect("answered");
            assert_eq!(resolved.points[0], *position, "{}", case.name);
            compared += 1;
        }
    }
    assert!(compared >= 8, "the grid reached only {compared} pairs");
}
