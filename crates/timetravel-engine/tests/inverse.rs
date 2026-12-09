//! The shared inverse fixtures (`fixtures/inverse/`), in both directions
//! (decision D13). Resolve side (0.2): every coordinate of every pair resolves
//! exactly to the pair's time and elapsed seconds, as a request of its own and
//! as a batch, and where the grid reaches the coordinate the grid's own position
//! is the same. Locate side (0.3): every pair's `time` (frame and remainder) and
//! its `elapsedSeconds` (as seconds) locate to the pair's coordinate, as a
//! request of its own and as a batch, and resolving that coordinate gives the
//! time back. The reference model checks both directions when it writes the
//! files (`reference_model.rs`).
//!
//! The locate tests were written before the behaviour: until the dispatcher
//! answers `locate`, they fail, which is the red state.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use timetravel_contract::fixtures::{InverseCase, InversePair, parse_inverse_case};
use timetravel_contract::{Answer, ContractError, LocateResult, ResolveResult, limits};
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
            if coordinate.bar > i64::try_from(limits::START_BAR).expect("a bar")
                || denominator > 100
            {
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

// ---------------------------------------------------------------------------
// The locate direction (contract 0.3)
// ---------------------------------------------------------------------------

fn locate(request: &str) -> Result<LocateResult, ContractError> {
    match answer_any_encoded(request.as_bytes())? {
        Answer::Locate(result) => Ok(result),
        other => panic!("a locate result was expected, got {other:?}"),
    }
}

#[test]
fn inverse_every_pair_locates_to_its_coordinate_from_its_time_and_from_its_seconds() {
    let mut used = 0;
    for case in cases() {
        for (index, pair) in case.pairs.iter().enumerate() {
            for from_seconds in [false, true] {
                let request = case.locate_request_text(&[index], from_seconds);
                let label = format!("{} pair {index} (seconds: {from_seconds})", case.name);
                let result = locate(&request).unwrap_or_else(|error| panic!("{label}: {error:?}"));
                let [entry] = result.located.as_slice() else {
                    panic!("{label}: one entry for one time");
                };
                // The coordinate, the time and the elapsed seconds all come back
                // exactly: for a time given as seconds the time is those seconds
                // times the sample rate.
                assert_eq!(entry.point.coordinate, pair.coordinate, "{label}");
                assert_eq!(entry.point.time, pair.time, "{label}");
                assert_eq!(entry.point.elapsed_seconds, pair.elapsed_seconds, "{label}");
                assert!(entry.nearest_tick.is_none() && entry.residual.is_none());
                assert!(result.unavailable_spans.is_empty());
                used += 1;
            }
        }
    }
    assert_eq!(
        used, 40,
        "20 pairs, each from its time and from its seconds"
    );
}

#[test]
fn inverse_the_last_pair_is_bar_1010000_and_it_locates_without_error() {
    let case = cases()
        .into_iter()
        .find(|case| case.name == "inverse-7-8-fractional-boundaries")
        .expect("the third file");
    let last = case.pairs.len() - 1;
    let pair = &case.pairs[last];
    assert_eq!(
        pair.coordinate.bar,
        i64::try_from(limits::BAR_NUMBER).expect("a bar")
    );
    assert_eq!(pair.time.frame, "73075005773");
    assert_eq!(pair.time.remainder.numerator, "7");
    assert_eq!(pair.time.remainder.denominator, "16");
    for from_seconds in [false, true] {
        let result = locate(&case.locate_request_text(&[last], from_seconds)).expect("located");
        assert_eq!(result.located[0].point.coordinate, pair.coordinate);
    }
}

#[test]
fn inverse_each_file_locates_as_one_batch_in_the_pairs_order_and_resolves_back() {
    let mut round_trips = 0;
    for case in cases() {
        let all: Vec<usize> = (0..case.pairs.len()).collect();
        let reversed: Vec<usize> = all.iter().rev().copied().collect();
        for (indexes, label) in [(&all, "in order"), (&reversed, "reversed")] {
            for from_seconds in [false, true] {
                let result = locate(&case.locate_request_text(indexes, from_seconds))
                    .unwrap_or_else(|error| panic!("{} {label}: {error:?}", case.name));
                assert_eq!(result.located.len(), case.pairs.len(), "{}", case.name);
                for (entry, index) in result.located.iter().zip(indexes) {
                    assert_eq!(
                        entry.point.coordinate, case.pairs[*index].coordinate,
                        "{} {label}",
                        case.name
                    );
                }
            }
        }
        // And back: resolving the located coordinates gives each pair's time.
        let located = locate(&case.locate_request_text(&all, false)).expect("a batch");
        let coordinates: Vec<String> = located
            .located
            .iter()
            .map(|entry| {
                let c = &entry.point.coordinate;
                format!(
                    r#"{{"bar":{},"span":{},"fraction":{{"numerator":"{}","denominator":"{}"}}}}"#,
                    c.bar, c.span, c.fraction.numerator, c.fraction.denominator
                )
            })
            .collect();
        let resolve_text = case.resolve_request_text(&[]).replace(
            r#""points":[]"#,
            &format!(r#""points":[{}]"#, coordinates.join(",")),
        );
        let resolved = resolve(&resolve_text).expect("resolved");
        for (point, pair) in resolved.points.iter().zip(&case.pairs) {
            assert_eq!(point.time, pair.time, "{}", case.name);
            assert_eq!(point.elapsed_seconds, pair.elapsed_seconds, "{}", case.name);
            round_trips += 1;
        }
    }
    assert_eq!(round_trips, 20);
}

#[test]
fn inverse_the_boundary_pairs_belong_to_the_later_span_and_the_later_bar() {
    // Every pair whose fraction is 0 sits on a span boundary or a bar line, and
    // locating it must give the later one, which is the pair's own coordinate.
    let mut boundaries = 0;
    for case in cases() {
        for (index, pair) in case.pairs.iter().enumerate() {
            if pair.coordinate.fraction.numerator != "0" {
                continue;
            }
            let result = locate(&case.locate_request_text(&[index], false)).expect("located");
            assert_eq!(
                result.located[0].point.coordinate, pair.coordinate,
                "{} pair {index}",
                case.name
            );
            boundaries += 1;
        }
    }
    assert!(boundaries >= 8, "only {boundaries} boundary pairs");
}
