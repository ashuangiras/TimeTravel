//! The U1 compatibility test (BR6.4, BR6.5, NFR10.5).
//!
//! `fixtures/compat/` records what the **unchanged U1 build** (`main` at
//! `17bf5b0`) returned: the four groups it answered (one bar and two bars, each
//! with `frameRounding` omitted and with `nearest`, which adds `nearestFrame` and
//! so is a separate case), the outcome class of every kind of seeded variant, and
//! the digests of the four success fixtures. This test regenerates the same
//! variants with the very generator that made the observation (its source is
//! included below, so the engine crate gains no dependency on the measurement
//! crate) and runs them through U2:
//!
//! * every variant that reduces to a group's case gets **byte-for-byte** the
//!   group's answer, and the first one that does not is named;
//! * a variant U1 refused keeps its observed outcome class (code, field, rule and
//!   limit name), except that U1's `not-yet-supported` is superseded on purpose
//!   (BR6.1): U2 never returns it, and each such variant gets a result or a more
//!   specific error;
//! * the four success fixtures are frozen by their SHA-256 digests;
//! * the two limit regressions (tempo `0000000120` and the 65-entry division list)
//!   and the three nesting-depth fixtures are unchanged and give the same errors.
//!
//! Run with `-- --nocapture` to see the table of superseded variants.

#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_sha256.rs"]
mod compat_sha256;
#[allow(dead_code)]
#[path = "../../timetravel-measure/src/compat_variants.rs"]
mod compat_variants;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{
    Answer, ContractError, ErrorCode, GridResult, Outcome, decode_request, encode_outcome,
};
use timetravel_engine::api::{answer_any_encoded, answer_encoded};

use compat_sha256::sha256_hex;
use compat_variants::{GENERATOR_VERSION, GROUPS, Intent, Kind, SEED, generate};

// ---------------------------------------------------------------------------
// A minimal JSON reader for the compat files (the engine crate has no JSON
// dependency; only the contract crate reads JSON)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Json {
    Null,
    Bool,
    Number(String),
    Text(String),
    List(Vec<Json>),
    Object(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Self::Object(members) => members
                .iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value),
            _ => None,
        }
    }

    fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            other => panic!("not a string: {other:?}"),
        }
    }

    fn field(&self, key: &str) -> &Json {
        self.get(key)
            .unwrap_or_else(|| panic!("no member {key} in {self:?}"))
    }

    fn number(&self) -> usize {
        match self {
            Self::Number(text) => text.parse().expect("a whole number"),
            other => panic!("not a number: {other:?}"),
        }
    }

    fn list(&self) -> &[Json] {
        match self {
            Self::List(items) => items,
            other => panic!("not a list: {other:?}"),
        }
    }

    fn members(&self) -> &[(String, Json)] {
        match self {
            Self::Object(members) => members,
            other => panic!("not an object: {other:?}"),
        }
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn skip_space(&mut self) {
        while self.bytes.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn expect(&mut self, byte: u8) {
        self.skip_space();
        assert_eq!(self.bytes.get(self.at), Some(&byte), "at byte {}", self.at);
        self.at += 1;
    }

    fn value(&mut self) -> Json {
        self.skip_space();
        match self.bytes.get(self.at).copied() {
            Some(b'{') => {
                self.at += 1;
                let mut members = Vec::new();
                self.skip_space();
                if self.bytes.get(self.at) == Some(&b'}') {
                    self.at += 1;
                    return Json::Object(members);
                }
                loop {
                    self.skip_space();
                    let name = self.string();
                    self.expect(b':');
                    members.push((name, self.value()));
                    self.skip_space();
                    match self.bytes.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b'}') => {
                            self.at += 1;
                            return Json::Object(members);
                        }
                        other => panic!("unexpected {other:?} at byte {}", self.at),
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut items = Vec::new();
                self.skip_space();
                if self.bytes.get(self.at) == Some(&b']') {
                    self.at += 1;
                    return Json::List(items);
                }
                loop {
                    items.push(self.value());
                    self.skip_space();
                    match self.bytes.get(self.at) {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Json::List(items);
                        }
                        other => panic!("unexpected {other:?} at byte {}", self.at),
                    }
                }
            }
            Some(b'"') => Json::Text(self.string()),
            Some(b't') => self.word("true", Json::Bool),
            Some(b'f') => self.word("false", Json::Bool),
            Some(b'n') => self.word("null", Json::Null),
            Some(_) => {
                let start = self.at;
                while self.bytes.get(self.at).is_some_and(|b| {
                    b.is_ascii_digit() || matches!(b, b'-' | b'+' | b'.' | b'e' | b'E')
                }) {
                    self.at += 1;
                }
                Json::Number(String::from_utf8_lossy(&self.bytes[start..self.at]).into_owned())
            }
            None => panic!("unexpected end of the file"),
        }
    }

    fn word(&mut self, word: &str, value: Json) -> Json {
        assert!(self.bytes[self.at..].starts_with(word.as_bytes()));
        self.at += word.len();
        value
    }

    fn string(&mut self) -> String {
        assert_eq!(self.bytes.get(self.at), Some(&b'"'), "at byte {}", self.at);
        self.at += 1;
        let mut out: Vec<u8> = Vec::new();
        loop {
            let byte = self.bytes[self.at];
            self.at += 1;
            match byte {
                b'"' => return String::from_utf8(out).expect("UTF-8"),
                b'\\' => {
                    let escape = self.bytes[self.at];
                    self.at += 1;
                    match escape {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.bytes[self.at..self.at + 4])
                                .expect("hex digits");
                            self.at += 4;
                            let code = u32::from_str_radix(hex, 16).expect("hex digits");
                            let c = char::from_u32(code).expect("a scalar value");
                            out.extend_from_slice(c.to_string().as_bytes());
                        }
                        other => out.push(other), // \" \\ \/
                    }
                }
                other => out.push(other),
            }
        }
    }
}

