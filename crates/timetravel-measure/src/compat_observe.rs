//! `compat_observe`: the observation of the U1 build, run once on the clean
//! build at `17bf5b0` before any change to the engine or contract crates
//! (BR6.5 step 1, NFR10.5).
//!
//! It takes the four U1 success fixtures as the four groups (one bar and two
//! bars, each with `frameRounding` omitted and with `nearest`, which adds
//! `nearestFrame` and so is a separate case), generates seeded variants of each
//! (see `compat_variants.rs`), runs every variant through the **unchanged** U1
//! `answer_encoded`, and records:
//!
//! * `fixtures/compat/groups.json`: for each group, the canonical request, the
//!   observed answer text and its SHA-256 digest;
//! * `fixtures/compat/variants.json`: the generator's identity, seed and counts,
//!   and for every kind of variant the observed outcome classes (including the
//!   refused ones);
//! * `fixtures/compat/frozen-fixtures.sha256`: the digests of the four success
//!   fixtures, in `sha256sum` format, which freezes them.
//!
//! It refuses to run unless the engine and contract crates are exactly those of
//! `17bf5b0`: the point is to record what U1 returned, not what a later build
//! returns. Later runs of the compatibility check compare U2's answers with
//! these records.
//!
//! ```text
//! cargo run -p timetravel-measure --bin compat_observe
//! ```

mod compat_sha256;
mod compat_variants;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use timetravel_contract::fixtures::parse_grid_fixture;
use timetravel_contract::{ContractError, GridResult, decode_outcome, encode_outcome};
use timetravel_engine::api::answer_encoded;

use compat_sha256::sha256_hex;
use compat_variants::{GENERATOR_VERSION, GROUPS, Group, Intent, Kind, SEED, generate};

/// The commit the observation is about: the verified `main` of B1.
const OBSERVED_COMMIT: &str = "17bf5b0";
/// The crates whose content must be that of [`OBSERVED_COMMIT`].
const GUARDED_CRATES: [&str; 2] = ["crates/timetravel-engine", "crates/timetravel-contract"];
const OUTPUT_DIR: &str = "fixtures/compat";

fn project_root() -> PathBuf {
    [env!("CARGO_MANIFEST_DIR"), "..", ".."].iter().collect()
}

/// Runs `git` in the project and returns its standard output when it succeeds.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// The observation must be of the U1 build: the engine and contract crates are
/// those of the observed commit, with no uncommitted change and no new file.
fn require_clean_u1_build(root: &Path) -> Result<(), String> {
    let mut changed = vec!["diff", "--stat", OBSERVED_COMMIT, "--"];
    changed.extend(GUARDED_CRATES);
    let mut untracked = vec!["status", "--porcelain", "--"];
    untracked.extend(GUARDED_CRATES);
    let diff = git(root, &changed)?;
    let status = git(root, &untracked)?;
    if diff.trim().is_empty() && status.trim().is_empty() {
        return Ok(());
    }
    Err(format!(
        "the engine or contract crates differ from {OBSERVED_COMMIT}; the observation records what the \
         unchanged U1 build returns, so it must run on a clean U1 build.\n{diff}{status}"
    ))
}

/// The class of an outcome, as recorded: `grid-result`, or the error's code with
/// its field, rule and limit name.
fn classify(result: &Result<GridResult, ContractError>) -> String {
    match result {
        Ok(_) => "grid-result".to_owned(),
        Err(error) => {
            let mut class = format!("error:{}", error.code.as_str());
            if let Some(field) = &error.field {
                let _ = write!(class, " field={field}");
            }
            if let Some(rule) = &error.rule {
                let _ = write!(class, " rule={rule}");
            }
            if let Some(limit) = &error.limit {
                let _ = write!(class, " limit={}", limit.name);
            }
            class
        }
    }
}

/// A JSON string literal: quotes, backslashes and control characters escaped;
/// every other character, including non-ASCII ones, written as it is.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The observed answer to one request text: the result or error as the
/// contract's one encoded text, and its class.
fn observe(request: &str) -> (String, String) {
    let result = answer_encoded(request.as_bytes());
    (encode_outcome(&result), classify(&result))
}

/// What was observed for one group.
struct GroupRecord {
    group: Group,
    fixture_text: String,
    canonical_request: String,
    answer: String,
}

