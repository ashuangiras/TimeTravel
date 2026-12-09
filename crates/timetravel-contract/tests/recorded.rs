//! Tests for the recorded-response lookup (`RecordedSet`; rules BR2.1 to BR2.5,
//! scenarios S8 to S13; NFR10.1 to NFR10.3, NFR10.7, NFR2.4, NFR3.3, NFR8.10).
//!
//! Written before the behaviour, against the stub in `src/recorded.rs`: every
//! test of a miss first proves the control (the unchanged request IS found), so
//! a lookup that always misses cannot pass them. The four U1 examples are read
//! from `fixtures/grid/`; every other example is built here from a request text.

use std::fs;
use std::time::{Duration, Instant};

use timetravel_contract::fixtures::{parse_grid_fixture, parse_raw_input_case};
use timetravel_contract::{
    ContractError, GridRequest, RecordedSet, RecordedSetError, RecordedSetErrorKind,
    TimelineChange, WholeNumber, decode_request, encode_error,
};

// ---- helpers ----------------------------------------------------------------

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

const ONE_BAR: &str = "one-bar-divisions-5-6";
const ONE_BAR_NEAREST: &str = "one-bar-divisions-5-6-nearest";
const TWO_BAR: &str = "two-bar-divisions-2-6";
const TWO_BAR_NEAREST: &str = "two-bar-divisions-2-6-nearest";
const U1_NAMES: [&str; 4] = [ONE_BAR, ONE_BAR_NEAREST, TWO_BAR, TWO_BAR_NEAREST];