fn parse(text: &str) -> Json {
    let mut reader = Reader {
        bytes: text.as_bytes(),
        at: 0,
    };
    let value = reader.value();
    reader.skip_space();
    assert_eq!(reader.at, text.len(), "trailing text after the document");
    value
}

// ---------------------------------------------------------------------------
// The recorded observation
// ---------------------------------------------------------------------------

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(relative: &str) -> String {
    fs::read_to_string(root().join(relative)).unwrap_or_else(|e| panic!("{relative}: {e}"))
}

struct Group {
    name: String,
    fixture: String,
    fixture_sha256: String,
    canonical_request: String,
    answer_sha256: String,
    answer_text: String,
}

fn groups() -> Vec<Group> {
    let document = parse(&read("fixtures/compat/groups.json"));
    document
        .field("groups")
        .list()
        .iter()
        .map(|group| Group {
            name: group.field("name").text().to_owned(),
            fixture: group.field("fixture").text().to_owned(),
            fixture_sha256: group.field("fixtureSha256").text().to_owned(),
            canonical_request: group.field("canonicalRequest").text().to_owned(),
            answer_sha256: group.field("answerSha256").text().to_owned(),
            answer_text: group.field("answerText").text().to_owned(),
        })
        .collect()
}

/// What U1 returned for one kind of variant.
struct Observed {
    group: String,
    kind: String,
    intent: String,
    count: usize,
    outcomes: BTreeMap<String, usize>,
    examples: BTreeMap<String, String>,
}

fn observations() -> Vec<Observed> {
    let document = parse(&read("fixtures/compat/variants.json"));
    document
        .field("kinds")
        .list()
        .iter()
        .map(|kind| Observed {
            group: kind.field("group").text().to_owned(),
            kind: kind.field("kind").text().to_owned(),
            intent: kind.field("intent").text().to_owned(),
            count: kind.field("count").number(),
            outcomes: kind
                .field("outcomes")
                .members()
                .iter()
                .map(|(class, n)| (class.clone(), n.number()))
                .collect(),
            examples: kind
                .get("firstRequestPerOutcome")
                .map(|examples| {
                    examples
                        .members()
                        .iter()
                        .map(|(class, request)| (class.clone(), request.text().to_owned()))
                        .collect()
                })
                .unwrap_or_default(),
        })
        .collect()
}

