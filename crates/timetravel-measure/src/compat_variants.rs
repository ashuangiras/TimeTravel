//! The seeded variant generator behind `compat_observe` (BR6.4, BR6.5).
//!
//! It lists requests that are spelled differently from the two cases U1
//! answered, so that the observation can record what the unchanged U1 build
//! returned for each. It has no dependency beyond the standard library and uses
//! a fixed seed, so a run always produces the same list in the same order.
//!
//! A request is built as a small ordered tree of raw JSON fragments
//! ([`Value`]), so a variant can change one field's spelling, drop a field,
//! repeat a key, reorder the members or change the white space without any
//! other change to the request.

/// The generator's identity, written into `variants.json`.
pub const GENERATOR_VERSION: u32 = 1;

/// The fixed seed ("TIMETRAV" in ASCII).
pub const SEED: u64 = 0x5449_4D45_5452_4156;

/// SplitMix64: a tiny, well-known generator with a fixed output for a seed.
pub struct Rng(u64);

impl Rng {
    pub const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `0..bound` (`bound` is at most a few hundred here, so the
    /// bias of the remainder is negligible and the result is reproducible).
    pub fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next_u64() % bound as u64).unwrap_or(0)
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for index in (1..items.len()).rev() {
            let other = self.below(index + 1);
            items.swap(index, other);
        }
    }
}

/// How a request is laid out as text. None of these changes a value.
#[derive(Clone, Copy)]
pub enum Style {
    Compact,
    Spaced,
    Pretty,
}

/// A request member: raw JSON text, or an object of ordered members. Repeated
/// keys are possible on purpose.
#[derive(Clone)]
pub enum Value {
    Raw(String),
    Object(Vec<(String, Value)>),
}

fn raw(text: &str) -> Value {
    Value::Raw(text.to_owned())
}

impl Value {
    pub fn render(&self, style: Style) -> String {
        self.render_at(style, 0)
    }

    fn render_at(&self, style: Style, depth: usize) -> String {
        let members = match self {
            Self::Raw(text) => return text.clone(),
            Self::Object(members) => members,
        };
        if members.is_empty() {
            return "{}".to_owned();
        }
        let parts: Vec<String> = members
            .iter()
            .map(|(key, value)| {
                let colon = match style {
                    Style::Compact => ":",
                    Style::Spaced | Style::Pretty => ": ",
                };
                format!("\"{key}\"{colon}{}", value.render_at(style, depth + 1))
            })
            .collect();
        match style {
            Style::Compact => format!("{{{}}}", parts.join(",")),
            Style::Spaced => format!("{{ {} }}", parts.join(", ")),
            Style::Pretty => {
                let inner = "  ".repeat(depth + 1);
                let outer = "  ".repeat(depth);
                let body = parts
                    .iter()
                    .map(|part| format!("{inner}{part}"))
                    .collect::<Vec<_>>()
                    .join(",\n");
                format!("{{\n{body}\n{outer}}}")
            }
        }
    }

    fn at_mut(&mut self, path: &[&str]) -> Option<&mut Self> {
        let mut current = self;
        for key in path {
            current = match current {
                Self::Object(members) => members
                    .iter_mut()
                    .find(|(name, _)| name == key)
                    .map(|(_, value)| value)?,
                Self::Raw(_) => return None,
            };
        }
        Some(current)
    }

    /// Replaces the member at `path`, or adds it at the end of its object.
    pub fn set(&mut self, path: &[&str], text: &str) {
        let Some((last, parent)) = path.split_last() else {
            return;
        };
        if let Some(Self::Object(members)) = self.at_mut(parent) {
            match members.iter_mut().find(|(name, _)| name == last) {
                Some((_, value)) => *value = raw(text),
                None => members.push(((*last).to_owned(), raw(text))),
            }
        }
    }

    /// Adds a member even when the key is already there (a repeated key).
    pub fn push(&mut self, parent: &[&str], key: &str, text: &str) {
        if let Some(Self::Object(members)) = self.at_mut(parent) {
            members.push((key.to_owned(), raw(text)));
        }
    }

    pub fn remove(&mut self, path: &[&str]) {
        let Some((last, parent)) = path.split_last() else {
            return;
        };
        if let Some(Self::Object(members)) = self.at_mut(parent) {
            members.retain(|(name, _)| name != last);
        }
    }

    pub fn shuffle_members(&mut self, parent: &[&str], rng: &mut Rng) {
        if let Some(Self::Object(members)) = self.at_mut(parent) {
            rng.shuffle(members);
        }
    }
}