fn read_group(root: &Path, group: Group) -> Result<GroupRecord, String> {
    let path = root.join(group.fixture());
    let fixture_text =
        fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let fixture = parse_grid_fixture(&fixture_text).map_err(|error| error.0)?;
    let (answer, class) = observe(&fixture.request);
    if class != "grid-result" {
        return Err(format!("{}: U1 answered {class}", group.fixture()));
    }
    // The fixture is the observed canonical answer: the U1 build must agree.
    let decoded = decode_outcome(&answer).map_err(|error| error.0)?;
    if decoded != fixture.expected {
        return Err(format!(
            "{}: the U1 answer differs from the fixture's expected outcome",
            group.fixture()
        ));
    }
    Ok(GroupRecord {
        group,
        fixture_text,
        canonical_request: fixture.request,
        answer,
    })
}

/// The observed totals of one kind of variant in one group.
struct KindRecord {
    kind: &'static str,
    intent: Intent,
    count: usize,
    outcomes: BTreeMap<String, usize>,
    different_from_group_answer: usize,
    /// For a kind that is not meant to be equivalent: the first request seen
    /// for each class, so a reader can see what was sent.
    examples: BTreeMap<String, String>,
}

fn run_kind(kind: Kind, group_answer: &str) -> KindRecord {
    let mut record = KindRecord {
        kind: kind.name,
        intent: kind.intent,
        count: 0,
        outcomes: BTreeMap::new(),
        different_from_group_answer: 0,
        examples: BTreeMap::new(),
    };
    for request in &kind.requests {
        let (answer, class) = observe(request);
        record.count += 1;
        if class == "grid-result" && answer != group_answer {
            record.different_from_group_answer += 1;
        }
        if kind.intent == Intent::Different && !record.examples.contains_key(&class) {
            record.examples.insert(class.clone(), request.clone());
        }
        *record.outcomes.entry(class).or_insert(0) += 1;
    }
    record
}

fn groups_json(records: &[GroupRecord]) -> String {
    let mut out = String::from("{\n");
    out.push_str("  \"format\": \"timetravel-compat-groups/1\",\n");
    let _ = writeln!(out, "  \"observedOn\": {},", json_string(OBSERVED_COMMIT));
    out.push_str(
        "  \"about\": \"What the unchanged U1 build returned for the four groups it answers. answerText is the exact text of encode_outcome(answer_encoded(canonicalRequest)); answerSha256 is its SHA-256 digest. See README.md.\",\n",
    );
    out.push_str("  \"groups\": [\n");
    for (index, record) in records.iter().enumerate() {
        let comma = if index + 1 < records.len() { "," } else { "" };
        let _ = writeln!(out, "    {{");
        let _ = writeln!(out, "      \"name\": {},", json_string(record.group.name()));
        let _ = writeln!(
            out,
            "      \"case\": {},",
            json_string(record.group.description())
        );
        let _ = writeln!(
            out,
            "      \"frameRounding\": {},",
            json_string(match record.group.rounding {
                compat_variants::Rounding::Omitted => "omitted",
                compat_variants::Rounding::Nearest => "nearest",
            })
        );
        let _ = writeln!(
            out,
            "      \"fixture\": {},",
            json_string(record.group.fixture())
        );
        let _ = writeln!(
            out,
            "      \"fixtureSha256\": {},",
            json_string(&sha256_hex(record.fixture_text.as_bytes()))
        );
        let _ = writeln!(
            out,
            "      \"canonicalRequest\": {},",
            json_string(&record.canonical_request)
        );
        let _ = writeln!(out, "      \"answerBytes\": {},", record.answer.len());
        let _ = writeln!(
            out,
            "      \"answerSha256\": {},",
            json_string(&sha256_hex(record.answer.as_bytes()))
        );
        let _ = writeln!(out, "      \"answerText\": {}", json_string(&record.answer));
        let _ = writeln!(out, "    }}{comma}");
    }
    out.push_str("  ]\n}\n");
    out
}

fn outcomes_json(outcomes: &BTreeMap<String, usize>) -> String {
    let parts: Vec<String> = outcomes
        .iter()
        .map(|(class, count)| format!("{}: {count}", json_string(class)))
        .collect();
    format!("{{{}}}", parts.join(", "))
}

fn kind_json(group: &str, record: &KindRecord) -> String {
    let mut line = format!(
        "    {{\"group\": {}, \"kind\": {}, \"intent\": {}, \"count\": {}, \"outcomes\": {}, \"differentFromGroupAnswer\": {}",
        json_string(group),
        json_string(record.kind),
        json_string(record.intent.name()),
        record.count,
        outcomes_json(&record.outcomes),
        record.different_from_group_answer
    );
    if !record.examples.is_empty() {
        let examples: Vec<String> = record
            .examples
            .iter()
            .map(|(class, request)| format!("{}: {}", json_string(class), json_string(request)))
            .collect();
        let _ = write!(
            line,
            ", \"firstRequestPerOutcome\": {{{}}}",
            examples.join(", ")
        );
    }
    line.push('}');
    line
}

