//! Contract 0.7: tempo and meter maps (`changes`), through the decoded entry
//! (`answer_any_encoded`), the one the command line tool and the bridge call.
//!
//! Written before the behaviour (the red state): every request that names
//! `"0.7"` is refused on the 0.6 build as an unsupported version. Every
//! expected value below comes from the approved proposal (section 2's worked
//! example and the rules of sections 3.1 to 3.8) or from an independent exact
//! model written in Python for this file; none comes from running the engine.
//! The tests that pass on the 0.6 build are the guards, named `guard_`.
//!
//! The engine crate has no JSON library, so this file reads results with a
//! small reader of its own (`Doc`) and asserts on parsed members.
//!
//! **No visit counter.** The engine has no counter of the segments a window or a
//! count visits, so "no walk from bar 1" is not asserted directly. The far-end
//! tests check a correct exact answer at bar 1,009,000 of a 256-change map and a
//! generous time bound; the counter named in the plan is left to the
//! implementation step.
//!
//! Timelines. `WORKED`: 140 quarter-note BPM, 4/4 grouped 2+2, 48 kHz (a bar is
//! 576,000/7 frames), changing at bar 3 to 90 BPM, 7/8 grouped 3+2+2 (a bar is
//! 112,000 frames). `SCOPE`: 4 Hz, so a span is 2 frames (120 BPM) or 1 frame
//! (240 BPM) and division 2 is unavailable exactly in the 240 BPM stretches.
//! `CAP`: 1 Hz, built so that every bar of seven segments has every one of 50
//! divisions unavailable in every span (10,000 entries exactly).

use std::time::{Duration, Instant};

use timetravel_contract::encode_answer_outcome;
use timetravel_engine::api::answer_any_encoded;