/// The two cases U1 answered.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Case {
    OneBar,
    TwoBars,
}

/// Whether `frameRounding` is left out or written as `nearest`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rounding {
    Omitted,
    Nearest,
}

/// One of the four groups: a case with its rounding choice.
#[derive(Clone, Copy)]
pub struct Group {
    pub case: Case,
    pub rounding: Rounding,
}

pub const GROUPS: [Group; 4] = [
    Group {
        case: Case::OneBar,
        rounding: Rounding::Omitted,
    },
    Group {
        case: Case::OneBar,
        rounding: Rounding::Nearest,
    },
    Group {
        case: Case::TwoBars,
        rounding: Rounding::Omitted,
    },
    Group {
        case: Case::TwoBars,
        rounding: Rounding::Nearest,
    },
];

impl Group {
    pub const fn name(self) -> &'static str {
        match (self.case, self.rounding) {
            (Case::OneBar, Rounding::Omitted) => "one-bar-rounding-omitted",
            (Case::OneBar, Rounding::Nearest) => "one-bar-nearest",
            (Case::TwoBars, Rounding::Omitted) => "two-bars-rounding-omitted",
            (Case::TwoBars, Rounding::Nearest) => "two-bars-nearest",
        }
    }

    pub const fn fixture(self) -> &'static str {
        match (self.case, self.rounding) {
            (Case::OneBar, Rounding::Omitted) => "fixtures/grid/one-bar-divisions-5-6.json",
            (Case::OneBar, Rounding::Nearest) => "fixtures/grid/one-bar-divisions-5-6-nearest.json",
            (Case::TwoBars, Rounding::Omitted) => "fixtures/grid/two-bar-divisions-2-6.json",
            (Case::TwoBars, Rounding::Nearest) => {
                "fixtures/grid/two-bar-divisions-2-6-nearest.json"
            }
        }
    }

    pub const fn description(self) -> &'static str {
        match self.case {
            Case::OneBar => {
                "one bar at 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48000 Hz, start bar 1, divisions {5, 6}"
            }
            Case::TwoBars => {
                "two bars at 120 quarter-note BPM, 4/4 grouped 1+1+1+1, 48000 Hz, start bar 1, divisions {2, 3, 4, 5, 6}"
            }
        }
    }

    /// The set of divisions of the case, ascending.
    pub const fn divisions(self) -> &'static [u64] {
        match self.case {
            Case::OneBar => &[5, 6],
            Case::TwoBars => &[2, 3, 4, 5, 6],
        }
    }

    const fn bar_count(self) -> u64 {
        match self.case {
            Case::OneBar => 1,
            Case::TwoBars => 2,
        }
    }

    /// The canonical request with every field written explicitly, the dot as
    /// `false`, and `frameRounding` only for the `nearest` groups.
    pub fn canonical(self) -> Value {
        let mut members = vec![
            ("version".to_owned(), raw("\"0.1\"")),
            (
                "tempo".to_owned(),
                Value::Object(vec![
                    ("value".to_owned(), raw("\"120\"")),
                    ("note".to_owned(), raw("\"quarter\"")),
                    ("dotted".to_owned(), raw("false")),
                ]),
            ),
            (
                "meter".to_owned(),
                Value::Object(vec![
                    ("numerator".to_owned(), raw("4")),
                    ("denominator".to_owned(), raw("4")),
                ]),
            ),
            ("beatGrouping".to_owned(), raw("[1,1,1,1]")),
            ("sampleRate".to_owned(), raw("48000")),
            ("startBar".to_owned(), raw("1")),
            ("barCount".to_owned(), raw(&self.bar_count().to_string())),
            ("divisions".to_owned(), raw(&list(self.divisions()))),
        ];
        if self.rounding == Rounding::Nearest {
            members.push(("frameRounding".to_owned(), raw("\"nearest\"")));
        }
        Value::Object(members)
    }
}

fn list(values: &[u64]) -> String {
    let parts: Vec<String> = values.iter().map(ToString::to_string).collect();
    format!("[{}]", parts.join(","))
}

/// What a kind of variant is meant to be.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    /// Reduces to the group's case by BR6.4: U1 is expected to answer exactly
    /// as it answers the canonical request.
    Equivalent,
    /// Differs from the group's case (or breaks a rule): the observation
    /// records whatever U1 did.
    Different,
}

impl Intent {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Equivalent => "equivalent",
            Self::Different => "different",
        }
    }
}