struct GroupObservation {
    name: &'static str,
    kinds: Vec<KindRecord>,
}

fn variants_json(observations: &[GroupObservation]) -> String {
    let total = |select: &dyn Fn(&KindRecord) -> usize| -> usize {
        observations
            .iter()
            .flat_map(|group| &group.kinds)
            .map(select)
            .sum()
    };
    let variants = total(&|kind| kind.count);
    let grid_results = total(&|kind| kind.outcomes.get("grid-result").copied().unwrap_or(0));
    let different = total(&|kind| kind.different_from_group_answer);
    let mut out = String::from("{\n");
    out.push_str("  \"format\": \"timetravel-compat-variants/1\",\n");
    let _ = writeln!(
        out,
        "  \"generator\": {{\"program\": \"crates/timetravel-measure/src/compat_observe.rs\", \"generatorVersion\": {GENERATOR_VERSION}, \"rng\": \"splitmix64\", \"seed\": \"0x{SEED:016x}\", \"groupSeed\": \"seed xor (groupIndex * 0x1000_0000_0001), groupIndex 0 to 3 in the order of groups.json\", \"command\": \"cargo run -p timetravel-measure --bin compat_observe\"}},"
    );
    let _ = writeln!(
        out,
        "  \"observedOn\": {{\"commit\": {}, \"build\": \"the unchanged U1 answer_encoded (engine and contract crates identical to the commit)\"}},",
        json_string(OBSERVED_COMMIT)
    );
    let _ = writeln!(
        out,
        "  \"summary\": {{\"groups\": {}, \"variants\": {variants}, \"gridResults\": {grid_results}, \"errors\": {}, \"gridResultsDifferentFromTheirGroupAnswer\": {different}}},",
        observations.len(),
        variants - grid_results
    );
    out.push_str("  \"intent\": {\"equivalent\": \"reduces to the group's case by BR6.4, so U1 is expected to answer exactly as it answers the canonical request\", \"different\": \"differs from the group's case or breaks a rule; the observation records what U1 did\"},\n");
    out.push_str("  \"kinds\": [\n");
    let lines: Vec<String> = observations
        .iter()
        .flat_map(|group| group.kinds.iter().map(|kind| kind_json(group.name, kind)))
        .collect();
    out.push_str(&lines.join(",\n"));
    out.push_str("\n  ]\n}\n");
    out
}

fn run() -> Result<(), String> {
    if let Some(argument) = std::env::args().nth(1) {
        return Err(format!(
            "unexpected argument '{argument}'; the program takes none (see the header of compat_observe.rs)"
        ));
    }
    let root = project_root();
    require_clean_u1_build(&root)?;

    let mut records = Vec::new();
    let mut observations = Vec::new();
    for (index, group) in GROUPS.iter().enumerate() {
        let record = read_group(&root, *group)?;
        let mut kinds = generate(*group, index as u64);
        // The fixture's own request text is variant 0 of the group.
        kinds.insert(
            0,
            Kind {
                name: "canonical-as-in-the-fixture",
                intent: Intent::Equivalent,
                requests: vec![record.canonical_request.clone()],
            },
        );
        let kind_records: Vec<KindRecord> = kinds
            .into_iter()
            .map(|kind| run_kind(kind, &record.answer))
            .collect();
        observations.push(GroupObservation {
            name: group.name(),
            kinds: kind_records,
        });
        records.push(record);
    }

    let mut frozen = String::new();
    for record in &records {
        let _ = writeln!(
            frozen,
            "{}  {}",
            sha256_hex(record.fixture_text.as_bytes()),
            record.group.fixture()
        );
    }

    let directory = root.join(OUTPUT_DIR);
    fs::create_dir_all(&directory).map_err(|error| format!("{}: {error}", directory.display()))?;
    for (name, text) in [
        ("groups.json", groups_json(&records)),
        ("variants.json", variants_json(&observations)),
        ("frozen-fixtures.sha256", frozen),
    ] {
        let path = directory.join(name);
        fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()))?;
        println!("wrote {OUTPUT_DIR}/{name}");
    }
    for group in &observations {
        let count: usize = group.kinds.iter().map(|kind| kind.count).sum();
        let different: usize = group
            .kinds
            .iter()
            .map(|kind| kind.different_from_group_answer)
            .sum();
        println!(
            "{}: {count} variants, {different} grid results different from the group answer",
            group.name
        );
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("compat_observe: {message}");
            ExitCode::FAILURE
        }
    }
}