/// The class of an outcome, written as the observation wrote it.
fn classify(result: &Result<GridResult, ContractError>) -> String {
    match result {
        Ok(_) => "grid-result".to_owned(),
        Err(error) => {
            let mut class = format!("error:{}", error.code.as_str());
            if let Some(field) = &error.field {
                class.push_str(&format!(" field={field}"));
            }
            if let Some(rule) = &error.rule {
                class.push_str(&format!(" rule={rule}"));
            }
            if let Some(limit) = &error.limit {
                class.push_str(&format!(" limit={}", limit.name));
            }
            class
        }
    }
}

/// What a surface answers to a grid-shaped request: a grid result or an error.
type GridAnswer = fn(&[u8]) -> Result<GridResult, ContractError>;

/// The dispatcher (`answer_any_encoded`, the entry the command line tool and the
/// bridge run), seen as a grid answer. Every request of this file is a grid
/// request (or an error), so any other kind of result is a failure.
fn answer_dispatched(input: &[u8]) -> Result<GridResult, ContractError> {
    match answer_any_encoded(input)? {
        Answer::Grid(result) => Ok(result),
        other => panic!("the dispatcher answered a grid request with {other:?}"),
    }
}

fn is_superseded(class: &str) -> bool {
    class.starts_with("error:not-yet-supported")
}

/// The class U1 recorded for a well-formed version it did not support.
const UNSUPPORTED_VERSION_CLASS: &str = "error:unsupported-version";

/// Whether the answer is a grid result at contract version 0.2, which U1 did
/// not support.
fn is_answered_at_0_2(outcome: &Result<GridResult, ContractError>) -> bool {
    outcome.as_ref().is_ok_and(|result| result.version == "0.2")
}