/// One kind of variant and its request texts.
pub struct Kind {
    pub name: &'static str,
    pub intent: Intent,
    pub requests: Vec<String>,
}

fn kind(name: &'static str, intent: Intent, requests: Vec<String>) -> Kind {
    Kind {
        name,
        intent,
        requests,
    }
}

// ---------------------------------------------------------------------------
// Equivalent variants (BR6.4)
// ---------------------------------------------------------------------------

/// Every spelling of 120 within the digit limits of 6 whole and 6 decimal
/// digits: zero padding of the whole part (3 to 6 digits), then no decimal
/// point or a point with 1 to 6 zeros. 4 x 7 = 28 spellings, exhaustive.
fn tempo_spellings() -> Vec<String> {
    let mut spellings = Vec::new();
    for padding in 0..=3 {
        for decimals in 0..=6 {
            let mut text = format!("{}120", "0".repeat(padding));
            if decimals > 0 {
                text.push('.');
                text.push_str(&"0".repeat(decimals));
            }
            spellings.push(text);
        }
    }
    spellings
}

#[derive(Clone, Copy)]
enum Pattern {
    Cycle,
    ReverseCycle,
    Blocks,
    Seeded,
}

const PATTERNS: [Pattern; 4] = [
    Pattern::Cycle,
    Pattern::ReverseCycle,
    Pattern::Blocks,
    Pattern::Seeded,
];

/// A division list of `length` entries that contains every member of `set` at
/// least once, so it reduces to `set` (`length` is at least `set.len()`).
fn division_list(set: &[u64], length: usize, pattern: Pattern, rng: &mut Rng) -> Vec<u64> {
    let size = set.len();
    match pattern {
        Pattern::Cycle => (0..length).map(|i| set[i % size]).collect(),
        Pattern::ReverseCycle => (0..length).map(|i| set[size - 1 - (i % size)]).collect(),
        Pattern::Blocks => (0..length).map(|i| set[i * size / length]).collect(),
        Pattern::Seeded => {
            let mut values: Vec<u64> = set.to_vec();
            rng.shuffle(&mut values);
            while values.len() < length {
                values.push(set[rng.below(size)]);
            }
            rng.shuffle(&mut values);
            values
        }
    }
}

fn divisions_order_and_repeats(group: Group, rng: &mut Rng) -> Vec<String> {
    let set = group.divisions();
    let mut requests = Vec::new();
    for length in set.len()..=64 {
        for pattern in PATTERNS {
            let divisions = division_list(set, length, pattern, rng);
            let mut spec = group.canonical();
            spec.set(&["divisions"], &list(&divisions));
            requests.push(spec.render(Style::Compact));
        }
    }
    requests
}

fn formatting(group: Group, rng: &mut Rng) -> Vec<String> {
    let styles = [Style::Compact, Style::Spaced, Style::Pretty];
    let mut requests = Vec::new();
    for round in 0..200 {
        let mut spec = group.canonical();
        spec.shuffle_members(&[], rng);
        spec.shuffle_members(&["tempo"], rng);
        spec.shuffle_members(&["meter"], rng);
        requests.push(spec.render(styles[round % styles.len()]));
    }
    requests
}

fn document_whitespace(group: Group) -> Vec<String> {
    let text = group.canonical().render(Style::Compact);
    [" ", "\n", "\t", "\r\n", "  \n  "]
        .iter()
        .flat_map(|space| [format!("{space}{text}"), format!("{text}{space}")])
        .collect()
}

fn combined(group: Group, rng: &mut Rng) -> Vec<String> {
    let spellings = tempo_spellings();
    let set = group.divisions();
    let styles = [Style::Compact, Style::Spaced, Style::Pretty];
    let mut requests = Vec::new();
    for _ in 0..1000 {
        let mut spec = group.canonical();
        spec.set(
            &["tempo", "value"],
            &format!("\"{}\"", spellings[rng.below(spellings.len())]),
        );
        match rng.below(3) {
            0 => spec.remove(&["tempo", "dotted"]),
            1 => spec.set(&["tempo", "dotted"], "false"),
            _ => {}
        }
        let length = set.len() + rng.below(64 - set.len() + 1);
        let pattern = PATTERNS[rng.below(PATTERNS.len())];
        let divisions = division_list(set, length, pattern, rng);
        spec.set(&["divisions"], &list(&divisions));
        spec.shuffle_members(&[], rng);
        spec.shuffle_members(&["tempo"], rng);
        spec.shuffle_members(&["meter"], rng);
        requests.push(spec.render(styles[rng.below(styles.len())]));
    }
    requests
}

