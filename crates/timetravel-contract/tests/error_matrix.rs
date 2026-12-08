//! The error matrix is complete (rule BR4.1; NFR10.13, NFR8.6).
//!
//! Every documented rule and limit that a request can reach has an error case,
//! and every error case names a documented rule or limit. The two sides are
//! built here and compared in both directions:
//!
//! * the **cases**: the (code, rule or limit name) pair of each committed
//!   `expected` document in `fixtures/raw/`, plus the pair of the generated
//!   oversized request (never stored), read through the real decoder;
//! * the **documented** entries: the rows of the contract summary's rule table
//!   and limits table, plus the code `unsupported-version` (it has no rule name
//!   and is checked by its code), less the entries no request can reach.
//!
//! A documented entry with no case, and a case for an entry that is not
//! documented, both fail, and the message names the pair.

use std::collections::BTreeSet;
use std::fs;

use timetravel_contract::fixtures::parse_raw_input_case;
use timetravel_contract::{decode_request, limits};

/// A code and its rule or limit name; the name is empty for a code that has
/// neither (`unsupported-version`).
type Pair = (String, String);

const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../aidlc/spaces/default/intents/261130-time-grid-engine/inception/contract-design/contract-summary.md"
);
const RAW_CASES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/raw");

/// The documented entries no request reaches, with the reason (BR4.1). They are
/// removed from the documented side by name.
///
/// `exact-value-bound` is no longer here: from 0.2 a `resolve` request reaches
/// it on the wire (`resolve-output-beyond-bound`). `exact-integer-magnitude`
/// stays, because it is the limit reported under `unrepresentable-value`, never
/// under `limit-exceeded`. From 0.3 `points-per-request` also counts the `times`
/// of `locate` and the `items` of `offset`; it stays generated and never stored
/// (a 10,001-entry request is over 130,000 bytes), and `before-origin` and the
/// three new paths of `bar-number` have stored cases (`offset-before-origin`,
/// `locate-bar-beyond-the-limit`, `quantize-tick-beyond-the-bar-limit`,
/// `offset-bar-beyond-the-limit`). From 0.4 it also counts the `points` of
/// `phase` and the `items` of `unphase` (still generated, never stored); the
/// rule `unit-mix` and the limits `cycles-per-request` and `coincidence-count`
/// have stored raw cases, so none of the three is excluded.
const NOT_REACHABLE_BY_A_REQUEST: [(&str, &str); 6] = [
    (
        "exact-integer-magnitude",
        "the limit named inside unrepresentable-value (rule exact-value-bound); it is reported there, never as a limit-exceeded case",
    ),
    (
        "points-per-request",
        "reached only by a 10,001-point request that is generated and never stored (it is 660,241 bytes); tested through the engine's api.rs limits test and on all three surfaces in agreement.rs",
    ),
    (
        "first-slice-subset",
        "reserved; no request returns not-yet-supported",
    ),
    ("engine-failure", "internal; no request returns it"),
    (
        "wasm-start-failure",
        "internal; the module failing to start returns it",
    ),
    (
        "unexpected-argument",
        "the program alone; kept in the command line tests (BR4.3)",
    ),
];

fn summary() -> String {
    fs::read_to_string(SUMMARY).expect("the contract summary is readable")
}

fn unticked(cell: &str) -> Option<&str> {
    cell.strip_prefix('`')?.strip_suffix('`')
}

/// The cells of one table row, trimmed, without the empty cells outside the
/// outer bars.
fn cells(line: &str) -> Vec<&str> {
    let mut parts: Vec<&str> = line.split('|').map(str::trim).collect();
    parts.remove(0);
    parts.pop();
    parts
}