fn read(folder: &str, name: &str) -> String {
    let path = format!("{FIXTURES}/{folder}/{name}.json");
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn u1_texts() -> Vec<String> {
    U1_NAMES.iter().map(|name| read("grid", name)).collect()
}

fn set_of(texts: &[String]) -> Result<RecordedSet, RecordedSetError> {
    let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
    RecordedSet::new(&refs)
}

fn u1_set() -> RecordedSet {
    set_of(&u1_texts()).expect("the four U1 examples build a set")
}

/// The request of a committed grid fixture, as the fixture writes it.
fn request_text(name: &str) -> String {
    parse_grid_fixture(&read("grid", name))
        .expect("a grid fixture")
        .request
}

fn decoded(text: &str) -> GridRequest {
    decode_request(text.as_bytes()).unwrap_or_else(|error| panic!("{text}: {error:?}"))
}

/// `text` with the one occurrence of `from` replaced by `to`.
fn changed(text: &str, from: &str, to: &str) -> String {
    assert_eq!(text.matches(from).count(), 1, "{from:?} in {text}");
    text.replacen(from, to, 1)
}

/// The name of the record found for a request text, or `None` for a miss.
fn found(set: &RecordedSet, request: &str) -> Option<String> {
    set.lookup(&decoded(request))
        .map(|record| record.name.clone())
}

/// A request in the layout of the U1 fixtures, 4/4 at 120 BPM and 48 kHz.
fn request_json(start_bar: u64, divisions: &str) -> String {
    format!(
        r#"{{"version":"0.1","tempo":{{"value":"120","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":{start_bar},"barCount":1,"divisions":{divisions}}}"#
    )
}

/// A small grid fixture text for `request`, with a short error as its expected
/// outcome (the lookup never looks at it).
fn synthetic(name: &str, request: &str) -> String {
    let expected = encode_error(&ContractError::positions_limit());
    format!(
        r#"{{"name":"{name}","description":"synthetic","request":{request},"expected":{expected}}}"#
    )
}

fn list(values: &[u64]) -> String {
    let parts: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", parts.join(","))
}

fn failure(result: Result<RecordedSet, RecordedSetError>) -> RecordedSetError {
    match result {
        Ok(set) => panic!(
            "a set of {} examples was built, an error was expected",
            set.len()
        ),
        Err(error) => error,
    }
}

// ---- the four U1 examples -----------------------------------------------------

#[test]
fn recorded_each_u1_example_is_found_by_its_own_request() {
    let set = u1_set();
    assert_eq!(set.len(), 4);
    assert!(!set.is_empty());
    for name in U1_NAMES {
        let fixture = parse_grid_fixture(&read("grid", name)).expect("a grid fixture");
        let request = decoded(&fixture.request);
        let record = set
            .lookup(&request)
            .unwrap_or_else(|| panic!("{name}: no record found for its own request"));
        assert_eq!(record.name, name);
        assert_eq!(record.description, fixture.description);
        assert_eq!(record.request, request);
        assert_eq!(record.expected, fixture.expected);
    }
}

#[test]
fn recorded_the_four_examples_are_four_different_records() {
    let set = u1_set();
    let names: Vec<String> = U1_NAMES
        .iter()
        .map(|name| found(&set, &request_text(name)).unwrap_or_else(|| panic!("{name} missed")))
        .collect();
    assert_eq!(names, U1_NAMES);
}

// ---- S8 to S12: what counts as the same request ----------------------------------

#[test]
fn recorded_s8_divisions_six_five_five_find_the_one_bar_example() {
    let set = u1_set();
    let one_bar = request_text(ONE_BAR);
    assert_eq!(found(&set, &one_bar).as_deref(), Some(ONE_BAR), "control");

    let reordered = changed(&one_bar, r#""divisions":[5,6]"#, r#""divisions":[6,5,5]"#);
    assert_eq!(found(&set, &reordered).as_deref(), Some(ONE_BAR));
}

#[test]
fn recorded_s9_the_tempo_text_is_exact_so_120_point_0_is_a_miss() {
    let set = u1_set();
    let one_bar = request_text(ONE_BAR);
    assert_eq!(found(&set, &one_bar).as_deref(), Some(ONE_BAR), "control");

    for spelling in ["120.0", "120.000000", "0120", "000120"] {
        let request = changed(
            &one_bar,
            r#""value":"120""#,
            &format!(r#""value":"{spelling}""#),
        );
        assert_eq!(found(&set, &request), None, "tempo {spelling}");
    }
}

#[test]
fn recorded_s10_an_omitted_dot_is_the_same_as_dotted_false() {
    let set = u1_set();
    let one_bar = request_text(ONE_BAR);
    assert_eq!(found(&set, &one_bar).as_deref(), Some(ONE_BAR), "control");

    let explicit = changed(
        &one_bar,
        r#""note":"quarter""#,
        r#""note":"quarter","dotted":false"#,
    );
    assert_eq!(found(&set, &explicit).as_deref(), Some(ONE_BAR));

    // A dotted tempo is a different request.
    let dotted = changed(
        &one_bar,
        r#""note":"quarter""#,
        r#""note":"quarter","dotted":true"#,
    );
    assert_eq!(found(&set, &dotted), None);
}

#[test]
fn recorded_s10_a_record_written_with_dotted_false_is_found_by_a_request_without_it() {
    let written_with = changed(
        &request_json(1, "[5,6]"),
        r#""note":"quarter""#,
        r#""note":"quarter","dotted":false"#,
    );
    let set = set_of(&[synthetic("explicit-dot", &written_with)]).expect("a set");
    assert_eq!(
        found(&set, &request_json(1, "[5,6]")).as_deref(),
        Some("explicit-dot")
    );
    assert_eq!(found(&set, &written_with).as_deref(), Some("explicit-dot"));
}

#[test]
fn recorded_s11_omitted_rounding_and_nearest_are_two_different_records() {
    let set = u1_set();
    let plain = request_text(ONE_BAR);
    let nearest = changed(
        &plain,
        r#""divisions":[5,6]"#,
        r#""divisions":[5,6],"frameRounding":"nearest""#,
    );
    let plain_record = found(&set, &plain);
    let nearest_record = found(&set, &nearest);
    assert_eq!(plain_record.as_deref(), Some(ONE_BAR));
    assert_eq!(nearest_record.as_deref(), Some(ONE_BAR_NEAREST));
    assert_ne!(plain_record, nearest_record);
}

#[test]
fn recorded_s11_omitted_rounding_is_not_a_spelling_of_nearest() {
    // A set holding only the nearest example: the plain request is a miss; and
    // the other way round.
    let plain = request_text(ONE_BAR);
    let nearest = request_text(ONE_BAR_NEAREST);
    let only_nearest = set_of(&[read("grid", ONE_BAR_NEAREST)]).expect("a set");
    assert_eq!(
        found(&only_nearest, &nearest).as_deref(),
        Some(ONE_BAR_NEAREST),
        "control"
    );
    assert_eq!(found(&only_nearest, &plain), None);

    let only_plain = set_of(&[read("grid", ONE_BAR)]).expect("a set");
    assert_eq!(
        found(&only_plain, &plain).as_deref(),
        Some(ONE_BAR),
        "control"
    );
    assert_eq!(found(&only_plain, &nearest), None);
}

#[test]
fn recorded_s12_sixty_five_division_entries_reducing_to_5_and_6_are_a_miss() {
    let set = u1_set();
    let one_bar = request_text(ONE_BAR);
    assert_eq!(found(&set, &one_bar).as_deref(), Some(ONE_BAR), "control");

    // The committed raw regression: 65 entries that reduce to {5, 6}.
    let raw = parse_raw_input_case(&read("raw", "limit-regression-65-divisions")).expect("a case");
    let text = String::from_utf8(raw.input.to_bytes()).expect("text");
    let request = decoded(&text);
    assert_eq!(request.divisions.len(), 65);
    assert_eq!(set.lookup(&request), None);
}

#[test]
fn recorded_s12_the_limit_is_on_the_supplied_count_sixty_four_is_found_sixty_five_is_not() {
    let set = u1_set();
    let pairs = |count: usize| -> String {
        let values: Vec<u64> = (0..count).map(|i| if i % 2 == 0 { 5 } else { 6 }).collect();
        list(&values)
    };
    let request = |count: usize| request_json(1, &pairs(count));
    assert_eq!(found(&set, &request(2)).as_deref(), Some(ONE_BAR));
    assert_eq!(found(&set, &request(64)).as_deref(), Some(ONE_BAR));
    assert_eq!(found(&set, &request(65)), None);
    assert_eq!(found(&set, &request(200)), None);
}

#[test]
fn recorded_every_part_of_the_key_matters() {
    let one_bar = request_text(ONE_BAR);
    let set = u1_set();
    assert_eq!(found(&set, &one_bar).as_deref(), Some(ONE_BAR), "control");
    for (from, to) in [
        (r#""note":"quarter""#, r#""note":"eighth""#),
        (r#""numerator":4"#, r#""numerator":3"#),
        (r#""denominator":4"#, r#""denominator":8"#),
        (r#""beatGrouping":[1,1,1,1]"#, r#""beatGrouping":[2,2]"#),
        (r#""sampleRate":48000"#, r#""sampleRate":44100"#),
        (r#""startBar":1"#, r#""startBar":2"#),
        (r#""barCount":1"#, r#""barCount":2"#),
        (r#""divisions":[5,6]"#, r#""divisions":[5,7]"#),
        (r#""divisions":[5,6]"#, r#""divisions":[5]"#),
        (r#""divisions":[5,6]"#, r#""divisions":[5,6,7]"#),
        (r#""divisions":[5,6]"#, r#""divisions":[]"#),
    ] {
        let request = changed(&one_bar, from, to);
        assert_eq!(found(&set, &request), None, "{from} -> {to}");
    }
}

#[test]
fn recorded_the_beat_grouping_keeps_the_order_it_was_supplied_in() {
    let at = |grouping: &str| {
        changed(
            &changed(
                &request_json(1, "[2]"),
                r#""numerator":4"#,
                r#""numerator":7"#,
            ),
            r#""beatGrouping":[1,1,1,1]"#,
            &format!(r#""beatGrouping":{grouping}"#),
        )
    };
    let set = set_of(&[synthetic("seven-2-2-3", &at("[2,2,3]"))]).expect("a set");
    assert_eq!(
        found(&set, &at("[2,2,3]")).as_deref(),
        Some("seven-2-2-3"),
        "control"
    );
    assert_eq!(found(&set, &at("[3,2,2]")), None);
    assert_eq!(found(&set, &at("[2,3,2]")), None);
}

#[test]
fn recorded_divisions_compare_as_numbers_of_any_size_and_sign_in_any_order() {
    // Values above u64, below zero and equal in leading digits: the key never
    // narrows or converts them, and order and repeats never matter.
    let big = "99999999999999999999999";
    let above_u64 = "18446744073709551616";
    let record = format!("[-20,3,{big},{above_u64},-5,10,9]");
    let set = set_of(&[synthetic("wide", &request_json(1, &record))]).expect("a set");
    let find = |divisions: &str| found(&set, &request_json(1, divisions));

    assert_eq!(find(&record).as_deref(), Some("wide"), "control");
    let shuffled = format!("[{above_u64},9,{big},-5,3,10,-20,3,{big},-5]");
    assert_eq!(find(&shuffled).as_deref(), Some("wide"));
    let reversed = format!("[9,10,-5,{above_u64},{big},3,-20]");
    assert_eq!(find(&reversed).as_deref(), Some("wide"));

    // One member changed in sign, size or presence is another request.
    assert_eq!(find(&format!("[-20,3,{big},{above_u64},5,10,9]")), None);
    assert_eq!(find(&format!("[-20,3,{big},{above_u64},-5,10]")), None);
    assert_eq!(
        find(&format!("[-20,3,{big},18446744073709551615,-5,10,9]")),
        None
    );
    assert_eq!(
        find(&format!(
            "[-20,3,{big},{above_u64},-5,10,9,9999999999999999999]"
        )),
        None
    );
    assert_eq!(find(&format!("[-200,3,{big},{above_u64},-5,10,9]")), None);
}

// ---- S13: a set that cannot be built -----------------------------------------------

#[test]
fn recorded_s13_two_examples_with_one_key_are_refused_and_both_are_named() {
    let one_bar = read("grid", ONE_BAR);
    // The same request with its divisions reordered and repeated: one key.
    let twin_request = changed(
        &request_text(ONE_BAR),
        r#""divisions":[5,6]"#,
        r#""divisions":[6,5,5]"#,
    );
    let twin = synthetic("one-bar-twin", &twin_request);

    let error = failure(set_of(&[one_bar, twin]));
    assert_eq!(error.kind, RecordedSetErrorKind::DuplicateKey);
    assert_eq!(error.names, [ONE_BAR, "one-bar-twin"]);
}

#[test]
fn recorded_s13_a_text_that_is_not_a_fixture_is_refused_and_its_place_is_named() {
    let raw_case = read("raw", "wrong-type-sample-rate");
    // A fixture with a fifth property: the C4 shape is strict.
    let extra_property = read("grid", ONE_BAR).replacen('{', r#"{"extra":1,"#, 1);
    let texts_that_are_not_fixtures = [
        "this is not json".to_owned(),
        String::new(),
        "[]".to_owned(),
        // A raw-input case is not a grid fixture: the lookup reads grid
        // fixtures only.
        raw_case,
        extra_property,
        // A grid fixture whose request is not an object.
        r#"{"name":"x","description":"d","request":[1],"expected":{"kind":"error","version":"0.1","code":"internal-failure","rule":"engine-failure","message":"m"}}"#
            .to_owned(),
    ];
    for bad in texts_that_are_not_fixtures {
        let error = failure(set_of(&[
            read("grid", ONE_BAR),
            bad.clone(),
            read("grid", TWO_BAR),
        ]));
        assert_eq!(error.kind, RecordedSetErrorKind::UnreadableExample, "{bad}");
        assert_eq!(error.names, ["#2"], "{bad}");
    }
}

#[test]
fn recorded_s13_an_example_that_lists_more_than_64_division_entries_is_refused_and_named() {
    let sixty_five = list(&vec![5; 65]);
    let text = synthetic("too-many-entries", &request_json(1, &sixty_five));
    let error = failure(set_of(&[read("grid", ONE_BAR), text]));
    assert_eq!(error.kind, RecordedSetErrorKind::UnkeyableRequest);
    assert_eq!(error.names, ["too-many-entries"]);

    // Exactly 64 entries can be keyed.
    let sixty_four = synthetic("sixty-four", &request_json(1, &list(&vec![5; 64])));
    let set = set_of(&[sixty_four]).expect("64 entries are fine");
    assert_eq!(set.len(), 1);
}

#[test]
fn recorded_s13_a_request_that_does_not_decode_is_refused_and_named() {
    let wrong_type = changed(
        &request_json(1, "[5,6]"),
        r#""sampleRate":48000"#,
        r#""sampleRate":"48000""#,
    );
    let error = failure(set_of(&[synthetic("sample-rate-as-text", &wrong_type)]));
    assert_eq!(error.kind, RecordedSetErrorKind::UnkeyableRequest);
    assert_eq!(error.names, ["sample-rate-as-text"]);
}

#[test]
fn recorded_s13_two_examples_with_one_name_are_refused_and_the_name_is_given() {
    let first = synthetic("same-name", &request_json(1, "[2]"));
    let second = synthetic("same-name", &request_json(2, "[2]"));
    let error = failure(set_of(&[first, second]));
    assert_eq!(error.kind, RecordedSetErrorKind::DuplicateName);
    assert_eq!(error.names, ["same-name"]);
}

#[test]
fn recorded_s13_the_checks_run_in_a_fixed_order_and_no_set_is_ever_partly_built() {
    let twin_a = synthetic("twin", &request_json(1, "[2]"));
    let twin_b = synthetic("twin", &request_json(1, "[2]"));
    let unreadable = "garbage".to_owned();
    let unkeyable = synthetic("unkeyable", &request_json(1, &list(&vec![2; 70])));

    // Each text is read and keyed before names and keys are compared.
    let error = failure(set_of(&[
        twin_a.clone(),
        twin_b.clone(),
        unreadable.clone(),
    ]));
    assert_eq!(error.kind, RecordedSetErrorKind::UnreadableExample);
    assert_eq!(error.names, ["#3"]);

    let error = failure(set_of(&[twin_a.clone(), twin_b.clone(), unkeyable.clone()]));
    assert_eq!(error.kind, RecordedSetErrorKind::UnkeyableRequest);

    // Within the texts, the first problem found in the list wins.
    let error = failure(set_of(&[unkeyable, unreadable]));
    assert_eq!(error.kind, RecordedSetErrorKind::UnkeyableRequest);

    // A name that repeats is reported before a key that repeats.
    let error = failure(set_of(&[twin_a, twin_b]));
    assert_eq!(error.kind, RecordedSetErrorKind::DuplicateName);
}

#[test]
fn recorded_an_empty_list_builds_an_empty_set_that_always_misses() {
    let set = RecordedSet::new(&[]).expect("an empty set is a set");
    assert!(set.is_empty());
    assert_eq!(set.len(), 0);
    assert_eq!(set.lookup(&decoded(&request_text(ONE_BAR))), None);
}

// ---- determinism, read-only use and size ----------------------------------------------

#[test]
fn recorded_a_lookup_is_deterministic_and_changes_nothing() {
    fn assert_send_and_sync<T: Send + Sync>() {}
    assert_send_and_sync::<RecordedSet>();

    let set = u1_set();
    let before = set.clone();
    let request = decoded(&request_text(TWO_BAR));
    let first = set.lookup(&request).expect("found");
    let second = set.lookup(&request).expect("found again");
    // The very same record, by reference: nothing is copied or rebuilt.
    assert!(std::ptr::eq(first, second));
    assert_eq!(first.name, TWO_BAR);

    // Read through a shared reference from several threads at once.
    let shared = &set;
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..4)
            .map(|_| scope.spawn(|| shared.lookup(&request).map(|record| record.name.clone())))
            .collect();
        for worker in workers {
            assert_eq!(worker.join().expect("a worker").as_deref(), Some(TWO_BAR));
        }
    });
    assert_eq!(set, before, "the set is unchanged by lookups");
}

#[test]
fn recorded_the_set_has_no_capacity_limit_and_every_example_finds_itself() {
    for count in [1_u64, 2, 10, 200, 600] {
        let texts: Vec<String> = (1..=count)
            .map(|bar| synthetic(&format!("bar-{bar}"), &request_json(bar, "[2,3]")))
            .collect();
        let set = set_of(&texts).expect("distinct examples build a set");
        assert_eq!(set.len(), usize::try_from(count).expect("small"));
        for bar in 1..=count {
            let name = found(&set, &request_json(bar, "[3,2]"));
            assert_eq!(name, Some(format!("bar-{bar}")), "{count} examples");
        }
        assert_eq!(
            found(&set, &request_json(count + 1, "[2,3]")),
            None,
            "{count}"
        );
    }
}

// ---- no panic on generated requests and damaged texts ---------------------------------

/// splitmix64, so the generated cases are the same on every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }
}

#[test]
fn recorded_generated_requests_never_panic_and_follow_the_64_entry_rule() {
    let set = u1_set();
    let mut rng = Rng(0x5245_434F_5244_4544);
    let (mut found_count, mut missed_count, mut undecodable) = (0_u32, 0_u32, 0_u32);
    for round in 0..1_500_u32 {
        // Kind 1: the one-bar request with its divisions shuffled and padded
        // with repeats of 5 and 6: found while at most 64 entries, a miss after.
        let length = 2 + rng.below(120);
        let mut values: Vec<u64> = vec![5, 6];
        while (values.len() as u64) < length {
            values.push(5 + rng.below(2));
        }
        for index in (1..values.len()).rev() {
            let other = usize::try_from(rng.below(index as u64 + 1)).expect("small");
            values.swap(index, other);
        }
        let name = found(&set, &request_json(1, &list(&values)));
        if values.len() <= 64 {
            assert_eq!(name.as_deref(), Some(ONE_BAR), "round {round}: {values:?}");
            found_count += 1;
        } else {
            assert_eq!(name, None, "round {round}: {} entries", values.len());
            missed_count += 1;
        }

        // Kind 2: arbitrary values, including huge ones and zero: never a
        // panic, and only the U1 examples can ever be returned.
        let divisions: Vec<u64> = (0..rng.below(70))
            .map(|_| rng.next() >> rng.below(64))
            .collect();
        let json = format!(
            r#"{{"version":"0.1","tempo":{{"value":"{}.{}","note":"quarter"}},"meter":{{"numerator":{},"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":{},"startBar":{},"barCount":{},"divisions":{}}}"#,
            rng.below(1_000),
            rng.below(1_000),
            rng.below(40),
            rng.next(),
            rng.next() >> rng.below(64),
            rng.below(5),
            list(&divisions),
        );
        match decode_request(json.as_bytes()) {
            Ok(request) => {
                if let Some(record) = set.lookup(&request) {
                    assert!(U1_NAMES.contains(&record.name.as_str()), "{json}");
                }
            }
            Err(_) => undecodable += 1,
        }
    }
    assert!(
        found_count > 100 && missed_count > 100,
        "{found_count} {missed_count}"
    );
    assert!(undecodable < 1_500);
}

#[test]
fn recorded_damaged_texts_are_refused_or_read_but_never_panic() {
    let mut rng = Rng(0x4441_4D41_4745_4421);
    for text in u1_texts() {
        // Every strict prefix is a document that stops short: not a fixture.
        for step in 1..97_usize {
            let cut = text.len() * step / 97;
            let Some(prefix) = text.get(..cut) else {
                continue;
            };
            let error = failure(RecordedSet::new(&[prefix]));
            assert_eq!(
                error.kind,
                RecordedSetErrorKind::UnreadableExample,
                "cut at {cut}"
            );
            assert_eq!(error.names, ["#1"]);
        }
        // One byte replaced by another ASCII character, 300 times: the text is
        // refused with one of the four kinds or it is still a fixture.
        for _ in 0..300 {
            let mut bytes = text.clone().into_bytes();
            let at = usize::try_from(rng.below(bytes.len() as u64)).expect("small");
            if let Some(byte) = bytes.get_mut(at) {
                *byte = 0x20 + u8::try_from(rng.below(95)).expect("small");
            }
            let damaged = String::from_utf8(bytes).expect("ASCII stays text");
            match RecordedSet::new(&[damaged.as_str()]) {
                Ok(set) => assert_eq!(set.len(), 1),
                Err(error) => assert!(!error.names.is_empty()),
            }
        }
    }
}

// ---- timing (recorded, not a gate) ------------------------------------------------------

#[test]
fn recorded_timing_build_and_lookup_of_every_committed_example() {
    let mut names: Vec<String> = fs::read_dir(format!("{FIXTURES}/grid"))
        .expect("the folder")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a name")
                .to_owned()
        })
        .collect();
    names.sort();
    assert!(names.len() >= 4, "{names:?}");
    let texts: Vec<String> = names.iter().map(|name| read("grid", name)).collect();
    let requests: Vec<GridRequest> = texts
        .iter()
        .map(|text| decoded(&parse_grid_fixture(text).expect("a fixture").request))
        .collect();

    let started = Instant::now();
    let set = set_of(&texts).expect("every committed example builds one set");
    let build = started.elapsed();
    assert_eq!(set.len(), names.len());

    let rounds: u32 = 2_000;
    let started = Instant::now();
    for _ in 0..rounds {
        for (request, name) in requests.iter().zip(&names) {
            let record = set.lookup(request).expect("an example finds itself");
            assert_eq!(&record.name, name);
        }
    }
    let lookups = u32::try_from(requests.len()).expect("small") * rounds;
    let mean: Duration = started.elapsed() / lookups;

    println!(
        "recorded timing: build of {} examples {build:?}; mean lookup {mean:?} over {lookups} lookups",
        names.len()
    );
}

#[test]
fn recorded_contract_0_5_the_ratio_tempo_text_is_part_of_the_key_as_written() {
    // 400/3, its unreduced and zero-padded spellings and the nearest decimal are
    // four spellings, so four records; each is found by its own text only.
    let names = [
        "grid-400-3-one-bar-no-divisions",
        "grid-800-6-is-400-3",
        "grid-0400-3-is-400-3",
        "grid-133-333333-is-not-400-3",
    ];
    let texts: Vec<String> = names
        .iter()
        .map(|name| read("contract-0.5/grid", name))
        .collect();
    let set = set_of(&texts).expect("four spellings are four keys");
    assert_eq!(set.len(), 4);
    for (text, name) in texts.iter().zip(names) {
        let request = parse_grid_fixture(text).expect("a grid fixture").request;
        assert_eq!(found(&set, &request).as_deref(), Some(name));
    }
    let reduced = request_text_at("contract-0.5/grid", names[0]);
    for spelling in ["400/03", "4000/30", "400/3 "] {
        let request = changed(
            &reduced,
            r#""value":"400/3""#,
            &format!(r#""value":"{spelling}""#),
        );
        assert_eq!(found(&set, &request), None, "tempo {spelling}");
    }
}

fn request_text_at(folder: &str, name: &str) -> String {
    parse_grid_fixture(&read(folder, name))
        .expect("a grid fixture")
        .request
}

#[test]
fn recorded_the_key_ignores_changes_and_a_0_7_request_has_no_record() {
    let set = u1_set();
    let request = decoded(&request_text(ONE_BAR));
    let change = TimelineChange {
        bar: WholeNumber::from(3_u64),
        tempo: request.tempo.clone(),
        meter: request.meter.clone(),
        beat_grouping: request.beat_grouping.clone(),
    };
    // The only requests looked up are 0.1 requests, which cannot carry changes;
    // a typed request that does is the same request for the lookup.
    let with_changes = GridRequest {
        changes: vec![change],
        ..request.clone()
    };
    assert_ne!(with_changes, request);
    assert_eq!(
        set.lookup(&with_changes).map(|record| record.name.as_str()),
        Some(ONE_BAR)
    );
    assert_eq!(
        set.lookup(&request).map(|record| record.name.as_str()),
        Some(ONE_BAR)
    );
    // A request that names 0.7, with or without changes, has no record: the
    // version is part of the key.
    let at_0_7 = decoded(&changed(
        &request_text(ONE_BAR),
        r#""version":"0.1""#,
        r#""version":"0.7""#,
    ));
    assert_eq!(set.lookup(&at_0_7), None);
    assert_eq!(
        set.lookup(&GridRequest {
            changes: with_changes.changes,
            ..at_0_7
        }),
        None
    );
}
