//! Helpers shared by the two measurement programs, `timetravel-measure` (the
//! native timing program, `main.rs`) and `cli_measure` (the command line tool
//! measured end to end).
//!
//! Each program includes this one file with `#[path = "shared.rs"] mod shared;`
//! (the package has no library target, and the timing program keeps its own
//! behaviour). The code was moved here from `main.rs` unchanged apart from its
//! visibility; an item one program does not use carries a narrowly scoped
//! `#[allow(dead_code)]` with its reason, because `scripts/check.sh` runs Clippy
//! with `-D warnings` over every target.

use std::time::Duration;

/// The list of cases, shared with the browser measurement page.
pub(crate) const CASE_LIST: &str = "measure/cases.txt";

/// One measurement case, from a line of `measure/cases.txt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Case {
    pub(crate) letter: String,
    pub(crate) file: String,
    /// `grid-result` or `error`.
    #[allow(
        dead_code,
        reason = "read by the timing program; cli_measure takes only the letter and the file"
    )]
    pub(crate) expect: String,
    #[allow(
        dead_code,
        reason = "read by the timing program; cli_measure has its own run counts (NFR3.4)"
    )]
    pub(crate) warm_up: usize,
    #[allow(
        dead_code,
        reason = "read by the timing program; cli_measure has its own run counts (NFR3.4)"
    )]
    pub(crate) runs: usize,
    #[allow(
        dead_code,
        reason = "read by the timing program; cli_measure has its own descriptions"
    )]
    pub(crate) what: String,
}

/// Parses the case list: `letter|file|expect|warm-up|runs|what`, blank lines and
/// lines starting with `#` ignored.
pub(crate) fn parse_cases(text: &str) -> Result<Vec<Case>, String> {
    let mut cases = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.splitn(6, '|').collect();
        let [letter, file, expect, warm_up, runs, what] = parts[..] else {
            return Err(format!(
                "{CASE_LIST} line {}: expected six fields",
                index + 1
            ));
        };
        let number = |name: &str, value: &str| {
            value
                .parse::<usize>()
                .ok()
                .filter(|count| *count > 0)
                .ok_or_else(|| {
                    format!(
                        "{CASE_LIST} line {}: {name} is not a positive whole number",
                        index + 1
                    )
                })
        };
        cases.push(Case {
            letter: letter.to_owned(),
            file: file.to_owned(),
            expect: expect.to_owned(),
            warm_up: number("warm-up runs", warm_up)?,
            runs: number("measured runs", runs)?,
            what: what.to_owned(),
        });
    }
    Ok(cases)
}

/// The nearest-rank percentile of samples already sorted ascending: the value
/// at rank `ceil(percent / 100 * n)`, counting from 1.
pub(crate) fn nearest_rank(sorted: &[Duration], percent: usize) -> Option<Duration> {
    if sorted.is_empty() || percent == 0 || percent > 100 {
        return None;
    }
    let rank = (percent * sorted.len()).div_ceil(100);
    sorted.get(rank - 1).copied()
}