/// Every (code, rule) row of the summary's rule table. The code cell is empty
/// on the continuation rows of one code.
fn documented_rules() -> Vec<Pair> {
    let text = summary();
    let table = text
        .split("**`rule` names**")
        .nth(1)
        .expect("the rule names table")
        .split("**`limit.name` values:**")
        .next()
        .expect("the end of the table");
    let mut code = String::new();
    let mut rows = Vec::new();
    for line in table.lines().filter(|line| line.starts_with('|')) {
        let cells = cells(line);
        let (Some(code_cell), Some(rule_cell)) = (cells.first(), cells.get(1)) else {
            continue;
        };
        let Some(rule) = unticked(rule_cell) else {
            continue; // the header and the separator
        };
        if let Some(named) = unticked(code_cell) {
            named.clone_into(&mut code);
        }
        rows.push((code.clone(), rule.to_owned()));
    }
    rows
}

/// Every limit identifier of the summary's limits table.
fn documented_limits() -> Vec<String> {
    let text = summary();
    let table = text
        .split("### Limits, in one place")
        .nth(1)
        .expect("the limits table")
        .split("\n- ")
        .next()
        .expect("the end of the table");
    table
        .lines()
        .filter(|line| line.starts_with('|'))
        .filter_map(|line| unticked(cells(line).first()?).map(str::to_owned))
        .collect()
}

fn is_excluded(name: &str) -> bool {
    NOT_REACHABLE_BY_A_REQUEST
        .iter()
        .any(|(excluded, _)| *excluded == name)
}

/// The entries a request can reach, as the contract summary documents them.
fn documented() -> BTreeSet<Pair> {
    let mut pairs: BTreeSet<Pair> = documented_rules()
        .into_iter()
        .filter(|(_, rule)| !is_excluded(rule))
        .collect();
    pairs.extend(
        documented_limits()
            .into_iter()
            .filter(|name| !is_excluded(name))
            .map(|name| ("limit-exceeded".to_owned(), name)),
    );
    pairs.insert(("unsupported-version".to_owned(), String::new()));
    pairs
}

/// The pairs the cases give: the committed `expected` documents of the raw
/// cases and the generated oversized request.
fn cases() -> BTreeSet<Pair> {
    let mut pairs = BTreeSet::new();
    let mut files: Vec<_> = fs::read_dir(RAW_CASES)
        .expect("the raw case folder")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    assert!(!files.is_empty());
    for path in files {
        let text = fs::read_to_string(&path).expect("a readable case");
        let case = parse_raw_input_case(&text)
            .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
        let name = case
            .expected
            .rule
            .clone()
            .or_else(|| case.expected.limit.as_ref().map(|limit| limit.name.clone()))
            .unwrap_or_default();
        pairs.insert((case.expected.code.as_str().to_owned(), name));
    }

    // One byte over the cap, generated and never stored.
    let mut oversized = br#"{"version":"0.1"}"#.to_vec();
    oversized.resize(limits::REQUEST_BYTES + 1, b' ');
    let error = decode_request(&oversized).expect_err("over the cap");
    let name = error.limit.as_ref().map(|limit| limit.name.clone());
    pairs.insert((
        error.code.as_str().to_owned(),
        name.expect("the oversized request names a limit"),
    ));
    pairs
}

fn show(pairs: &[&Pair]) -> String {
    let shown: Vec<String> = pairs
        .iter()
        .map(|(code, name)| {
            if name.is_empty() {
                code.clone()
            } else {
                format!("{code} / {name}")
            }
        })
        .collect();
    shown.join(", ")
}

/// Compares the two sides in both directions and names every difference.
fn compare(cases: &BTreeSet<Pair>, documented: &BTreeSet<Pair>) -> Result<(), String> {
    let without_case: Vec<&Pair> = documented.difference(cases).collect();
    let undocumented: Vec<&Pair> = cases.difference(documented).collect();
    if without_case.is_empty() && undocumented.is_empty() {
        return Ok(());
    }
    let mut message = String::new();
    if !without_case.is_empty() {
        message.push_str(&format!(
            "documented but with no error case ({}): {}. ",
            without_case.len(),
            show(&without_case)
        ));
    }
    if !undocumented.is_empty() {
        message.push_str(&format!(
            "an error case for an entry the contract does not document ({}): {}.",
            undocumented.len(),
            show(&undocumented)
        ));
    }
    Err(message)
}

