//! The fixture-name rule of the recorded build (Bolt 8, security design S2).
//!
//! One function, written once, with the standard library only. `build.rs`
//! includes this file with `#[path]` to check the stem of every fixture file it
//! embeds, and the crate includes it under `#[cfg(test)]` (with the feature on)
//! so the same function is used by the shared name cases of
//! `tests/name-cases.txt`. `measure/make-fixture.mjs` holds a port of the rule
//! and is held to the same cases.
//!
//! A name is 1 to 80 characters from `a` to `z`, `0` to `9` and `-` (a leading
//! hyphen is allowed). Markup characters therefore never pass.

/// Why a name was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    /// The name is empty.
    Empty,
    /// The name is longer than 80 characters; the length found.
    TooLong(usize),
    /// The first character outside `a` to `z`, `0` to `9` and `-`.
    InvalidCharacter(char),
}

impl NameError {
    /// The reason in words, for the build's failure message.
    pub fn reason(&self) -> String {
        match self {
            Self::Empty => "the name is empty".to_owned(),
            Self::TooLong(length) => {
                format!("the name is {length} characters long; at most 80 are allowed")
            }
            Self::InvalidCharacter(character) => format!(
                "the name has the character {character:?}; only a to z, 0 to 9 and \"-\" are allowed"
            ),
        }
    }
}

/// Checks a fixture name against the rule: 1 to 80 characters from `a` to `z`,
/// `0` to `9` and `-`. An empty name and a name over 80 characters are reported
/// before any character is looked at.
///
/// # Errors
/// A [`NameError`] naming the first problem found.
pub fn check_name(name: &str) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    let length = name.chars().count();
    if length > 80 {
        return Err(NameError::TooLong(length));
    }
    match name
        .chars()
        .find(|character| !matches!(character, 'a'..='z' | '0'..='9' | '-'))
    {
        Some(character) => Err(NameError::InvalidCharacter(character)),
        None => Ok(()),
    }
}

#[cfg(all(test, feature = "recorded"))]
mod tests {
    use super::{NameError, check_name};

    const CASES: &str = include_str!("../tests/name-cases.txt");

    /// The `(valid, name)` pairs of the shared case list. A line is
    /// `valid <name>` or `invalid <name>`; the invalid empty name is the line
    /// `invalid` alone, and the name is everything after the first space.
    fn cases() -> Vec<(bool, String)> {
        CASES
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
            .map(|line| {
                let (kind, name) = line.split_once(' ').unwrap_or((line, ""));
                match kind {
                    "valid" => (true, name.to_owned()),
                    "invalid" => (false, name.to_owned()),
                    other => panic!("name-cases.txt: unknown kind {other:?}"),
                }
            })
            .collect()
    }

    #[test]
    fn the_shared_case_list_has_both_kinds_and_the_required_names() {
        let cases = cases();
        let valid: Vec<&str> = cases
            .iter()
            .filter(|(ok, _)| *ok)
            .map(|(_, name)| name.as_str())
            .collect();
        let invalid = cases.iter().filter(|(ok, _)| !*ok).count();
        assert!(valid.len() >= 20, "16 committed + 2 pin + a + 80 + hyphen");
        assert!(invalid >= 11, "the rejected names of the design");
        for required in [
            "two-bar-divisions-2-6",
            "pin-bar-1-divisions-2-6",
            "pin-bar-2-divisions-2-6",
            "a",
            "-x",
        ] {
            assert!(valid.contains(&required), "{required} is a valid case");
        }
        assert!(valid.iter().any(|name| name.len() == 80));
    }

    #[test]
    fn name_rule_every_shared_case_gets_its_verdict() {
        for (valid, name) in cases() {
            let verdict = check_name(&name);
            assert_eq!(
                verdict.is_ok(),
                valid,
                "{name:?} should be {}: {verdict:?}",
                if valid { "valid" } else { "invalid" }
            );
        }
    }

    #[test]
    fn name_rule_the_reason_names_the_first_problem() {
        assert_eq!(check_name(""), Err(NameError::Empty));
        assert_eq!(check_name(&"a".repeat(81)), Err(NameError::TooLong(81)));
        assert_eq!(check_name(&"a".repeat(80)), Ok(()));
        assert_eq!(check_name("Abc"), Err(NameError::InvalidCharacter('A')));
        assert_eq!(check_name("a b"), Err(NameError::InvalidCharacter(' ')));
        assert_eq!(check_name("a.b"), Err(NameError::InvalidCharacter('.')));
        assert_eq!(check_name("a_b"), Err(NameError::InvalidCharacter('_')));
        assert_eq!(check_name("a/b"), Err(NameError::InvalidCharacter('/')));
        assert_eq!(check_name("-x"), Ok(()));
    }

    #[test]
    fn name_rule_markup_characters_fail_validation() {
        for name in ["a<b", "a>b", "a&b", "a\"b", "a'b", "<b>x</b>", "&amp;"] {
            assert!(
                matches!(check_name(name), Err(NameError::InvalidCharacter(_))),
                "{name:?} must be rejected"
            );
        }
    }

    #[test]
    fn name_rule_every_reason_has_words_naming_what_was_found() {
        assert!(NameError::Empty.reason().contains("empty"));
        assert!(NameError::TooLong(81).reason().contains("81"));
        assert!(NameError::TooLong(81).reason().contains("80"));
        assert!(NameError::InvalidCharacter('<').reason().contains('<'));
    }

    /// The `(stem, name field)` of every `.json` file of a committed fixture
    /// folder, read with the contract's `parse_grid_fixture` (the viewer crates
    /// do not depend on `serde_json`).
    fn committed(folder: &str) -> Vec<(String, String)> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures")
            .join(folder);
        let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
            .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
            .map(|entry| entry.expect("a readable entry").path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        paths.sort();
        paths
            .into_iter()
            .map(|path| {
                let stem = path
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .expect("a file name")
                    .to_owned();
                let text = std::fs::read_to_string(&path).expect("a readable fixture");
                let fixture = timetravel_contract::fixtures::parse_grid_fixture(&text)
                    .unwrap_or_else(|error| panic!("{}: {error:?}", path.display()));
                (stem, fixture.name)
            })
            .collect()
    }

    fn assert_names_equal_stems_and_pass_the_rule(folder: &str, count: usize) {
        let found = committed(folder);
        assert_eq!(found.len(), count, "fixtures/{folder}/");
        for (stem, name) in found {
            assert_eq!(name, stem, "the name field equals the file's stem");
            assert_eq!(check_name(&stem), Ok(()), "{stem} passes the rule");
            assert!(
                check_name(&format!("{stem}!")).is_err(),
                "the rule is not accepting everything: {stem}!"
            );
        }
    }

    #[test]
    fn name_rule_every_file_of_fixtures_grid_has_a_name_equal_to_its_stem_that_passes() {
        assert_names_equal_stems_and_pass_the_rule("grid", 16);
    }

    #[test]
    fn name_rule_every_file_of_fixtures_viewer_has_a_name_equal_to_its_stem_that_passes() {
        assert_names_equal_stems_and_pass_the_rule("viewer", 2);
    }
}