// ---------------------------------------------------------------------------
// Different or refused variants: the observation records what U1 did
// ---------------------------------------------------------------------------

/// One request per replacement text for the member at `path`.
fn replace_each(group: Group, path: &[&str], texts: &[&str]) -> Vec<String> {
    texts
        .iter()
        .map(|text| {
            let mut spec = group.canonical();
            spec.set(path, text);
            spec.render(Style::Compact)
        })
        .collect()
}

fn remove_each(group: Group) -> Vec<String> {
    let paths: [&[&str]; 12] = [
        &["version"],
        &["tempo"],
        &["tempo", "value"],
        &["tempo", "note"],
        &["meter"],
        &["meter", "numerator"],
        &["meter", "denominator"],
        &["beatGrouping"],
        &["sampleRate"],
        &["startBar"],
        &["barCount"],
        &["divisions"],
    ];
    paths
        .iter()
        .map(|path| {
            let mut spec = group.canonical();
            spec.remove(path);
            spec.render(Style::Compact)
        })
        .collect()
}

fn too_many_divisions(group: Group) -> Vec<String> {
    let mut rng = Rng::new(SEED);
    [65, 66, 100, 128]
        .iter()
        .flat_map(|length| {
            let mut requests = Vec::new();
            for pattern in [Pattern::Cycle, Pattern::Seeded] {
                let divisions = division_list(group.divisions(), *length, pattern, &mut rng);
                let mut spec = group.canonical();
                spec.set(&["divisions"], &list(&divisions));
                requests.push(spec.render(Style::Compact));
            }
            requests
        })
        .collect()
}

fn repeated_and_unknown(group: Group) -> (Vec<String>, Vec<String>) {
    let mut repeated = Vec::new();
    for (parent, key, text) in [
        (&[][..], "sampleRate", "48000"),
        (&[][..], "version", "\"0.1\""),
        (&["tempo"][..], "note", "\"quarter\""),
        (&["meter"][..], "numerator", "4"),
    ] {
        let mut spec = group.canonical();
        spec.push(parent, key, text);
        repeated.push(spec.render(Style::Compact));
    }
    let mut unknown = Vec::new();
    for (parent, key, text) in [
        (&[][..], "extra", "1"),
        (&[][..], "swing", "0"),
        (&["tempo"][..], "unit", "\"bpm\""),
        (&["meter"][..], "label", "\"common\""),
    ] {
        let mut spec = group.canonical();
        spec.push(parent, key, text);
        unknown.push(spec.render(Style::Compact));
    }
    (repeated, unknown)
}

fn document_level(group: Group) -> Vec<String> {
    let text = group.canonical().render(Style::Compact);
    vec![
        String::new(),
        " ".to_owned(),
        "{".to_owned(),
        "{}".to_owned(),
        "[]".to_owned(),
        "null".to_owned(),
        "\"text\"".to_owned(),
        format!("{text}x"),
        format!("{text}{text}"),
        format!("\u{feff}{text}"),
    ]
}