#[test]
fn error_matrix_every_reachable_rule_and_limit_has_a_case_and_every_case_is_documented() {
    if let Err(message) = compare(&cases(), &documented()) {
        panic!("the error matrix is not complete: {message}");
    }
}

#[test]
fn error_matrix_the_table_readers_find_the_whole_tables() {
    // A reader that found nothing would make the completeness check vacuous.
    let rules = documented_rules();
    assert_eq!(rules.len(), 25, "{rules:?}");
    let limits = documented_limits();
    assert_eq!(limits.len(), 16, "{limits:?}");

    let reachable = documented();
    // 25 rules and 16 limits, less 6 no request reaches, plus unsupported-version.
    // From 0.4 the new rule `unit-mix` and the two new limits are reachable by
    // stored raw cases (`coincidence-unit-mix`, `coincidence-too-many-cycles`,
    // `coincidence-count-over-limit`); the contract crate defines `unit-mix`,
    // and the engine raises it, because it needs the meter.
    assert_eq!(reachable.len(), 25 + 16 - 6 + 1, "{reachable:?}");
    for (code, name) in [
        ("malformed-request", "empty-input"),
        ("malformed-request", "duplicate-key"),
        ("invalid-field", "required"),
        ("invalid-field", "grouping-sum"),
        ("invalid-field", "decimal-text"),
        ("invalid-field", "item-form"),
        ("invalid-field", "before-origin"),
        ("invalid-field", "unit-mix"),
        ("limit-exceeded", "request-bytes"),
        ("limit-exceeded", "positions"),
        ("limit-exceeded", "bar-number"),
        ("limit-exceeded", "sample-rates-per-request"),
        ("limit-exceeded", "cycles-per-request"),
        ("limit-exceeded", "coincidence-count"),
        ("unrepresentable-value", "exact-value-bound"),
        ("unsupported-version", ""),
    ] {
        assert!(
            reachable.contains(&(code.to_owned(), name.to_owned())),
            "{code} / {name}"
        );
    }
    // The code cell carries over to the continuation rows.
    assert!(rules.contains(&("invalid-field".to_owned(), "whole-number".to_owned())));
    assert!(rules.contains(&(
        "internal-failure".to_owned(),
        "wasm-start-failure".to_owned()
    )));
}

#[test]
fn error_matrix_the_exclusions_are_documented_and_no_case_uses_one() {
    let rules: BTreeSet<String> = documented_rules()
        .into_iter()
        .map(|(_, rule)| rule)
        .collect();
    let limits: BTreeSet<String> = documented_limits().into_iter().collect();
    let cases = cases();
    for (name, reason) in NOT_REACHABLE_BY_A_REQUEST {
        assert!(
            rules.contains(name) || limits.contains(name),
            "{name} ({reason}) is not documented any more: remove the exclusion"
        );
        assert!(
            !cases.iter().any(|(_, case_name)| case_name == name),
            "{name} is excluded as not reachable, yet a case names it"
        );
    }
}

#[test]
fn error_matrix_the_comparison_names_a_missing_and_an_unknown_entry_in_both_directions() {
    let pair = |code: &str, name: &str| (code.to_owned(), name.to_owned());
    let documented: BTreeSet<Pair> = [
        pair("invalid-field", "required"),
        pair("limit-exceeded", "positions"),
    ]
    .into_iter()
    .collect();

    assert_eq!(compare(&documented, &documented), Ok(()));

    let mut with_unknown = documented.clone();
    with_unknown.insert(pair("invalid-field", "made-up-rule"));
    let message = compare(&with_unknown, &documented).expect_err("an unknown case");
    assert!(
        message.contains("invalid-field / made-up-rule"),
        "{message}"
    );

    let mut without_one = documented.clone();
    without_one.remove(&pair("limit-exceeded", "positions"));
    let message = compare(&without_one, &documented).expect_err("a missing case");
    assert!(message.contains("limit-exceeded / positions"), "{message}");

    let both = compare(&[pair("a", "b")].into_iter().collect(), &documented).expect_err("both");
    assert!(
        both.contains("a / b") && both.contains("invalid-field / required"),
        "{both}"
    );
}