/// Whether this is the one variant of a group that names the version `"0.2"`:
/// the first request of the kind `version-other`, which the generator renders
/// compactly with `version` as the first member. It is the only request whose
/// outcome may differ from U1's, because 0.2 is supported now.
fn is_the_version_0_2_variant(kind_name: &str, request: &str) -> bool {
    kind_name == "version-other" && request.starts_with(r#"{"version":"0.2","#)
}

/// The variants of every group exactly as the observation generated them, the
/// fixture's own request text first.
fn regenerated() -> Vec<(String, String, Kind)> {
    let groups = groups();
    let mut all = Vec::new();
    for (index, group) in GROUPS.iter().enumerate() {
        let record = &groups[index];
        assert_eq!(record.name, group.name(), "group {index}");
        let mut kinds = generate(*group, index as u64);
        kinds.insert(
            0,
            Kind {
                name: "canonical-as-in-the-fixture",
                intent: Intent::Equivalent,
                requests: vec![record.canonical_request.clone()],
            },
        );
        for kind in kinds {
            all.push((record.name.clone(), kind.name.to_owned(), kind));
        }
    }
    all
}

fn group_answer<'a>(groups: &'a [Group], name: &str) -> &'a Group {
    groups.iter().find(|g| g.name == name).expect("a group")
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[test]
fn compat_the_four_success_fixtures_are_frozen_by_their_digests() {
    let frozen = read("fixtures/compat/frozen-fixtures.sha256");
    let lines: Vec<&str> = frozen.lines().collect();
    assert_eq!(lines.len(), 4, "{frozen}");
    let groups = groups();
    for line in &lines {
        let (digest, path) = line.split_once("  ").expect("sha256sum format");
        let bytes = fs::read(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert_eq!(
            sha256_hex(&bytes),
            digest,
            "{path} was edited: a success fixture is frozen"
        );
        // The same digest is recorded with the group the fixture belongs to.
        let group = groups
            .iter()
            .find(|g| g.fixture == path)
            .unwrap_or_else(|| panic!("no group for {path}"));
        assert_eq!(group.fixture_sha256, digest, "{path}");
    }
    // The folder holds the four frozen files and nothing but recorded examples
    // beside them (BR1.1): every other file is a C4 grid fixture whose name is
    // its file name, whose request decodes and whose expectation is a result.
    // The recorded set itself is pinned by the model's regeneration check in
    // `reference_model.rs`; here only the four are frozen by digest.
    let listed: Vec<String> = lines
        .iter()
        .map(|l| l.rsplit('/').next().expect("a path").to_owned())
        .collect();
    assert_eq!(listed.len(), 4, "{listed:?}");
    let mut names_seen: Vec<String> = Vec::new();
    for entry in fs::read_dir(root().join("fixtures/grid")).expect("the folder") {
        let file_name = entry
            .expect("an entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        if listed.contains(&file_name) {
            continue;
        }
        let stem = file_name.strip_suffix(".json").unwrap_or_else(|| {
            panic!("{file_name}: only recorded examples (.json) may sit beside the four")
        });
        let fixture = parse_grid_fixture(&read(&format!("fixtures/grid/{file_name}")))
            .unwrap_or_else(|e| panic!("{file_name} is not a recorded example: {e:?}"));
        assert_eq!(
            fixture.name, stem,
            "{file_name}: the file name is the example name"
        );
        decode_request(fixture.request.as_bytes())
            .unwrap_or_else(|e| panic!("{file_name}: the request does not decode: {e:?}"));
        assert!(
            matches!(fixture.expected, Outcome::GridResult(_)),
            "{file_name}: a recorded example expects a result"
        );
        assert!(
            !names_seen.contains(&fixture.name),
            "{file_name}: a duplicate example name"
        );
        names_seen.push(fixture.name);
    }
}

#[test]
fn compat_each_group_gets_the_observed_u1_answer_byte_for_byte() {
    each_group_gets_the_observed_answer(answer_encoded);
}

#[test]
fn compat_each_group_gets_the_observed_u1_answer_byte_for_byte_through_the_dispatcher() {
    each_group_gets_the_observed_answer(answer_dispatched);
}

fn each_group_gets_the_observed_answer(answer: GridAnswer) {
    let groups = groups();
    assert_eq!(groups.len(), 4);
    for group in &groups {
        let outcome = answer(group.canonical_request.as_bytes());
        let text = encode_outcome(&outcome);
        assert_eq!(
            sha256_hex(text.as_bytes()),
            group.answer_sha256,
            "{}: the answer digest differs from the observed U1 answer",
            group.name
        );
        assert_eq!(
            text, group.answer_text,
            "{}: the answer text differs",
            group.name
        );
        assert_eq!(
            sha256_hex(group.answer_text.as_bytes()),
            group.answer_sha256
        );
    }
}

#[test]
fn compat_rounding_omitted_and_nearest_are_separate_cases_with_separate_answers() {
    let groups = groups();
    for (plain, rounded) in [
        ("one-bar-rounding-omitted", "one-bar-nearest"),
        ("two-bars-rounding-omitted", "two-bars-nearest"),
    ] {
        let (plain, rounded) = (group_answer(&groups, plain), group_answer(&groups, rounded));
        assert_ne!(plain.answer_sha256, rounded.answer_sha256);
        assert!(!plain.answer_text.contains("nearestFrame"));
        assert!(rounded.answer_text.contains("\"nearestFrame\""));
        assert!(
            rounded
                .canonical_request
                .contains("\"frameRounding\":\"nearest\"")
        );
        assert!(!plain.canonical_request.contains("frameRounding"));
    }
}

#[test]
fn compat_the_observation_names_the_generator_that_is_regenerated_here() {
    let document = parse(&read("fixtures/compat/variants.json"));
    let generator = document.field("generator");
    assert_eq!(
        generator.field("generatorVersion").number(),
        GENERATOR_VERSION as usize
    );
    assert_eq!(generator.field("seed").text(), format!("0x{SEED:016x}"));
    assert_eq!(
        document.field("observedOn").field("commit").text(),
        "17bf5b0"
    );
    // The regenerated variants have the recorded shape: the same kinds, in the
    // same order, with the same number of requests, 6,648 in all.
    let observed = observations();
    let regenerated = regenerated();
    assert_eq!(regenerated.len(), observed.len(), "the kinds differ");
    let mut total = 0;
    for ((group, kind, now), then) in regenerated.iter().zip(&observed) {
        assert_eq!(
            (group.as_str(), kind.as_str()),
            (then.group.as_str(), then.kind.as_str())
        );
        assert_eq!(now.intent.name(), then.intent, "{group}/{kind}");
        assert_eq!(now.requests.len(), then.count, "{group}/{kind}: the count");
        total += now.requests.len();
    }
    assert_eq!(
        total,
        document.field("summary").field("variants").number(),
        "the total number of variants"
    );
    assert_eq!(total, 6_648);
}

#[test]
fn compat_every_variant_that_reduces_to_a_group_gets_exactly_the_groups_answer() {
    every_equivalent_variant_gets_the_groups_answer(answer_encoded);
}

#[test]
fn compat_every_variant_that_reduces_to_a_group_gets_the_groups_answer_through_the_dispatcher() {
    every_equivalent_variant_gets_the_groups_answer(answer_dispatched);
}

fn every_equivalent_variant_gets_the_groups_answer(answer: GridAnswer) {
    let groups = groups();
    let mut compared = 0;
    for (group_name, kind_name, kind) in regenerated() {
        if kind.intent != Intent::Equivalent {
            continue;
        }
        let group = group_answer(&groups, &group_name);
        for request in &kind.requests {
            let outcome = answer(request.as_bytes());
            let text = encode_outcome(&outcome);
            assert!(
                text == group.answer_text,
                "the first differing request is in {group_name} / {kind_name}:\n{request}\n\
                 U2 answered {} (digest {}), U1's observed answer for the group has digest {}",
                classify(&outcome),
                sha256_hex(text.as_bytes()),
                group.answer_sha256
            );
            compared += 1;
        }
    }
    // 3,000 spellings and layouts per group at least.
    assert!(compared > 5_900, "{compared}");
}

#[test]
fn compat_refused_variants_keep_their_observed_outcome_and_not_yet_supported_is_superseded() {
    refused_variants_keep_their_observed_outcome(answer_encoded);
}

#[test]
fn compat_refused_variants_keep_their_observed_outcome_through_the_dispatcher() {
    // The same class assertions as above, on the entry the program and the
    // bridge run. The `99.0` variants stay in the unsupported-version class: the
    // class label does not depend on the list of supported versions.
    refused_variants_keep_their_observed_outcome(answer_dispatched);
}

fn refused_variants_keep_their_observed_outcome(answer_of: GridAnswer) {
    let groups = groups();
    let observed = observations();
    let mut superseded_total = 0;
    let mut table: BTreeMap<(String, String), usize> = BTreeMap::new();
    for ((group_name, kind_name, kind), then) in regenerated().iter().zip(&observed) {
        if kind.intent != Intent::Different {
            continue;
        }
        let group = group_answer(&groups, group_name);
        let mut now: BTreeMap<String, usize> = BTreeMap::new();
        let mut same_as_group = 0;
        // From contract 0.2 the version `"0.2"` is supported, so the one variant
        // that spells it is a grid request at 0.2 and is answered, where U1
        // refused it as `unsupported-version`. Every other variant keeps its class.
        let mut answered_at_0_2 = 0;
        for request in &kind.requests {
            let outcome = answer_of(request.as_bytes());
            let class = classify(&outcome);
            assert!(
                !is_superseded(&class),
                "{group_name} / {kind_name}: U2 returned not-yet-supported for\n{request}"
            );
            if outcome.is_ok() && encode_outcome(&outcome) == group.answer_text {
                same_as_group += 1;
            }
            let is_the_0_2_variant = is_the_version_0_2_variant(kind_name, request);
            if is_the_0_2_variant {
                assert!(
                    is_answered_at_0_2(&outcome),
                    "{group_name} / {kind_name}: the version 0.2 variant is not a 0.2 grid result:\n{request}"
                );
                answered_at_0_2 += 1;
            }
            assert!(
                is_the_0_2_variant || !is_answered_at_0_2(&outcome),
                "{group_name} / {kind_name}: a variant other than the version 0.2 one is now \
                 answered at 0.2:\n{request}"
            );
            *now.entry(class).or_insert(0) += 1;
        }
        // Exactly one variant of the kind `version-other` spells "0.2"; no other
        // kind has one.
        assert_eq!(
            answered_at_0_2,
            usize::from(kind_name == "version-other"),
            "{group_name} / {kind_name}"
        );
        // Every observed class other than the superseded one keeps at least as
        // many requests (a request that U1 refused with it is refused with it).
        let mut superseded = 0;
        for (class, &count) in &then.outcomes {
            if is_superseded(class) {
                superseded += count;
                continue;
            }
            let got = now.get(class).copied().unwrap_or(0);
            let now_supported = if class == UNSUPPORTED_VERSION_CLASS {
                answered_at_0_2
            } else {
                0
            };
            assert!(
                got + now_supported >= count,
                "{group_name} / {kind_name}: U1 gave {count} x {class}, U2 gives {got}\n\
                 U2's outcomes for the kind: {now:?}\nfirst request of the class: {}",
                then.examples
                    .get(class)
                    .map_or("(none recorded)", String::as_str)
            );
        }
        // A request U1 answered with a result still gets exactly that result.
        let results_then = then.outcomes.get("grid-result").copied().unwrap_or(0);
        assert!(
            same_as_group >= results_then,
            "{group_name} / {kind_name}: U1 answered {results_then} with the group's result, \
             U2 answers {same_as_group}"
        );
        // The first request of every observed class, checked one by one.
        for (class, request) in &then.examples {
            let answer = answer_of(request.as_bytes());
            let got = classify(&answer);
            if is_superseded(class) {
                assert!(!is_superseded(&got), "{request}");
                *table.entry((kind_name.clone(), got)).or_insert(0) += 1;
            } else if class == UNSUPPORTED_VERSION_CLASS
                && is_the_version_0_2_variant(kind_name, request)
            {
                // The `"0.2"` variant: a supported version now, answered as a
                // grid result at 0.2.
                assert!(
                    is_answered_at_0_2(&answer),
                    "{group_name} / {kind_name}: {request}"
                );
                assert_eq!(got, "grid-result", "{group_name} / {kind_name}: {request}");
            } else {
                assert_eq!(&got, class, "{group_name} / {kind_name}: {request}");
            }
        }
        superseded_total += superseded;
    }
    // The observation had 692 refusals among 6,648 variants; the superseded
    // ones are a part of them.
    assert!(superseded_total > 0);
    println!(
        "compat: variants U1 answered with not-yet-supported: {superseded_total} (all four groups)"
    );
    println!("compat: first example of each superseded kind, and what U2 returns:");
    for ((kind, class), n) in &table {
        println!("  {kind}: {class} (first examples: {n})");
    }
}

#[test]
fn compat_the_u1_limit_regressions_and_the_nesting_fixtures_are_unchanged_and_give_the_same_errors()
{
    // Digests of the files at 17bf5b0 (the files have not changed since).
    let cases: [(&str, &str, ErrorCode, &str); 5] = [
        (
            "limit-regression-tempo-0000000120",
            "06127701de2c8078432cd1eb7a1eabe87cb8683272052051adb2507269a2531a",
            ErrorCode::LimitExceeded,
            "error:limit-exceeded field=tempo.value limit=tempo-whole-digits",
        ),
        (
            "limit-regression-65-divisions",
            "205a2a2f94cf2cf57868268d1c2467ec3b233dfececa0948e36f63b7b06495bb",
            ErrorCode::LimitExceeded,
            "error:limit-exceeded field=divisions limit=divisions-per-request",
        ),
        (
            "nesting-depth-at-limit",
            "ba4ed3ecbd66e024d2b0c3ac0c9fc526581d0d254847b05c8052f1ed216714ea",
            ErrorCode::InvalidField,
            "error:invalid-field field=x rule=unknown-field",
        ),
        (
            "nesting-depth-over-limit",
            "5736ad250ebeb0b4baf4841bf8e6ffc1a5f886799549b2d589255a7ebdce80e4",
            ErrorCode::LimitExceeded,
            "error:limit-exceeded limit=json-nesting-depth",
        ),
        (
            "nesting-depth-invalid-json",
            "d4004e66b77c60066652e763b813983d9deb50138466a213d23ee2744d3d6be2",
            ErrorCode::MalformedRequest,
            "error:malformed-request rule=not-json",
        ),
    ];
    for (name, digest, code, class) in cases {
        let path = format!("fixtures/raw/{name}.json");
        let bytes = fs::read(root().join(&path)).expect("the fixture");
        assert_eq!(sha256_hex(&bytes), digest, "{path} was edited");
        let case = timetravel_contract::fixtures::parse_raw_input_case(
            std::str::from_utf8(&bytes).expect("text"),
        )
        .expect("a raw-input case");
        let outcome = answer_encoded(&case.input.to_bytes());
        let error = outcome.as_ref().expect_err(name);
        assert_eq!(error.code, code, "{name}");
        assert_eq!(&classify(&outcome), class, "{name}");
        assert_eq!(error, &case.expected, "{name}: the recorded error");
    }
}

#[test]
fn compat_the_65_entry_regression_never_matches_the_group_after_deduplication() {
    // 65 entries that reduce to {5, 6} are refused; the same list with 64
    // entries is the group's case and is answered with the group's result.
    let groups = groups();
    let group = group_answer(&groups, "one-bar-rounding-omitted");
    let request = |entries: usize| {
        let list = ["5", "6"]
            .iter()
            .cycle()
            .take(entries)
            .copied()
            .collect::<Vec<_>>()
            .join(",");
        group
            .canonical_request
            .replace("\"divisions\":[5,6]", &format!("\"divisions\":[{list}]"))
    };
    let at = answer_encoded(request(64).as_bytes());
    assert_eq!(encode_outcome(&at), group.answer_text);
    let beyond = answer_encoded(request(65).as_bytes());
    assert_eq!(
        classify(&beyond),
        "error:limit-exceeded field=divisions limit=divisions-per-request"
    );
}

#[test]
fn compat_a_tempo_that_reads_as_120_but_has_seven_whole_digits_is_refused() {
    let groups = groups();
    let group = group_answer(&groups, "one-bar-rounding-omitted");
    for (spelling, accepted) in [
        ("120", true),
        ("0120", true),
        ("000120", true),
        ("120.000000", true),
        ("000120.000000", true),
        ("0000120", false),
        ("0000000120", false),
        ("120.0000000", false),
    ] {
        let request = group
            .canonical_request
            .replace("\"value\":\"120\"", &format!("\"value\":\"{spelling}\""));
        let outcome = answer_encoded(request.as_bytes());
        if accepted {
            assert_eq!(encode_outcome(&outcome), group.answer_text, "{spelling}");
        } else {
            assert_eq!(
                outcome.as_ref().err().map(|e| e.code),
                Some(ErrorCode::LimitExceeded),
                "{spelling}"
            );
        }
    }
}