fn refused_kinds(group: Group) -> Vec<Kind> {
    use Intent::Different;
    let other_bar_counts: Vec<&str> = ["1", "2", "3", "4", "10000", "10001", "0"]
        .into_iter()
        .filter(|text| *text != group.bar_count().to_string())
        .collect();
    let (repeated, unknown) = repeated_and_unknown(group);
    vec![
        kind(
            "tempo-whole-digits-above-6",
            Different,
            replace_each(
                group,
                &["tempo", "value"],
                &[
                    "\"0000000120\"",
                    "\"0000120\"",
                    "\"1234567\"",
                    "\"00000000120\"",
                    "\"0000000120.0\"",
                ],
            ),
        ),
        kind(
            "tempo-decimal-digits-above-6",
            Different,
            replace_each(
                group,
                &["tempo", "value"],
                &["\"120.0000000\"", "\"120.00000001\"", "\"120.1234567\""],
            ),
        ),
        kind(
            "tempo-other-value",
            Different,
            replace_each(
                group,
                &["tempo", "value"],
                &[
                    "\"121\"",
                    "\"119.999999\"",
                    "\"120.000001\"",
                    "\"120.5\"",
                    "\"60\"",
                    "\"240\"",
                    "\"0\"",
                    "\"1\"",
                    "\"0.5\"",
                    "\"999999.999999\"",
                    "\"0000121\"",
                ],
            ),
        ),
        kind(
            "tempo-malformed-text",
            Different,
            replace_each(
                group,
                &["tempo", "value"],
                &[
                    "\" 120\"",
                    "\"120 \"",
                    "\"\"",
                    "\"120.\"",
                    "\".5\"",
                    "\"+120\"",
                    "\"-120\"",
                    "\"1e2\"",
                    "\"abc\"",
                    "\"1,20\"",
                    "\"1_20\"",
                    "\"１２０\"",
                    "\"0x78\"",
                    "\"120\\n\"",
                ],
            ),
        ),
        kind(
            "tempo-value-wrong-type",
            Different,
            replace_each(
                group,
                &["tempo", "value"],
                &["120", "120.0", "null", "true", "[\"120\"]"],
            ),
        ),
        kind(
            "tempo-dotted-true-or-wrong-type",
            Different,
            replace_each(
                group,
                &["tempo", "dotted"],
                &["true", "\"false\"", "0", "null"],
            ),
        ),
        kind(
            "tempo-note-other",
            Different,
            replace_each(
                group,
                &["tempo", "note"],
                &[
                    "\"half\"",
                    "\"eighth\"",
                    "\"whole\"",
                    "\"sixteenth\"",
                    "\"thirty-second\"",
                    "\"Quarter\"",
                    "\"quarter \"",
                    "\"\"",
                    "4",
                ],
            ),
        ),
        kind(
            "meter-other",
            Different,
            [
                ("numerator", "3"),
                ("numerator", "6"),
                ("numerator", "1"),
                ("numerator", "32"),
                ("numerator", "33"),
                ("denominator", "8"),
                ("denominator", "2"),
                ("denominator", "1"),
                ("denominator", "3"),
                ("denominator", "64"),
            ]
            .iter()
            .flat_map(|(field, text)| replace_each(group, &["meter", *field], &[*text]))
            .collect(),
        ),
        kind(
            "whole-number-spelling",
            Different,
            ["4.0", "4e0", "\"4\"", "04", "+4", "-4", "0", "1.5", "null"]
                .iter()
                .flat_map(|text| replace_each(group, &["meter", "numerator"], &[*text]))
                .collect(),
        ),
        kind(
            "beat-grouping-other",
            Different,
            replace_each(
                group,
                &["beatGrouping"],
                &[
                    "[2,2]",
                    "[4]",
                    "[1,1,2]",
                    "[1,1,1,1,0]",
                    "[]",
                    "[1,1,1]",
                    "[\"1\",\"1\",\"1\",\"1\"]",
                    "[1,1,1,1,1]",
                    "4",
                ],
            ),
        ),
        kind(
            "sample-rate-other",
            Different,
            replace_each(
                group,
                &["sampleRate"],
                &[
                    "44100",
                    "96000",
                    "1",
                    "0",
                    "48001",
                    "\"48000\"",
                    "48000.0",
                    "480000000000000000000",
                    "-48000",
                ],
            ),
        ),
        kind(
            "start-bar-other",
            Different,
            replace_each(
                group,
                &["startBar"],
                &["2", "5", "0", "1000000", "1000001", "\"1\""],
            ),
        ),
        kind(
            "bar-count-other",
            Different,
            replace_each(group, &["barCount"], &other_bar_counts),
        ),
        kind(
            "divisions-other-set",
            Different,
            replace_each(
                group,
                &["divisions"],
                &[
                    "[5]",
                    "[6]",
                    "[1]",
                    "[2]",
                    "[7]",
                    "[5,6,7]",
                    "[2,3,4,5,6,7]",
                    "[2,3,4,5,6]",
                    "[5,6]",
                    "[]",
                    "[0]",
                    "[1000000]",
                    "[1000001]",
                    "[-1]",
                    "[5,\"6\"]",
                    "[5.0,6]",
                    "5",
                ],
            ),
        ),
        kind(
            "divisions-count-above-64",
            Different,
            too_many_divisions(group),
        ),
        kind(
            "frame-rounding-other",
            Different,
            replace_each(
                group,
                &["frameRounding"],
                &[
                    "\"floor\"",
                    "\"Nearest\"",
                    "\"ceil\"",
                    "\"none\"",
                    "\"\"",
                    "\"nearest \"",
                    "null",
                    "true",
                    "1",
                ],
            ),
        ),
        kind(
            "version-other",
            Different,
            replace_each(
                group,
                &["version"],
                &[
                    "\"0.2\"",
                    "\"1.0\"",
                    "\"99\"",
                    "\"99.0\"",
                    "\"0.1.0\"",
                    "\"\"",
                    "0.1",
                    "null",
                    "\"0.10\"",
                    "\"00.1\"",
                ],
            ),
        ),
        kind("required-field-missing", Different, remove_each(group)),
        kind("repeated-key", Different, repeated),
        kind("unknown-field", Different, unknown),
        kind("document-level", Different, document_level(group)),
    ]
}