// ---------------------------------------------------------------------------
// A small JSON reader (the engine crate has no JSON dependency)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
enum Json {
    Null,
    Bool(bool),
    Number(String),
    Text(String),
    Array(Vec<Json>),
    Object(Vec<(String, Json)>),
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        while matches!(self.bytes.get(self.at), Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        self.skip();
        if self.bytes.get(self.at) == Some(&byte) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected {} at {}", byte as char, self.at))
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = Vec::new();
        loop {
            let byte = *self.bytes.get(self.at).ok_or("unterminated string")?;
            self.at += 1;
            match byte {
                b'"' => break,
                b'\\' => {
                    let escape = *self.bytes.get(self.at).ok_or("unterminated escape")?;
                    self.at += 1;
                    match escape {
                        b'n' => out.push(b'\n'),
                        b't' => out.push(b'\t'),
                        b'r' => out.push(b'\r'),
                        b'u' => {
                            let digits = self
                                .bytes
                                .get(self.at..self.at + 4)
                                .ok_or("short unicode escape")?;
                            let code = u32::from_str_radix(
                                std::str::from_utf8(digits).map_err(|e| e.to_string())?,
                                16,
                            )
                            .map_err(|e| e.to_string())?;
                            self.at += 4;
                            let mut buffer = [0_u8; 4];
                            let character = char::from_u32(code).unwrap_or('?');
                            out.extend_from_slice(character.encode_utf8(&mut buffer).as_bytes());
                        }
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
        String::from_utf8(out).map_err(|e| e.to_string())
    }

    fn value(&mut self) -> Result<Json, String> {
        self.skip();
        match self.bytes.get(self.at).copied() {
            Some(b'{') => {
                self.at += 1;
                let mut members = Vec::new();
                self.skip();
                if self.bytes.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Ok(Json::Object(members));
                }
                loop {
                    let key = self.string()?;
                    self.expect(b':')?;
                    members.push((key, self.value()?));
                    self.skip();
                    match self.bytes.get(self.at).copied() {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(Json::Object(members));
                        }
                        _ => return Err(format!("bad object at {}", self.at)),
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.skip();
                if self.bytes.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Ok(Json::Array(items));
                }
                loop {
                    items.push(self.value()?);
                    self.skip();
                    match self.bytes.get(self.at).copied() {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(Json::Array(items));
                        }
                        _ => return Err(format!("bad array at {}", self.at)),
                    }
                }
            }
            Some(b'"') => Ok(Json::Text(self.string()?)),
            Some(b't') if self.bytes[self.at..].starts_with(b"true") => {
                self.at += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.bytes[self.at..].starts_with(b"false") => {
                self.at += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.bytes[self.at..].starts_with(b"null") => {
                self.at += 4;
                Ok(Json::Null)
            }
            Some(byte) if byte == b'-' || byte.is_ascii_digit() => {
                let start = self.at;
                while matches!(
                    self.bytes.get(self.at),
                    Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                ) {
                    self.at += 1;
                }
                Ok(Json::Number(
                    String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned(),
                ))
            }
            _ => Err(format!("unexpected input at {}", self.at)),
        }
    }
}

/// One answer: its text and its parsed form.
struct Doc {
    text: String,
    root: Json,
}

impl Doc {
    fn parse(text: String) -> Self {
        let mut reader = Reader {
            bytes: text.as_bytes(),
            at: 0,
        };
        let root = reader
            .value()
            .unwrap_or_else(|error| panic!("not JSON ({error}): {}", shorten(&text)));
        Self { text, root }
    }

    fn at(&self, pointer: &str) -> Option<&Json> {
        let mut node = &self.root;
        for part in pointer.split('/').filter(|part| !part.is_empty()) {
            node = match node {
                Json::Object(members) => &members.iter().find(|(key, _)| key == part)?.1,
                Json::Array(items) => items.get(part.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        Some(node)
    }

    fn has(&self, pointer: &str) -> bool {
        self.at(pointer).is_some()
    }

    /// The text of a string, number or boolean member.
    fn s(&self, pointer: &str) -> String {
        match self.at(pointer) {
            Some(Json::Text(text) | Json::Number(text)) => text.clone(),
            Some(Json::Bool(value)) => value.to_string(),
            other => panic!(
                "no scalar at {pointer} ({other:?}) in {}",
                shorten(&self.text)
            ),
        }
    }

    fn len(&self, pointer: &str) -> usize {
        match self.at(pointer) {
            Some(Json::Array(items)) => items.len(),
            other => panic!(
                "no array at {pointer} ({other:?}) in {}",
                shorten(&self.text)
            ),
        }
    }

    fn is_error(&self) -> bool {
        matches!(self.at("/kind"), Some(Json::Text(kind)) if kind == "error")
    }
}

fn shorten(text: &str) -> String {
    text.chars().take(600).collect()
}

fn ask(request: &str) -> Doc {
    Doc::parse(answer(request))
}

fn answer(request: &str) -> String {
    encode_answer_outcome(&answer_any_encoded(request.as_bytes()))
}

// ---------------------------------------------------------------------------
// Assertions on parsed answers
// ---------------------------------------------------------------------------

fn expect_kind(doc: &Doc, kind: &str) {
    assert_eq!(doc.s("/kind"), kind, "{}", shorten(&doc.text));
}

fn expect_time(doc: &Doc, base: &str, frame: &str, remainder: (&str, &str)) {
    assert_eq!(
        doc.s(&format!("{base}/frame")),
        frame,
        "{}",
        shorten(&doc.text)
    );
    assert_eq!(
        doc.s(&format!("{base}/remainder/numerator")),
        remainder.0,
        "{}",
        shorten(&doc.text)
    );
    assert_eq!(
        doc.s(&format!("{base}/remainder/denominator")),
        remainder.1,
        "{}",
        shorten(&doc.text)
    );
}

fn expect_coordinate(doc: &Doc, base: &str, bar: i64, span: u32, fraction: (&str, &str)) {
    assert_eq!(
        doc.s(&format!("{base}/bar")),
        bar.to_string(),
        "{}",
        shorten(&doc.text)
    );
    assert_eq!(
        doc.s(&format!("{base}/span")),
        span.to_string(),
        "{}",
        shorten(&doc.text)
    );
    assert_eq!(
        doc.s(&format!("{base}/fraction/numerator")),
        fraction.0,
        "{}",
        shorten(&doc.text)
    );
    assert_eq!(
        doc.s(&format!("{base}/fraction/denominator")),
        fraction.1,
        "{}",
        shorten(&doc.text)
    );
}

/// A result point: coordinate, frame and remainder, at `base` (such as `/points/0`).
fn expect_point(
    doc: &Doc,
    base: &str,
    coordinate: (i64, u32, (&str, &str)),
    frame: &str,
    remainder: (&str, &str),
) {
    expect_coordinate(
        doc,
        &format!("{base}/coordinate"),
        coordinate.0,
        coordinate.1,
        coordinate.2,
    );
    expect_time(doc, &format!("{base}/time"), frame, remainder);
}

fn expect_error(doc: &Doc, code: &str, rule: &str, field: Option<&str>) {
    let shown = shorten(&doc.text);
    assert!(doc.is_error(), "{shown}");
    assert_eq!(doc.s("/code"), code, "{shown}");
    assert_eq!(doc.s("/rule"), rule, "{shown}");
    match field {
        Some(field) => assert_eq!(doc.s("/field"), field, "{shown}"),
        None => assert!(!doc.has("/field"), "{shown}"),
    }
}

fn expect_limit(doc: &Doc, name: &str, value: &str, field: Option<&str>) {
    let shown = shorten(&doc.text);
    assert!(doc.is_error(), "{shown}");
    assert_eq!(doc.s("/code"), "limit-exceeded", "{shown}");
    assert_eq!(doc.s("/limit/name"), name, "{shown}");
    assert_eq!(doc.s("/limit/value"), value, "{shown}");
    match field {
        Some(field) => assert_eq!(doc.s("/field"), field, "{shown}"),
        None => assert!(!doc.has("/field"), "{shown}"),
    }
}

fn expect_unavailable_entries_refusal(doc: &Doc) {
    expect_limit(doc, "unavailable-entries", "10000", None);
    assert!(doc.has("/suggestion"), "{}", shorten(&doc.text));
    assert_eq!(
        doc.s("/suggestion"),
        "Use fewer divisions, fewer changes or a narrower range."
    );
}

// ---------------------------------------------------------------------------
// Request builders
// ---------------------------------------------------------------------------

const WORKED: &str = r#""tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000"#;
const WORKED_CHANGES: &str = r#""changes":[{"at":{"bar":3},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]"#;
const WORKED_ENTRY: &str = r#"{"tempo":{"value":"140","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2]}"#;

/// `{"version":…,"operation":…,<timeline>,<changes>,<members>}` without stray commas.
fn request(version: &str, operation: &str, timeline: &str, changes: &str, members: &str) -> String {
    let mut parts = vec![format!(r#""version":"{version}""#)];
    if !operation.is_empty() {
        parts.push(format!(r#""operation":"{operation}""#));
    }
    for part in [timeline, changes, members] {
        if !part.is_empty() {
            parts.push(part.to_owned());
        }
    }
    format!("{{{}}}", parts.join(","))
}

fn worked(operation: &str, members: &str) -> String {
    request("0.7", operation, WORKED, WORKED_CHANGES, members)
}

/// The same request with no map, at any version.
fn plain(version: &str, operation: &str, members: &str) -> String {
    request(version, operation, WORKED, "", members)
}

/// A no-op map: the top-level definition repeated at bars 2 and 5.
fn noop_changes() -> String {
    let entry = |bar: i64| {
        format!(
            r#"{{"at":{{"bar":{bar}}},{}"#,
            WORKED_ENTRY.trim_start_matches('{')
        )
    };
    format!(r#""changes":[{},{}]"#, entry(2), entry(5))
}

fn fr(numerator: i64, denominator: i64) -> String {
    format!(r#"{{"numerator":"{numerator}","denominator":"{denominator}"}}"#)
}

/// A coordinate as a `resolve` point or an `offset` origin.
fn point(bar: i64, span: u32, numerator: i64, denominator: i64) -> String {
    format!(
        r#"{{"bar":{bar},"span":{span},"fraction":{}}}"#,
        fr(numerator, denominator)
    )
}

/// A coordinate as an instant (`phase` point, `anchor`).
fn instant(bar: i64, span: u32, numerator: i64, denominator: i64) -> String {
    format!(
        r#"{{"coordinate":{}}}"#,
        point(bar, span, numerator, denominator)
    )
}

fn duration(amount: i64, unit: &str) -> String {
    format!(r#"{{"amount":{},"unit":"{unit}"}}"#, fr(amount, 1))
}

fn offset_item(from: &str, amount: i64, unit: &str) -> String {
    format!(r#"{{"from":{from},"by":{}}}"#, duration(amount, unit))
}

fn resolve_members(points: &[String]) -> String {
    format!(r#""points":[{}]"#, points.join(","))
}

fn window_members(first: &str, end: &str, tail: &str) -> String {
    format!(r#""window":{{"firstFrame":"{first}","endFrameExclusive":"{end}"}}{tail}"#)
}

fn locate_members(frames: &[&str], tail: &str) -> String {
    let times: Vec<String> = frames
        .iter()
        .map(|frame| format!(r#"{{"frame":"{frame}"}}"#))
        .collect();
    format!(r#""times":[{}]{tail}"#, times.join(","))
}

fn divisions(list: &[u32]) -> String {
    let items: Vec<String> = list.iter().map(u32::to_string).collect();
    format!(r#""divisions":[{}]"#, items.join(","))
}

// ---------------------------------------------------------------------------
// The worked example of proposal section 2
// ---------------------------------------------------------------------------

#[test]
fn worked_the_start_of_every_bar_is_the_exact_sum_of_the_bars_before_it() {
    // Bar 0 is segment 1 laid before bar 1; bar 3 is the join; bars 4 and 5 follow
    // in segment 2 (a bar of 112,000 frames).
    let points: Vec<String> = [0, 1, 2, 3, 4, 5]
        .iter()
        .map(|bar| point(*bar, 1, 0, 1))
        .collect();
    let doc = ask(&worked("resolve", &resolve_members(&points)));
    expect_kind(&doc, "resolve-result");
    expect_point(&doc, "/points/0", (0, 1, ("0", "1")), "-82286", ("2", "7"));
    expect_point(&doc, "/points/1", (1, 1, ("0", "1")), "0", ("0", "1"));
    expect_point(&doc, "/points/2", (2, 1, ("0", "1")), "82285", ("5", "7"));
    expect_point(&doc, "/points/3", (3, 1, ("0", "1")), "164571", ("3", "7"));
    expect_point(&doc, "/points/4", (4, 1, ("0", "1")), "276571", ("3", "7"));
    expect_point(&doc, "/points/5", (5, 1, ("0", "1")), "388571", ("3", "7"));
}

#[test]
fn worked_the_join_is_not_a_whole_frame_and_has_the_exact_seconds() {
    let doc = ask(&worked("resolve", &resolve_members(&[point(3, 1, 0, 1)])));
    expect_point(&doc, "/points/0", (3, 1, ("0", "1")), "164571", ("3", "7"));
    assert_eq!(doc.s("/points/0/elapsedSeconds/numerator"), "24");
    assert_eq!(doc.s("/points/0/elapsedSeconds/denominator"), "7");
    assert_eq!(doc.len("/points/0/frames"), 2);
    assert_eq!(doc.s("/points/0/frames/0"), "164571");
    assert_eq!(doc.s("/points/0/frames/1"), "164572");
}

#[test]
fn worked_resolve_bar_3_span_2_half_is_frame_228571_remainder_3_7() {
    let doc = ask(&worked("resolve", &resolve_members(&[point(3, 2, 1, 2)])));
    expect_point(&doc, "/points/0", (3, 2, ("1", "2")), "228571", ("3", "7"));
}

#[test]
fn worked_locate_is_exact_on_both_sides_of_the_join() {
    let doc = ask(&worked(
        "locate",
        &locate_members(&["164571", "164572"], ""),
    ));
    expect_kind(&doc, "locate-result");
    expect_coordinate(
        &doc,
        "/located/0/point/coordinate",
        2,
        2,
        ("95999", "96000"),
    );
    expect_coordinate(&doc, "/located/1/point/coordinate", 3, 1, ("1", "84000"));
}

#[test]
fn worked_an_instant_exactly_at_the_join_is_in_the_later_bar() {
    let members = r#""times":[{"frame":"164571","remainder":{"numerator":"3","denominator":"7"}}]"#;
    let doc = ask(&worked("locate", members));
    expect_coordinate(&doc, "/located/0/point/coordinate", 3, 1, ("0", "1"));
}

#[test]
fn worked_offset_one_bar_is_one_bar_of_the_map_not_a_fixed_number_of_frames() {
    // A quarter of a bar into bar 2 is a quarter of a bar into bar 3: a distance of
    // 628,000/7 frames, not 82,285 5/7 and not 112,000.
    let members = format!(
        r#""items":[{}]"#,
        offset_item(&point(2, 1, 1, 2), 1, "bars")
    );
    let doc = ask(&worked("offset", &members));
    expect_kind(&doc, "offset-result");
    expect_point(&doc, "/points/0", (3, 1, ("7", "12")), "192571", ("3", "7"));
}

#[test]
fn worked_offset_two_spans_counts_spans_not_frames() {
    // Span count 3.5 to 5.5: bar 3 starts at count 4 and has three spans.
    let members = format!(
        r#""items":[{}]"#,
        offset_item(&point(2, 2, 1, 2), 2, "spans")
    );
    let doc = ask(&worked("offset", &members));
    expect_point(&doc, "/points/0", (3, 2, ("1", "2")), "228571", ("3", "7"));
}

#[test]
fn worked_offset_one_whole_note_splits_across_the_join() {
    // A quarter of a whole note is left in segment 1 (144,000/7 frames) and
    // three quarters of a 128,000-frame whole note (96,000 frames) in segment 2.
    let members = format!(
        r#""items":[{}]"#,
        offset_item(&point(2, 2, 1, 2), 1, "whole-notes")
    );
    let doc = ask(&worked("offset", &members));
    expect_point(&doc, "/points/0", (3, 3, ("1", "2")), "260571", ("3", "7"));
}

#[test]
fn worked_offset_in_frames_or_seconds_is_plain_elapsed_time() {
    let members = format!(
        r#""items":[{},{}]"#,
        offset_item(&point(2, 2, 1, 2), 48_000, "frames"),
        offset_item(&point(2, 2, 1, 2), 1, "seconds")
    );
    let doc = ask(&worked("offset", &members));
    expect_point(&doc, "/points/0", (3, 1, ("4", "7")), "192000", ("0", "1"));
    expect_point(&doc, "/points/1", (3, 1, ("4", "7")), "192000", ("0", "1"));
}

#[test]
fn worked_offset_forward_then_back_returns_the_start_exactly() {
    let start = point(2, 2, 1, 2);
    let cases = [
        (1, "bars"),
        (2, "spans"),
        (1, "whole-notes"),
        (48_000, "frames"),
        (1, "seconds"),
    ];
    for (amount, unit) in cases {
        let forward = ask(&worked(
            "offset",
            &format!(r#""items":[{}]"#, offset_item(&start, amount, unit)),
        ));
        expect_kind(&forward, "offset-result");
        let target = |name: &str| forward.s(&format!("/points/0/coordinate/{name}"));
        let landed = format!(
            r#"{{"bar":{},"span":{},"fraction":{{"numerator":"{}","denominator":"{}"}}}}"#,
            target("bar"),
            target("span"),
            forward.s("/points/0/coordinate/fraction/numerator"),
            forward.s("/points/0/coordinate/fraction/denominator"),
        );
        let back = ask(&worked(
            "offset",
            &format!(r#""items":[{}]"#, offset_item(&landed, -amount, unit)),
        ));
        expect_point(&back, "/points/0", (2, 2, ("1", "2")), "144000", ("0", "1"));
    }
}

#[test]
fn worked_phase_counts_a_cycle_of_bars_in_bars() {
    // Three bars from bar 1, two bars a cycle: cycle 1, phase 1/2. Reading the
    // elapsed time with segment 1's bar length would say 49/72, which is wrong.
    let members = format!(
        r#""cycleLength":{},"points":[{},{},{},{},{}]"#,
        duration(2, "bars"),
        instant(4, 1, 0, 1),
        instant(1, 1, 0, 1),
        instant(3, 1, 0, 1),
        instant(2, 2, 1, 2),
        instant(5, 1, 0, 1),
    );
    let doc = ask(&worked("phase", &members));
    expect_kind(&doc, "phase-result");
    for (index, cycle, phase) in [
        (0, "1", ("1", "2")),
        (1, "0", ("0", "1")),
        (2, "1", ("0", "1")),
        (3, "0", ("7", "8")),
        (4, "2", ("0", "1")),
    ] {
        assert_eq!(doc.s(&format!("/points/{index}/cycle")), cycle, "{index}");
        assert_eq!(
            doc.s(&format!("/points/{index}/phase/numerator")),
            phase.0,
            "{index}"
        );
        assert_eq!(
            doc.s(&format!("/points/{index}/phase/denominator")),
            phase.1,
            "{index}"
        );
    }
}

#[test]
fn worked_unphase_is_the_exact_inverse_of_phase() {
    let members = format!(
        r#""cycleLength":{},"items":[{{"cycle":"1","phase":{}}},{{"cycle":"0","phase":{}}}]"#,
        duration(2, "bars"),
        fr(1, 2),
        fr(7, 8),
    );
    let doc = ask(&worked("unphase", &members));
    expect_kind(&doc, "unphase-result");
    expect_point(&doc, "/points/0", (4, 1, ("0", "1")), "276571", ("3", "7"));
    expect_point(&doc, "/points/1", (2, 2, ("1", "2")), "144000", ("0", "1"));
}

#[test]
fn worked_coincidence_of_3_and_4_bars_has_a_period_of_12_bars() {
    let members = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(3, "bars"),
        duration(4, "bars")
    );
    let doc = ask(&worked("coincidence", &members));
    expect_kind(&doc, "coincidence-result");
    assert_eq!(doc.s("/periodBars/numerator"), "12");
    assert_eq!(doc.s("/periodBars/denominator"), "1");
    // A bars class with changes has no constant length in frames.
    assert!(!doc.has("/periodFrames"), "{}", shorten(&doc.text));
    assert!(!doc.has("/periodSeconds"), "{}", shorten(&doc.text));
    expect_point(&doc, "/points/0", (1, 1, ("0", "1")), "0", ("0", "1"));
    expect_point(
        &doc,
        "/points/1",
        (13, 1, ("0", "1")),
        "1284571",
        ("3", "7"),
    );
}

#[test]
fn worked_coincidence_in_whole_notes_reports_its_own_period_member() {
    // 12 whole notes: two (bars 1 and 2) in segment 1, ten of 128,000 frames in
    // segment 2: 11 bars of 112,000 and 48,000 frames into bar 14, which is
    // exactly the start of its span 2.
    let members = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(3, "whole-notes"),
        duration(4, "whole-notes")
    );
    let doc = ask(&worked("coincidence", &members));
    expect_kind(&doc, "coincidence-result");
    assert_eq!(doc.s("/periodWholeNotes/numerator"), "12");
    assert_eq!(doc.s("/periodWholeNotes/denominator"), "1");
    assert!(!doc.has("/periodFrames"), "{}", shorten(&doc.text));
    expect_point(
        &doc,
        "/points/1",
        (14, 2, ("0", "1")),
        "1444571",
        ("3", "7"),
    );
}

#[test]
fn worked_coincidence_mixing_classes_with_changes_is_unit_mix() {
    let members = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(3, "bars"),
        duration(2, "seconds")
    );
    let doc = ask(&worked("coincidence", &members));
    expect_error(
        &doc,
        "invalid-field",
        "unit-mix",
        Some("cycleLengths[1].unit"),
    );
}

#[test]
fn worked_the_same_mix_without_changes_is_accepted_at_0_7() {
    // Without changes the request is answered as at 0.6: 3 bars (1,728,000/7
    // frames) and 2 seconds (96,000 frames) meet every 1,728,000 frames.
    let members = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(3, "bars"),
        duration(2, "seconds")
    );
    let doc = ask(&plain("0.7", "coincidence", &members));
    expect_kind(&doc, "coincidence-result");
    assert_eq!(doc.s("/periodFrames/numerator"), "1728000");
    assert_eq!(doc.s("/periodFrames/denominator"), "1");
    assert_eq!(doc.s("/periodSeconds/numerator"), "36");
}

#[test]
fn worked_coincidence_of_frames_and_seconds_is_one_class_with_changes() {
    let members = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(96_000, "frames"),
        duration(2, "seconds")
    );
    let doc = ask(&worked("coincidence", &members));
    expect_kind(&doc, "coincidence-result");
    assert_eq!(doc.s("/periodFrames/numerator"), "96000");
    assert_eq!(doc.s("/periodSeconds/numerator"), "2");
    expect_point(&doc, "/points/1", (2, 1, ("1", "3")), "96000", ("0", "1"));
}

#[test]
fn worked_window_lists_the_join_as_a_tick_of_the_later_bar() {
    let members = window_members("140000", "190000", &format!(",{}", divisions(&[2])));
    let doc = ask(&worked("window", &members));
    expect_kind(&doc, "window-result");
    assert_eq!(doc.len("/positions"), 3, "{}", shorten(&doc.text));
    expect_point(
        &doc,
        "/positions/0",
        (2, 2, ("1", "2")),
        "144000",
        ("0", "1"),
    );
    expect_point(
        &doc,
        "/positions/1",
        (3, 1, ("0", "1")),
        "164571",
        ("3", "7"),
    );
    expect_point(
        &doc,
        "/positions/2",
        (3, 1, ("1", "2")),
        "188571",
        ("3", "7"),
    );
    assert_eq!(doc.s("/positions/1/divisions/0"), "2");
    assert_eq!(doc.len("/unavailableSpans"), 0);
}

fn coordinates(doc: &Doc) -> Vec<String> {
    (0..doc.len("/positions"))
        .map(|index| {
            format!(
                "{}.{}.{}/{}",
                doc.s(&format!("/positions/{index}/coordinate/bar")),
                doc.s(&format!("/positions/{index}/coordinate/span")),
                doc.s(&format!("/positions/{index}/coordinate/fraction/numerator")),
                doc.s(&format!(
                    "/positions/{index}/coordinate/fraction/denominator"
                )),
            )
        })
        .collect()
}

#[test]
fn worked_adjacent_windows_tile_across_the_join_under_both_assignment_rules() {
    for assign in ["time", "nearest-frame"] {
        let tail = format!(",{},\"assign\":\"{assign}\"", divisions(&[2]));
        let whole = ask(&worked(
            "window",
            &window_members("140000", "190000", &tail),
        ));
        let left = ask(&worked(
            "window",
            &window_members("140000", "165000", &tail),
        ));
        let right = ask(&worked(
            "window",
            &window_members("165000", "190000", &tail),
        ));
        expect_kind(&whole, "window-result");
        let mut joined = coordinates(&left);
        joined.extend(coordinates(&right));
        assert_eq!(coordinates(&whole).len(), 3, "{assign}");
        assert_eq!(joined, coordinates(&whole), "{assign}");
        // The join (164,571 3/7) is in the left window under both rules: its
        // nearest frame is 164,571, and its exact time is below 165,000.
        assert_eq!(coordinates(&left), ["2.2.1/2", "3.1.0/1"], "{assign}");
        assert_eq!(coordinates(&right), ["3.1.1/2"], "{assign}");
        for (first, end, expected) in [
            ("140000", "190000", "3"),
            ("140000", "165000", "2"),
            ("165000", "190000", "1"),
        ] {
            let counted = ask(&worked("count", &window_members(first, end, &tail)));
            assert_eq!(counted.s("/count"), expected, "{assign} {first}-{end}");
        }
    }
}

#[test]
fn worked_count_above_the_position_cap_has_two_runs_of_unavailable_spans() {
    // 240,001 ticks: four spans of 40,000 in segment 1's two bars, bars 3 and 4's
    // span 1, and the start of bar 5. In segment 2 spans 2 and 3 are 32,000 frames
    // (4/5 of a frame a step) so the division is unavailable there, from bar 3.
    let members = window_members("0", "388572", &format!(",{}", divisions(&[40_000])));
    let doc = ask(&worked("count", &members));
    expect_kind(&doc, "count-result");
    assert_eq!(doc.s("/count"), "240001");
    assert_eq!(doc.len("/unavailableSpans"), 2, "{}", shorten(&doc.text));
    for (index, span) in [(0, "2"), (1, "3")] {
        let base = format!("/unavailableSpans/{index}");
        assert_eq!(doc.s(&format!("{base}/division")), "40000");
        assert_eq!(doc.s(&format!("{base}/span")), span);
        assert_eq!(doc.s(&format!("{base}/firstBar")), "3");
        assert_eq!(doc.s(&format!("{base}/lastBar")), "4");
        assert_eq!(doc.s(&format!("{base}/framesPerStep/numerator")), "4");
        assert_eq!(doc.s(&format!("{base}/framesPerStep/denominator")), "5");
    }
}

#[test]
fn worked_a_span_is_judged_against_the_segment_of_its_bar() {
    // Bar 2 has two spans, bar 3 has three.
    let refused = ask(&worked("resolve", &resolve_members(&[point(2, 3, 0, 1)])));
    expect_error(
        &refused,
        "invalid-field",
        "allowed-range",
        Some("points[0].span"),
    );
    assert_eq!(refused.s("/message"), "Points[0] span must be from 1 to 2.");
    let accepted = ask(&worked("resolve", &resolve_members(&[point(3, 3, 0, 1)])));
    expect_kind(&accepted, "resolve-result");
    expect_point(
        &accepted,
        "/points/0",
        (3, 3, ("0", "1")),
        "244571",
        ("3", "7"),
    );
}

// ---------------------------------------------------------------------------
// (a) absent, empty and no-op maps
// ---------------------------------------------------------------------------

/// One valid request of each of the ten operations, on the unmapped worked
/// timeline, with `changes` inserted as given (empty for none).
fn ten(version: &str, changes: &str) -> Vec<(&'static str, String)> {
    let build = |operation: &'static str, members: String| {
        (
            operation,
            request(
                version,
                if operation == "grid" { "" } else { operation },
                WORKED,
                changes,
                &members,
            ),
        )
    };
    let two_bars = duration(2, "bars");
    vec![
        build(
            "grid",
            format!(r#""startBar":1,"barCount":3,{}"#, divisions(&[2, 5])),
        ),
        build(
            "resolve",
            format!(
                r#""points":[{},{}],{}"#,
                point(2, 2, 1, 2),
                point(3, 1, 0, 1),
                divisions(&[45_000])
            ),
        ),
        build(
            "reexpress",
            format!(
                r#""points":[{{"coordinate":{}}},{{"frame":"164571","remainder":{}}}],"sampleRates":[44100,96000]"#,
                point(2, 2, 1, 2),
                fr(3, 7)
            ),
        ),
        build(
            "locate",
            format!(
                r#""times":[{{"frame":"164571"}},{{"seconds":{}}}],{}"#,
                fr(5, 2),
                divisions(&[3])
            ),
        ),
        build(
            "offset",
            format!(
                r#""items":[{},{}],{}"#,
                offset_item(&point(2, 2, 1, 2), 1, "bars"),
                offset_item(&point(2, 2, 1, 2), 48_000, "frames"),
                divisions(&[45_000])
            ),
        ),
        build(
            "phase",
            format!(
                r#""cycleLength":{two_bars},"points":[{},{}]"#,
                instant(4, 1, 0, 1),
                instant(2, 2, 1, 2)
            ),
        ),
        build(
            "unphase",
            format!(
                r#""cycleLength":{two_bars},"items":[{{"cycle":"1","phase":{}}}],{}"#,
                fr(1, 2),
                divisions(&[45_000])
            ),
        ),
        build(
            "coincidence",
            format!(
                r#""cycleLengths":[{},{}],"count":2,{}"#,
                duration(3, "bars"),
                duration(4, "bars"),
                divisions(&[45_000])
            ),
        ),
        build(
            "window",
            window_members("0", "200000", &format!(",{}", divisions(&[2, 45_000]))),
        ),
        build(
            "count",
            window_members("0", "388572", &format!(",{}", divisions(&[45_000]))),
        ),
    ]
}

fn as_0_7(text: &str) -> String {
    text.replacen(r#""version":"0.6""#, r#""version":"0.7""#, 1)
}

#[test]
fn revised_a_omitted_and_empty_changes_give_the_0_6_answer_byte_for_byte() {
    let omitted = ten("0.7", "");
    let empty = ten("0.7", r#""changes":[]"#);
    let at_0_6 = ten("0.6", "");
    for (((operation, without), (_, with_empty)), (_, old)) in
        omitted.iter().zip(&empty).zip(&at_0_6)
    {
        let new = answer(without);
        assert!(
            new.starts_with(r#"{"kind":""#) && !new.starts_with(r#"{"kind":"error""#),
            "{operation}: {}",
            shorten(&new)
        );
        assert_eq!(answer(with_empty), new, "{operation}: empty list");
        assert_eq!(as_0_7(&answer(old)), new, "{operation}: the 0.6 answer");
    }
}

/// The members a no-op map is allowed to change (proposal 3.8, three families).
const NOOP_MAY_DIFFER: [&str; 8] = [
    "unavailableSpans",
    "periodFrames",
    "periodSeconds",
    "periodBars",
    "periodWholeNotes",
    "cycleFrames",
    "loopCycles",
    "loopFrames",
];

fn without_the_three_families(doc: &Doc) -> Json {
    match &doc.root {
        Json::Object(members) => Json::Object(
            members
                .iter()
                .filter(|(key, _)| !NOOP_MAY_DIFFER.contains(&key.as_str()))
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

#[test]
fn revised_a_a_no_op_map_keeps_every_timing_member() {
    let unmapped = ten("0.7", "");
    let mapped = ten("0.7", &noop_changes());
    for ((operation, without), (_, with)) in unmapped.iter().zip(&mapped) {
        let before = ask(without);
        let after = ask(with);
        assert!(!before.is_error(), "{operation}: {}", shorten(&before.text));
        assert!(!after.is_error(), "{operation}: {}", shorten(&after.text));
        assert_eq!(
            without_the_three_families(&after),
            without_the_three_families(&before),
            "{operation}"
        );
        if operation == &"reexpress" {
            assert_eq!(after.text, before.text, "reexpress has no such member");
        }
    }
}

#[test]
fn revised_a_a_no_op_map_scopes_unavailable_spans_to_the_reported_bars() {
    // 288,000/7 frames a span at 45,000 a division is 32/35 of a frame a step:
    // unavailable in both spans. Without a map the 0.6 list has two entries and no
    // bar range; with a map each entry gains the bar it was reported for.
    let members = format!(
        r#""points":[{}],{}"#,
        point(3, 1, 0, 1),
        divisions(&[45_000])
    );
    let without = ask(&plain("0.7", "resolve", &members));
    let with = ask(&request(
        "0.7",
        "resolve",
        WORKED,
        &noop_changes(),
        &members,
    ));
    for (span, index) in [("1", 0), ("2", 1)] {
        let base = format!("/unavailableSpans/{index}");
        assert_eq!(without.s(&format!("{base}/span")), span);
        assert_eq!(with.s(&format!("{base}/span")), span);
        for doc in [&without, &with] {
            assert_eq!(doc.s(&format!("{base}/division")), "45000");
            assert_eq!(doc.s(&format!("{base}/framesPerStep/numerator")), "32");
            assert_eq!(doc.s(&format!("{base}/framesPerStep/denominator")), "35");
        }
        assert!(!without.has(&format!("{base}/firstBar")));
        assert_eq!(with.s(&format!("{base}/firstBar")), "3");
        assert_eq!(with.s(&format!("{base}/lastBar")), "3");
    }
    assert_eq!(without.len("/unavailableSpans"), 2);
    assert_eq!(with.len("/unavailableSpans"), 2);
}

#[test]
fn revised_a_a_no_op_map_changes_the_coincidence_class_and_period_members() {
    let bars = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(3, "bars"),
        duration(4, "bars")
    );
    let without = ask(&plain("0.7", "coincidence", &bars));
    let with = ask(&request(
        "0.7",
        "coincidence",
        WORKED,
        &noop_changes(),
        &bars,
    ));
    // 12 bars = 6,912,000/7 frames = 144/7 seconds, reported in bars with a map.
    assert_eq!(without.s("/periodFrames/numerator"), "6912000");
    assert_eq!(without.s("/periodFrames/denominator"), "7");
    assert_eq!(without.s("/periodSeconds/numerator"), "144");
    assert!(!without.has("/periodBars"));
    assert_eq!(with.s("/periodBars/numerator"), "12");
    assert!(!with.has("/periodFrames") && !with.has("/periodSeconds"));
    assert_eq!(without.at("/points"), with.at("/points"));

    // A mix that 0.6 accepts is unit-mix once the request carries any change.
    let mixed = format!(
        r#""cycleLengths":[{},{}],"count":2"#,
        duration(3, "bars"),
        duration(2, "seconds")
    );
    assert!(!ask(&plain("0.7", "coincidence", &mixed)).is_error());
    let refused = ask(&request(
        "0.7",
        "coincidence",
        WORKED,
        &noop_changes(),
        &mixed,
    ));
    expect_error(
        &refused,
        "invalid-field",
        "unit-mix",
        Some("cycleLengths[1].unit"),
    );
}

#[test]
fn revised_a_a_no_op_map_reports_the_cycle_summary_only_for_elapsed_cycles() {
    let bars = format!(
        r#""cycleLength":{},"points":[{}]"#,
        duration(2, "bars"),
        instant(4, 1, 0, 1)
    );
    let frames = format!(
        r#""cycleLength":{},"points":[{}]"#,
        duration(48_000, "frames"),
        instant(4, 1, 0, 1)
    );
    let without = ask(&plain("0.7", "phase", &bars));
    let with = ask(&request("0.7", "phase", WORKED, &noop_changes(), &bars));
    assert!(without.has("/cycleFrames"), "{}", shorten(&without.text));
    assert!(!with.has("/cycleFrames"), "{}", shorten(&with.text));
    let without = ask(&plain("0.7", "phase", &frames));
    let with = ask(&request("0.7", "phase", WORKED, &noop_changes(), &frames));
    for member in ["/cycleFrames", "/loopCycles", "/loopFrames"] {
        assert!(without.has(member), "{}", shorten(&without.text));
        assert_eq!(with.at(member), without.at(member), "{member}");
    }
    let unphase = |cycle: &str| {
        format!(
            r#""cycleLength":{cycle},"items":[{{"cycle":"1","phase":{}}}]"#,
            fr(1, 2)
        )
    };
    let without = ask(&plain("0.7", "unphase", &unphase(&duration(2, "bars"))));
    let with = ask(&request(
        "0.7",
        "unphase",
        WORKED,
        &noop_changes(),
        &unphase(&duration(2, "bars")),
    ));
    for member in ["/cycleFrames", "/loopCycles", "/loopFrames"] {
        assert!(without.has(member), "{member}: {}", shorten(&without.text));
        assert!(!with.has(member), "{member}: {}", shorten(&with.text));
    }
}

// ---------------------------------------------------------------------------
// (b) `unavailableSpans` scope, operation by operation (proposal 3.7)
// ---------------------------------------------------------------------------

const SCOPE: &str = r#""tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":4"#;

fn scope_entry(bar: i64, tempo: &str) -> String {
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1]}}"#
    )
}

/// 120 BPM in bar 1 (8 frames a bar), 240 BPM in bars 2 to 5 (4 frames, so
/// division 2 is unavailable; the entry at bar 4 only splits the stretch), 120
/// again in bars 6 to 49, 240 from bar 50.
fn scope_changes() -> String {
    format!(
        r#""changes":[{},{},{},{}]"#,
        scope_entry(2, "240"),
        scope_entry(4, "240"),
        scope_entry(6, "120"),
        scope_entry(50, "240")
    )
}

fn scope(operation: &str, members: &str) -> Doc {
    ask(&request("0.7", operation, SCOPE, &scope_changes(), members))
}

type Run<'a> = (u32, &'a [u32], &'a [(i64, i64)], &'a str);

/// The expected `unavailableSpans` in the contract's order (division, span, first bar).
fn runs(parts: &[Run<'_>]) -> Vec<String> {
    let mut all = Vec::new();
    for (division, spans, ranges, step) in parts {
        for span in *spans {
            for (first, last) in *ranges {
                all.push((*division, *span, *first, *last, (*step).to_owned()));
            }
        }
    }
    all.sort_by_key(|entry| (entry.0, entry.1, entry.2));
    all.into_iter()
        .map(|(division, span, first, last, step)| {
            format!("{division}:{span}:{first}-{last}:{step}")
        })
        .collect()
}

fn listed(doc: &Doc) -> Vec<String> {
    (0..doc.len("/unavailableSpans"))
        .map(|index| {
            let base = format!("/unavailableSpans/{index}");
            format!(
                "{}:{}:{}-{}:{}/{}",
                doc.s(&format!("{base}/division")),
                doc.s(&format!("{base}/span")),
                doc.s(&format!("{base}/firstBar")),
                doc.s(&format!("{base}/lastBar")),
                doc.s(&format!("{base}/framesPerStep/numerator")),
                doc.s(&format!("{base}/framesPerStep/denominator")),
            )
        })
        .collect()
}

const ALL_SPANS: [u32; 4] = [1, 2, 3, 4];

#[test]
fn scope_grid_reports_every_bar_of_its_range_and_merges_runs_across_segments() {
    let doc = scope("grid", r#""startBar":2,"barCount":6,"divisions":[2]"#);
    expect_kind(&doc, "grid-result");
    // Bars 2 to 5 are one run although a segment starts at bar 4.
    assert_eq!(listed(&doc), runs(&[(2, &ALL_SPANS, &[(2, 5)], "1/2")]));
}

#[test]
fn scope_resolve_reports_the_bars_of_its_points_and_nothing_between() {
    let members = format!(
        r#""points":[{},{}],"divisions":[2]"#,
        point(2, 1, 0, 1),
        point(100, 1, 0, 1)
    );
    let doc = scope("resolve", &members);
    expect_kind(&doc, "resolve-result");
    assert_eq!(
        listed(&doc),
        runs(&[(2, &ALL_SPANS, &[(2, 2), (100, 100)], "1/2")])
    );
}

#[test]
fn scope_locate_reports_the_bar_of_each_located_time() {
    let doc = scope(
        "locate",
        &locate_members(&["13", "385"], r#","divisions":[2]"#),
    );
    expect_kind(&doc, "locate-result");
    expect_coordinate(&doc, "/located/0/point/coordinate", 3, 2, ("0", "1"));
    expect_coordinate(&doc, "/located/1/point/coordinate", 52, 2, ("0", "1"));
    assert_eq!(
        listed(&doc),
        runs(&[(2, &ALL_SPANS, &[(3, 3), (52, 52)], "1/2")])
    );
}

#[test]
fn scope_locate_also_reports_the_bar_of_the_nearest_tick() {
    // Frame 23 and 3/4 is in bar 5, where neither division is available; the
    // nearest tick is the start of bar 6 (frame 24), so bars 5 and 6 are reported.
    let members = r#""times":[{"frame":"23","remainder":{"numerator":"3","denominator":"4"}}],"divisions":[2,3]"#;
    let doc = scope("locate", members);
    expect_coordinate(&doc, "/located/0/point/coordinate", 5, 4, ("3", "4"));
    expect_coordinate(&doc, "/located/0/nearestTick/coordinate", 6, 1, ("0", "1"));
    assert_eq!(
        listed(&doc),
        runs(&[
            (2, &ALL_SPANS, &[(5, 5)], "1/2"),
            (3, &ALL_SPANS, &[(5, 5)], "1/3"),
            (3, &ALL_SPANS, &[(6, 6)], "2/3"),
        ])
    );
}

#[test]
fn scope_offset_reports_the_target_bars_not_the_origins() {
    // From bar 3 (unavailable) 10 bars on is bar 13 (available); from bar 1,
    // 98 bars on is bar 99. Only the targets count, and only bar 99 has entries.
    let members = format!(
        r#""items":[{},{}],"divisions":[2]"#,
        offset_item(&point(3, 1, 0, 1), 10, "bars"),
        offset_item(&point(1, 1, 0, 1), 98, "bars")
    );
    let doc = scope("offset", &members);
    expect_point(&doc, "/points/0", (13, 1, ("0", "1")), "80", ("0", "1"));
    expect_point(&doc, "/points/1", (99, 1, ("0", "1")), "572", ("0", "1"));
    assert_eq!(listed(&doc), runs(&[(2, &ALL_SPANS, &[(99, 99)], "1/2")]));
}

#[test]
fn scope_unphase_reports_the_bar_of_each_answered_point() {
    let members = format!(
        r#""cycleLength":{},"items":[{{"cycle":"1","phase":{}}},{{"cycle":"98","phase":{}}},{{"cycle":"20","phase":{}}}],"divisions":[2]"#,
        duration(1, "bars"),
        fr(0, 1),
        fr(0, 1),
        fr(0, 1)
    );
    let doc = scope("unphase", &members);
    expect_coordinate(&doc, "/points/0/coordinate", 2, 1, ("0", "1"));
    expect_coordinate(&doc, "/points/1/coordinate", 99, 1, ("0", "1"));
    expect_coordinate(&doc, "/points/2/coordinate", 21, 1, ("0", "1"));
    assert_eq!(
        listed(&doc),
        runs(&[(2, &ALL_SPANS, &[(2, 2), (99, 99)], "1/2")])
    );
}

#[test]
fn scope_coincidence_reports_the_anchor_and_each_returned_point() {
    // Every 2 bars from bar 1: bars 1, 3 and 5 (bar 4 is not reported, so bars 3
    // and 5 are two runs).
    let members = format!(
        r#""cycleLengths":[{}],"count":3,"divisions":[2]"#,
        duration(2, "bars")
    );
    let doc = scope("coincidence", &members);
    expect_kind(&doc, "coincidence-result");
    assert_eq!(
        listed(&doc),
        runs(&[(2, &ALL_SPANS, &[(3, 3), (5, 5)], "1/2")])
    );
    // With count 0 the anchor's bar alone is reported.
    let members = format!(
        r#""cycleLengths":[{}],"count":0,"anchor":{},"divisions":[2]"#,
        duration(2, "bars"),
        instant(3, 1, 0, 1)
    );
    let doc = scope("coincidence", &members);
    assert_eq!(doc.len("/points"), 0);
    assert_eq!(listed(&doc), runs(&[(2, &ALL_SPANS, &[(3, 3)], "1/2")]));
}

#[test]
fn scope_window_and_count_report_only_the_spans_they_touch() {
    for operation in ["window", "count"] {
        // Bars 3 and 4 whole: every span of both, one run.
        let doc = scope(
            operation,
            &window_members("12", "20", r#","divisions":[2]"#),
        );
        assert_eq!(
            listed(&doc),
            runs(&[(2, &ALL_SPANS, &[(3, 4)], "1/2")]),
            "{operation} bars 3 and 4"
        );
        // [13, 15) is inside bar 3: spans 2 and 3 only.
        let doc = scope(
            operation,
            &window_members("13", "15", r#","divisions":[2]"#),
        );
        assert_eq!(
            listed(&doc),
            runs(&[(2, &[2, 3], &[(3, 3)], "1/2")]),
            "{operation} inside bar 3"
        );
        // [20, 28) ends in bar 6, where division 2 is available: bar 5 alone.
        let doc = scope(
            operation,
            &window_members("20", "28", r#","divisions":[2]"#),
        );
        assert_eq!(
            listed(&doc),
            runs(&[(2, &ALL_SPANS, &[(5, 5)], "1/2")]),
            "{operation} across bars 5 and 6"
        );
        // An empty window reports none.
        let doc = scope(
            operation,
            &window_members("13", "13", r#","divisions":[2]"#),
        );
        assert_eq!(doc.len("/unavailableSpans"), 0, "{operation} empty");
    }
}

#[test]
fn scope_reexpress_and_phase_carry_no_unavailable_spans() {
    let reexpress = format!(
        r#""points":[{{"coordinate":{}}}],"sampleRates":[8]"#,
        point(3, 1, 0, 1)
    );
    let doc = scope("reexpress", &reexpress);
    expect_kind(&doc, "reexpress-result");
    assert!(!doc.has("/unavailableSpans"));
    let phase = format!(
        r#""cycleLength":{},"points":[{}]"#,
        duration(1, "bars"),
        instant(3, 1, 0, 1)
    );
    let doc = scope("phase", &phase);
    expect_kind(&doc, "phase-result");
    assert!(!doc.has("/unavailableSpans"));
}

// ---------------------------------------------------------------------------
// (c) the cap: `unavailable-entries`, 10,000 entries in one list
// ---------------------------------------------------------------------------
//
// Fifty divisions (1 to 50) and 1 Hz. Segment `k` of bars 1 to 7 has span
// length 7.5/tempo frames, below 1, so every division is unavailable in every
// span and every span of every segment is its own run (adjacent segments have
// different span lengths, so their runs never merge): 50 x (6 x 32 + 8) = 10,000
// entries. Bar 8 has one span of 49.67 frames, in which only division 50 is
// unavailable: one more entry, 10,001 in all. The bars start at frames 0, 12,
// 22, 30, 36, 41, 45 and 49 (integers), so a window ends exactly at a bar line.

const CAP: &str = r#""tempo":{"value":"20","note":"quarter"},"meter":{"numerator":32,"denominator":32},"beatGrouping":[1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1,1],"sampleRate":1"#;

fn cap_entry(bar: i64, tempo: &str, numerator: usize) -> String {
    let grouping = vec!["1"; numerator].join(",");
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":{numerator},"denominator":32}},"beatGrouping":[{grouping}]}}"#
    )
}

/// Bars 2 to 7 (tempo 24, 30, 40, 48, 60 with 32 spans, then 15 with 8 spans) and,
/// when asked, bar 8 (0.151 BPM, one span of 7500/151 frames).
fn cap_changes(with_bar_8: bool) -> String {
    let mut entries = vec![
        cap_entry(2, "24", 32),
        cap_entry(3, "30", 32),
        cap_entry(4, "40", 32),
        cap_entry(5, "48", 32),
        cap_entry(6, "60", 32),
        cap_entry(7, "15", 8),
    ];
    if with_bar_8 {
        entries.push(cap_entry(8, "0.151", 1));
    }
    format!(r#""changes":[{}]"#, entries.join(","))
}

fn fifty() -> String {
    let all: Vec<u32> = (1..=50).collect();
    divisions(&all)
}

fn cap(operation: &str, with_bar_8: bool, members: &str) -> Doc {
    ask(&request(
        "0.7",
        operation,
        CAP,
        &cap_changes(with_bar_8),
        members,
    ))
}

#[test]
fn cap_grid_10000_entries_are_answered_and_10001_are_refused() {
    let doc = cap(
        "grid",
        false,
        &format!(r#""startBar":1,"barCount":7,{}"#, fifty()),
    );
    expect_kind(&doc, "grid-result");
    assert_eq!(doc.len("/unavailableSpans"), 10_000);
    assert_eq!(doc.len("/positions"), 0);
    let doc = cap(
        "grid",
        true,
        &format!(r#""startBar":1,"barCount":8,{}"#, fifty()),
    );
    expect_unavailable_entries_refusal(&doc);
}

#[test]
fn cap_count_and_window_have_the_same_boundary() {
    for operation in ["count", "window"] {
        let at_the_cap = cap(
            operation,
            true,
            &window_members("0", "49", &format!(",{}", fifty())),
        );
        assert!(
            !at_the_cap.is_error(),
            "{operation}: {}",
            shorten(&at_the_cap.text)
        );
        assert_eq!(at_the_cap.len("/unavailableSpans"), 10_000, "{operation}");
        let beyond = cap(
            operation,
            true,
            &window_members("0", "50", &format!(",{}", fifty())),
        );
        expect_unavailable_entries_refusal(&beyond);
    }
}

fn cap_points(count: usize) -> Vec<String> {
    (1..=count as i64).map(|bar| point(bar, 1, 0, 1)).collect()
}

#[test]
fn cap_resolve_counts_the_entries_of_the_answered_bars() {
    let members =
        |count: usize| format!(r#""points":[{}],{}"#, cap_points(count).join(","), fifty());
    let doc = cap("resolve", true, &members(7));
    expect_kind(&doc, "resolve-result");
    assert_eq!(doc.len("/unavailableSpans"), 10_000);
    expect_unavailable_entries_refusal(&cap("resolve", true, &members(8)));
}

#[test]
fn cap_error_shape_has_no_field_and_a_suggestion() {
    let doc = cap(
        "grid",
        true,
        &format!(r#""startBar":1,"barCount":8,{}"#, fifty()),
    );
    expect_unavailable_entries_refusal(&doc);
    assert_eq!(doc.s("/code"), "limit-exceeded");
    assert!(!doc.has("/field"));
}

#[test]
fn cap_precedence_positions_beat_it_for_grid_and_window() {
    // The same 10,001 entries, and also far more than 200,000 ticks: bar 8 and
    // the bars after it hold 754 ticks each.
    let doc = cap(
        "grid",
        true,
        &format!(r#""startBar":1,"barCount":10000,{}"#, fifty()),
    );
    expect_limit(&doc, "positions", "200000", None);
    let doc = cap(
        "window",
        true,
        &window_members("0", "20000", &format!(",{}", fifty())),
    );
    expect_limit(&doc, "positions", "200000", None);
}

#[test]
fn cap_precedence_count_is_decided_after_the_endpoint() {
    // L = 7,574,954,899/151 frames, so the largest end is 50,165,265.
    let ok = cap(
        "count",
        true,
        &window_members("0", "50165265", &format!(",{}", fifty())),
    );
    expect_unavailable_entries_refusal(&ok);
    let beyond = cap(
        "count",
        true,
        &window_members("0", "50165266", &format!(",{}", fifty())),
    );
    expect_limit(
        &beyond,
        "bar-number",
        "1010000",
        Some("window.endFrameExclusive"),
    );
}

#[test]
fn cap_precedence_an_item_failure_beats_it_for_resolve() {
    let mut points = cap_points(8);
    points.push(point(1, 33, 0, 1));
    let members = format!(r#""points":[{}],{}"#, points.join(","), fifty());
    let doc = cap("resolve", true, &members);
    expect_error(
        &doc,
        "invalid-field",
        "allowed-range",
        Some("points[8].span"),
    );
}

#[test]
fn cap_precedence_an_item_failure_beats_it_for_offset() {
    let mut items: Vec<String> = (0..8)
        .map(|bars| offset_item(&point(1, 1, 0, 1), bars, "bars"))
        .collect();
    items.push(offset_item(&point(1_010_000, 1, 0, 1), 1, "bars"));
    let members = format!(r#""items":[{}],{}"#, items.join(","), fifty());
    let doc = cap("offset", true, &members);
    expect_limit(&doc, "bar-number", "1010000", Some("items[8].by"));
}

#[test]
fn cap_precedence_an_item_failure_beats_it_for_unphase() {
    let mut items: Vec<String> = (0..8)
        .map(|cycle| format!(r#"{{"cycle":"{cycle}","phase":{}}}"#, fr(0, 1)))
        .collect();
    items.push(format!(r#"{{"cycle":"2000000","phase":{}}}"#, fr(0, 1)));
    let members = format!(
        r#""cycleLength":{},"items":[{}],{}"#,
        duration(1, "bars"),
        items.join(","),
        fifty()
    );
    let doc = cap("unphase", true, &members);
    expect_limit(&doc, "bar-number", "1010000", Some("items[8].cycle"));
}

#[test]
fn cap_precedence_an_item_failure_beats_it_for_locate() {
    let doc = cap(
        "locate",
        true,
        &locate_members(
            &[
                "0",
                "12",
                "22",
                "30",
                "36",
                "41",
                "45",
                "49",
                "100000000000",
            ],
            &format!(",{}", fifty()),
        ),
    );
    expect_limit(&doc, "bar-number", "1010000", Some("times[8]"));
}

/// Eight segments 100,000 bars apart: the points of a 100,000-bar cycle fall one
/// in each, and four of them in the last one (bars 700,001 to 1,000,001, each its
/// own run because bars between are not reported): 10,004 entries.
fn wide_changes() -> String {
    let entries = [
        cap_entry(100_001, "24", 32),
        cap_entry(200_001, "30", 32),
        cap_entry(300_001, "40", 32),
        cap_entry(400_001, "48", 32),
        cap_entry(500_001, "60", 32),
        cap_entry(600_001, "15", 8),
        cap_entry(700_001, "0.151", 1),
    ];
    format!(r#""changes":[{}]"#, entries.join(","))
}

#[test]
fn cap_precedence_an_item_failure_beats_it_for_coincidence() {
    let members = |count: u32| {
        format!(
            r#""cycleLengths":[{}],"count":{count},{}"#,
            duration(100_000, "bars"),
            fifty()
        )
    };
    // Eleven points (bars 1 to 1,000,001) fill 10,004 entries: refused.
    let eleven = ask(&request(
        "0.7",
        "coincidence",
        CAP,
        &wide_changes(),
        &members(11),
    ));
    expect_unavailable_entries_refusal(&eleven);
    // The twelfth is in bar 1,100,001: that failure comes first.
    let twelve = ask(&request(
        "0.7",
        "coincidence",
        CAP,
        &wide_changes(),
        &members(12),
    ));
    expect_limit(&twelve, "bar-number", "1010000", Some("count"));
}

// ---------------------------------------------------------------------------
// (d) the last supported bar and the terminal window, against 0.6
// ---------------------------------------------------------------------------
//
// 140 BPM, 4/4, 48 kHz: a bar is 576,000/7 frames, so L = 1,010,000 bars =
// 581,760,000,000/7 = 83,108,571,428 4/7 frames. The terminal end by `time` is
// ceil(L) = 83,108,571,429 and by `nearest-frame` ceil(L + 1/2) = 83,108,571,430.

/// What a no-op map must answer for `members`: the 0.6 answer of the unmapped
/// request, with the version written 0.7.
fn same_as_0_6(operation: &str, members: &str) -> Doc {
    let mapped = answer(&request("0.7", operation, WORKED, &noop_changes(), members));
    let old = answer(&plain("0.6", operation, members));
    assert_eq!(mapped, as_0_7(&old), "{operation} {members}");
    Doc::parse(mapped)
}

#[test]
fn last_bar_a_no_op_map_has_the_0_6_end_of_the_timeline_and_the_0_6_refusal() {
    for (assign, last, beyond) in [
        ("time", "83108571429", "83108571430"),
        ("nearest-frame", "83108571430", "83108571431"),
    ] {
        let tail = format!(r#","assign":"{assign}""#);
        for operation in ["window", "count"] {
            let ok = same_as_0_6(operation, &window_members("83108571000", last, &tail));
            expect_kind(&ok, &format!("{operation}-result"));
            let refused = same_as_0_6(operation, &window_members("83108571000", beyond, &tail));
            expect_limit(
                &refused,
                "bar-number",
                "1010000",
                Some("window.endFrameExclusive"),
            );
        }
    }
}

#[test]
fn last_bar_a_no_op_map_has_the_0_6_floor() {
    // The lowest start by time is floor(-576,000,000/7) = -82,285,715.
    let ok = same_as_0_6("window", &window_members("-82285715", "-82285700", ""));
    expect_kind(&ok, "window-result");
    let refused = same_as_0_6("window", &window_members("-82285716", "-82285700", ""));
    expect_limit(&refused, "pre-roll-bars", "1000", Some("window.firstFrame"));
}

#[test]
fn last_bar_a_no_op_map_accepts_bar_1010000_and_refuses_bar_1010001() {
    let ok = same_as_0_6("resolve", &resolve_members(&[point(1_010_000, 2, 1, 2)]));
    expect_point(
        &ok,
        "/points/0",
        (1_010_000, 2, ("1", "2")),
        "83108550857",
        ("1", "7"),
    );
    let refused = same_as_0_6("resolve", &resolve_members(&[point(1_010_001, 1, 0, 1)]));
    expect_limit(&refused, "bar-number", "1010000", Some("points[0].bar"));

    // A located time: the last instant before L is in bar 1,010,000, L itself is not.
    let inside =
        r#""times":[{"frame":"83108571428","remainder":{"numerator":"3","denominator":"7"}}]"#;
    let ok = same_as_0_6("locate", inside);
    expect_coordinate(
        &ok,
        "/located/0/point/coordinate",
        1_010_000,
        2,
        ("287999", "288000"),
    );
    let at_l =
        r#""times":[{"frame":"83108571428","remainder":{"numerator":"4","denominator":"7"}}]"#;
    let refused = same_as_0_6("locate", at_l);
    expect_limit(&refused, "bar-number", "1010000", Some("times[0]"));

    // An offset target: half a bar on is bar 1,010,000 span 2, a whole bar on is bar 1,010,001.
    let target = |amount: i64, denominator: i64| {
        format!(
            r#""items":[{{"from":{},"by":{{"amount":{},"unit":"bars"}}}}]"#,
            point(1_010_000, 1, 0, 1),
            fr(amount, denominator)
        )
    };
    let ok = same_as_0_6("offset", &target(1, 2));
    expect_coordinate(&ok, "/points/0/coordinate", 1_010_000, 2, ("0", "1"));
    let refused = same_as_0_6("offset", &target(1, 1));
    expect_limit(&refused, "bar-number", "1010000", Some("items[0].by"));
}

fn change_at_the_last_bar() -> String {
    r#""changes":[{"at":{"bar":1010000},"tempo":{"value":"90","note":"quarter"},"meter":{"numerator":7,"denominator":8},"beatGrouping":[3,2,2]}]"#.to_owned()
}

#[test]
fn last_bar_a_change_at_bar_1010000_moves_the_end_of_the_timeline() {
    // The last bar is now 112,000 frames: L = 581,760,208,000/7 =
    // 83,108,601,142 6/7, so the largest ends are 83,108,601,143 (time) and
    // 83,108,601,144 (nearest-frame).
    for (assign, last, beyond) in [
        ("time", "83108601143", "83108601144"),
        ("nearest-frame", "83108601144", "83108601145"),
    ] {
        let tail = format!(r#","assign":"{assign}""#);
        let run = |end: &str| {
            ask(&request(
                "0.7",
                "count",
                WORKED,
                &change_at_the_last_bar(),
                &window_members("83108601000", end, &tail),
            ))
        };
        expect_kind(&run(last), "count-result");
        expect_limit(
            &run(beyond),
            "bar-number",
            "1010000",
            Some("window.endFrameExclusive"),
        );
    }
    // Without the change the same end is far beyond the timeline.
    let without = ask(&plain(
        "0.7",
        "count",
        &window_members("83108601000", "83108601143", ""),
    ));
    expect_limit(
        &without,
        "bar-number",
        "1010000",
        Some("window.endFrameExclusive"),
    );
}

#[test]
fn last_bar_a_change_at_bar_1010000_moves_the_last_located_time_and_its_spans() {
    let request_at = |members: &str| {
        ask(&request(
            "0.7",
            "locate",
            WORKED,
            &change_at_the_last_bar(),
            members,
        ))
    };
    let inside =
        r#""times":[{"frame":"83108601142","remainder":{"numerator":"5","denominator":"7"}}]"#;
    expect_coordinate(
        &request_at(inside),
        "/located/0/point/coordinate",
        1_010_000,
        3,
        ("223999", "224000"),
    );
    let at_l =
        r#""times":[{"frame":"83108601142","remainder":{"numerator":"6","denominator":"7"}}]"#;
    expect_limit(&request_at(at_l), "bar-number", "1010000", Some("times[0]"));

    // The last bar has three spans with the change, two without.
    let span = |changes: &str, span: u32| {
        ask(&request(
            "0.7",
            "resolve",
            WORKED,
            changes,
            &resolve_members(&[point(1_010_000, span, 0, 1)]),
        ))
    };
    expect_point(
        &span(&change_at_the_last_bar(), 3),
        "/points/0",
        (1_010_000, 3, ("0", "1")),
        "83108569142",
        ("6", "7"),
    );
    expect_error(
        &span(&change_at_the_last_bar(), 4),
        "invalid-field",
        "allowed-range",
        Some("points[0].span"),
    );
    expect_error(
        &span("", 3),
        "invalid-field",
        "allowed-range",
        Some("points[0].span"),
    );
}

// ---------------------------------------------------------------------------
// (d) the accumulated remainder
// ---------------------------------------------------------------------------

fn tempo_entry(bar: i64, tempo: &str) -> String {
    format!(
        r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{tempo}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1]}}"#
    )
}

fn tempo_timeline(first: &str) -> String {
    format!(
        r#""tempo":{{"value":"{first}","note":"quarter"}},"meter":{{"numerator":4,"denominator":4}},"beatGrouping":[1,1,1,1],"sampleRate":48000"#
    )
}

#[test]
fn remainder_a_16_segment_map_of_small_tempos_stays_representable() {
    // Bar 17 is the exact sum of 16 bars at 7, 11, 13, ... 67 BPM; the
    // denominator is the product of the 16 primes (about 2.6e23).
    let tempos = [
        "7", "11", "13", "17", "19", "23", "29", "31", "37", "41", "43", "47", "53", "59", "61",
        "67",
    ];
    let entries: Vec<String> = tempos
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, tempo)| tempo_entry(index as i64 + 1, tempo))
        .collect();
    let changes = format!(r#""changes":[{}]"#, entries.join(","));
    let timeline = tempo_timeline(tempos[0]);
    let doc = ask(&request(
        "0.7",
        "resolve",
        &timeline,
        &changes,
        &resolve_members(&[point(17, 1, 0, 1)]),
    ));
    expect_kind(&doc, "resolve-result");
    expect_time(
        &doc,
        "/points/0/time",
        "8011573",
        ("94666581115198939016381", "261944051702675568529303"),
    );
    assert_eq!(
        doc.s("/points/0/elapsedSeconds/numerator"),
        "43720499724965431828915680"
    );
    assert_eq!(
        doc.s("/points/0/elapsedSeconds/denominator"),
        "261944051702675568529303"
    );
}

#[test]
fn remainder_four_coprime_12_digit_tempos_refuse_the_fifth_bar_start_only() {
    // Primes just below 10^12. Bar 4 is the sum of three bars (denominator about
    // 1e36, below 2^127 - 1); bar 5 adds a fourth prime (about 1e48).
    let primes = [
        "999999999989",
        "999999999961",
        "999999999959",
        "999999999937",
    ];
    let ratio = |prime: &str| format!("{prime}/1");
    let entries: Vec<String> = primes
        .iter()
        .enumerate()
        .skip(1)
        .map(|(index, prime)| tempo_entry(index as i64 + 1, &ratio(prime)))
        .collect();
    let changes = format!(r#""changes":[{}]"#, entries.join(","));
    let timeline = tempo_timeline(&ratio(primes[0]));
    let at = |bar: i64| {
        ask(&request(
            "0.7",
            "resolve",
            &timeline,
            &changes,
            &resolve_members(&[point(bar, 1, 0, 1)]),
        ))
    };
    let fourth = at(4);
    expect_kind(&fourth, "resolve-result");
    expect_time(
        &fourth,
        "/points/0/time",
        "0",
        (
            "34559999997903360000028558080000",
            "999999999909000000002478999999982411",
        ),
    );
    let fifth = at(5);
    assert!(fifth.is_error(), "{}", shorten(&fifth.text));
    assert_eq!(fifth.s("/code"), "unrepresentable-value");
    assert_eq!(fifth.s("/rule"), "exact-value-bound");
    assert_eq!(fifth.s("/limit/name"), "exact-integer-magnitude");
    assert_eq!(fifth.s("/field"), "points[0]");
}

/// One bar per segment; bar `b` runs at (1000 + b - 1) / 10 BPM, written with one decimal,
/// so bar 1 is 100.0 and bar 2 is 100.1. Bar `b` is 115,200,000 / (1000 + b - 1) frames long.
fn one_decimal_tempo(bar: i64) -> String {
    let tenths = 1000 + bar - 1;
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// Resolves the starts of bars 1 to `last` on the one-decimal map of `segments` bars.
fn one_decimal_starts(segments: i64, last: i64) -> Doc {
    let entries: Vec<String> = (2..=segments)
        .map(|bar| tempo_entry(bar, &one_decimal_tempo(bar)))
        .collect();
    let changes = format!(r#""changes":[{}]"#, entries.join(","));
    let points: Vec<String> = (1..=last).map(|bar| point(bar, 1, 0, 1)).collect();
    ask(&request(
        "0.7",
        "resolve",
        &tempo_timeline(&one_decimal_tempo(1)),
        &changes,
        &resolve_members(&points),
    ))
}

// The expected values come from `remainder-threshold.py` in the intent record, which
// sums the bar lengths with Python fractions. The 256-change limit bounds the input
// only: where the exact-value refusal begins depends on the tempo sequence. Distinct
// tempos multiply the denominator of every later bar start, so this map of all-distinct
// one-decimal tempos refuses at bar 19, far below 256 segments. No fixture file is
// involved.
#[test]
fn remainder_one_decimal_distinct_tempos_stay_exact_to_bar_18() {
    let doc = one_decimal_starts(20, 18);
    expect_kind(&doc, "resolve-result");
    expect_time(&doc, "/points/0/time", "0", ("0", "1"));
    expect_time(&doc, "/points/1/time", "115200", ("0", "1"));
    expect_time(&doc, "/points/2/time", "230284", ("916", "1001"));
    expect_time(
        &doc,
        "/points/17/time",
        "1942903",
        (
            "1979211884729566960981078405293197",
            "54716997078831807715005144643209701",
        ),
    );
    assert_eq!(
        doc.s("/points/17/elapsedSeconds/numerator"),
        "33221818673332950135773000476188894686"
    );
    assert_eq!(
        doc.s("/points/17/elapsedSeconds/denominator"),
        "820754956182477115725077169648145515"
    );
}

#[test]
fn remainder_one_decimal_distinct_tempos_refuse_bar_19_at_its_point() {
    let doc = one_decimal_starts(20, 19);
    expect_error(
        &doc,
        "unrepresentable-value",
        "exact-value-bound",
        Some("points[18]"),
    );
    assert_eq!(doc.s("/limit/name"), "exact-integer-magnitude");
}

#[test]
fn remainder_a_256_change_map_of_two_repeating_tempos_stays_exact_at_bar_257() {
    // Bars alternate 100.0 and 100.1, so the denominator never grows past 1001 and
    // the full 256 changes are usable. Bar 257 starts after 128 bars of each.
    let entries: Vec<String> = (2..=257)
        .map(|bar| tempo_entry(bar, if bar % 2 == 0 { "100.1" } else { "100.0" }))
        .collect();
    assert_eq!(entries.len(), 256);
    let changes = format!(r#""changes":[{}]"#, entries.join(","));
    let doc = ask(&request(
        "0.7",
        "resolve",
        &tempo_timeline("100.0"),
        &changes,
        &resolve_members(&[point(257, 1, 0, 1)]),
    ));
    expect_kind(&doc, "resolve-result");
    expect_time(&doc, "/points/0/time", "29476469", ("131", "1001"));
    assert_eq!(doc.s("/points/0/elapsedSeconds/numerator"), "3073536");
    assert_eq!(doc.s("/points/0/elapsedSeconds/denominator"), "5005");
}

// ---------------------------------------------------------------------------
// (d) a 256-change map answered at its far end
// ---------------------------------------------------------------------------

/// Three shapes in turn, all with whole-frame bars at 48 kHz: 120 BPM 4/4 (a bar
/// is 96,000 frames, spans of 24,000), 100 BPM 3/4 (86,400; 28,800) and 150 BPM
/// 6/8 grouped 3+3 (57,600; 28,800).
struct Shape {
    tempo: &'static str,
    numerator: u32,
    denominator: u32,
    grouping: &'static [u32],
    span_frames: &'static [i128],
}

const SHAPES: [Shape; 3] = [
    Shape {
        tempo: "120",
        numerator: 4,
        denominator: 4,
        grouping: &[1, 1, 1, 1],
        span_frames: &[24_000, 24_000, 24_000, 24_000],
    },
    Shape {
        tempo: "100",
        numerator: 3,
        denominator: 4,
        grouping: &[1, 1, 1],
        span_frames: &[28_800, 28_800, 28_800],
    },
    Shape {
        tempo: "150",
        numerator: 6,
        denominator: 8,
        grouping: &[3, 3],
        span_frames: &[28_800, 28_800],
    },
];

/// Segment 1: 80 BPM, 4/4 grouped 2+2 (spans of 72,000 frames).
const FAR_TOP: &str = r#""tempo":{"value":"80","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[2,2],"sampleRate":48000"#;

/// 200 changes 3,900 bars apart from bar 3,000, then 56 at 10-bar steps from bar
/// 1,008,900 (so the window below crosses about 30 boundaries).
fn far_bars() -> Vec<i64> {
    (0..256)
        .map(|index: i64| {
            if index < 200 {
                3_000 + 3_900 * index
            } else {
                1_008_900 + 10 * (index - 200)
            }
        })
        .collect()
}

fn far_changes() -> String {
    let entries: Vec<String> = far_bars()
        .iter()
        .enumerate()
        .map(|(index, bar)| {
            let shape = &SHAPES[index % 3];
            let grouping: Vec<String> = shape.grouping.iter().map(u32::to_string).collect();
            format!(
                r#"{{"at":{{"bar":{bar}}},"tempo":{{"value":"{}","note":"quarter"}},"meter":{{"numerator":{},"denominator":{}}},"beatGrouping":[{}]}}"#,
                shape.tempo,
                shape.numerator,
                shape.denominator,
                grouping.join(",")
            )
        })
        .collect();
    format!(r#""changes":[{}]"#, entries.join(","))
}

/// The bars as (first bar, span lengths in frames) of segment 1 then each change.
fn far_segments() -> Vec<(i64, Vec<i128>)> {
    let mut segments = vec![(1, vec![72_000, 72_000])];
    for (index, bar) in far_bars().iter().enumerate() {
        segments.push((*bar, SHAPES[index % 3].span_frames.to_vec()));
    }
    segments
}

/// The start of a bar and its spans, by walking the segments (the test's own
/// arithmetic; the engine under test must not walk bars).
fn far_bar(bar: i64) -> (i128, Vec<i128>) {
    let segments = far_segments();
    let mut start = 0_i128;
    for (index, (first, spans)) in segments.iter().enumerate() {
        let bar_length: i128 = spans.iter().sum();
        let next = segments
            .get(index + 1)
            .map_or(i64::MAX, |segment| segment.0);
        if bar < next {
            return (start + i128::from(bar - first) * bar_length, spans.clone());
        }
        start += i128::from(next - first) * bar_length;
    }
    unreachable!("the last segment has no end")
}

/// Ticks of division 3 (every third of a span) in [low, high) over the bars
/// between, as (bar, span number from 1, numerator of the third, frame).
fn far_ticks(
    low: i128,
    high: i128,
    first_bar: i64,
    last_bar: i64,
) -> Vec<(i64, usize, i128, i128)> {
    let mut ticks = Vec::new();
    for bar in first_bar..=last_bar {
        let (start, spans) = far_bar(bar);
        let mut span_start = start;
        for (index, length) in spans.iter().enumerate() {
            for third in 0..3_i128 {
                // The frame is exact because every span here is a multiple of 3.
                let frame = span_start + length * third / 3;
                if low <= frame && frame < high {
                    ticks.push((bar, index + 1, third, frame));
                }
            }
            span_start += length;
        }
    }
    ticks
}

#[test]
fn guard_far_end_expected_values_match_the_independent_model() {
    // Checked against the Python model: bar starts and the count in the window.
    assert_eq!(far_bar(1_009_000).0, 82_444_752_000);
    assert_eq!(far_bar(1_009_300).0, 82_468_752_000);
    let low = far_bar(1_009_000).0 + 5;
    let high = far_bar(1_009_300).0 + 11;
    let ticks = far_ticks(low, high, 1_009_000, 1_009_300);
    assert_eq!(ticks.len(), 2_700);
    assert_eq!(ticks[0], (1_009_000, 1, 1, 82_444_760_000));
}

#[test]
fn far_end_count_and_window_of_a_256_change_map_are_exact() {
    let low = far_bar(1_009_000).0 + 5;
    let high = far_bar(1_009_300).0 + 11;
    let expected = far_ticks(low, high, 1_009_000, 1_009_300);
    let members = window_members(
        &low.to_string(),
        &high.to_string(),
        &format!(",{}", divisions(&[3])),
    );
    let started = Instant::now();
    let counted = ask(&request("0.7", "count", FAR_TOP, &far_changes(), &members));
    let listed = ask(&request("0.7", "window", FAR_TOP, &far_changes(), &members));
    let elapsed = started.elapsed();
    expect_kind(&counted, "count-result");
    assert_eq!(counted.s("/count"), expected.len().to_string());
    expect_kind(&listed, "window-result");
    assert_eq!(listed.len("/positions"), expected.len());
    let (bar, span, third, frame) = expected[0];
    expect_point(
        &listed,
        "/positions/0",
        (bar, span as u32, (&third.to_string(), "3")),
        &frame.to_string(),
        ("0", "1"),
    );
    assert!(
        elapsed < Duration::from_secs(20),
        "the far end took {elapsed:?}: the segment must be found by search"
    );
}

#[test]
fn guard_the_256_changes_limit_is_the_documented_one() {
    assert_eq!(far_bars().len(), 256);
}