/// Every kind of variant for one group, in a fixed order.
pub fn generate(group: Group, group_index: u64) -> Vec<Kind> {
    let mut rng = Rng::new(SEED ^ group_index.wrapping_mul(0x1000_0000_0001));
    let mut kinds = vec![
        kind(
            "canonical-explicit",
            Intent::Equivalent,
            vec![group.canonical().render(Style::Compact)],
        ),
        kind(
            "tempo-spelling",
            Intent::Equivalent,
            tempo_spellings()
                .iter()
                .map(|text| {
                    let mut spec = group.canonical();
                    spec.set(&["tempo", "value"], &format!("\"{text}\""));
                    spec.render(Style::Compact)
                })
                .collect(),
        ),
        kind("dotted-omitted-or-false", Intent::Equivalent, {
            let mut omitted = group.canonical();
            omitted.remove(&["tempo", "dotted"]);
            let mut written = group.canonical();
            written.set(&["tempo", "dotted"], "false");
            vec![
                omitted.render(Style::Compact),
                written.render(Style::Compact),
            ]
        }),
        kind(
            "divisions-order-and-repeats-up-to-64",
            Intent::Equivalent,
            divisions_order_and_repeats(group, &mut rng),
        ),
        kind(
            "member-order-and-layout",
            Intent::Equivalent,
            formatting(group, &mut rng),
        ),
        kind(
            "document-white-space",
            Intent::Equivalent,
            document_whitespace(group),
        ),
        kind(
            "combined-seeded",
            Intent::Equivalent,
            combined(group, &mut rng),
        ),
    ];
    kinds.extend(refused_kinds(group));
    kinds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_canonical_request_is_the_expected_text() {
        let text = GROUPS[1].canonical().render(Style::Compact);
        assert_eq!(
            text,
            "{\"version\":\"0.1\",\"tempo\":{\"value\":\"120\",\"note\":\"quarter\",\"dotted\":false},\"meter\":{\"numerator\":4,\"denominator\":4},\"beatGrouping\":[1,1,1,1],\"sampleRate\":48000,\"startBar\":1,\"barCount\":1,\"divisions\":[5,6],\"frameRounding\":\"nearest\"}"
        );
    }

    #[test]
    fn there_are_twenty_eight_distinct_tempo_spellings() {
        let mut spellings = tempo_spellings();
        spellings.sort();
        spellings.dedup();
        assert_eq!(spellings.len(), 28);
        assert!(spellings.contains(&"000120.000000".to_owned()));
        assert!(spellings.contains(&"120".to_owned()));
    }

    #[test]
    fn every_division_list_holds_each_member_and_stays_within_its_length() {
        let mut rng = Rng::new(SEED);
        for group in GROUPS {
            for length in group.divisions().len()..=64 {
                for pattern in PATTERNS {
                    let list = division_list(group.divisions(), length, pattern, &mut rng);
                    assert_eq!(list.len(), length);
                    for member in group.divisions() {
                        assert!(list.contains(member));
                    }
                    assert!(list.iter().all(|entry| group.divisions().contains(entry)));
                }
            }
        }
    }

    #[test]
    fn the_same_seed_gives_the_same_requests() {
        let first: Vec<Vec<String>> = generate(GROUPS[3], 3)
            .into_iter()
            .map(|kind| kind.requests)
            .collect();
        let second: Vec<Vec<String>> = generate(GROUPS[3], 3)
            .into_iter()
            .map(|kind| kind.requests)
            .collect();
        assert_eq!(first, second);
    }

    #[test]
    fn the_rendering_styles_keep_every_value() {
        let spec = GROUPS[0].canonical();
        let compact = spec.render(Style::Compact);
        let strip =
            |text: String| -> String { text.chars().filter(|c| !c.is_whitespace()).collect() };
        assert_eq!(strip(spec.render(Style::Spaced)), compact);
        assert_eq!(strip(spec.render(Style::Pretty)), compact);
    }
}
