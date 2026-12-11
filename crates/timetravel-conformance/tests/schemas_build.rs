//! The sixteen committed JSON Schemas are valid Draft-07 documents and compile with no
//! network, and the validator answers both ways on a known request.
//!
//! Test-only: the validator is a dev-dependency of this crate and of nothing else.

mod support;

use std::collections::BTreeSet;
use std::fs;

use serde_json::{Value, json};
use support::{
    MINORS, Validators, all_schema_names, build_validator, decode_value, load_schema,
    outcome_schema_name, repo_root, request_schema_name, version_text, with_version,
};
use timetravel_contract::SUPPORTED_VERSIONS;

/// The table in `support` and the committed files agree: exactly sixteen schema files, the
/// names the table lists, and the versions the contract supports.
#[test]
fn the_repository_holds_exactly_the_sixteen_schema_files_of_the_version_table() {
    let dir = repo_root().join("docs/schema");
    let found: BTreeSet<String> = fs::read_dir(&dir)
        .expect("docs/schema is readable")
        .map(|entry| {
            entry
                .expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter_map(|name| name.strip_suffix(".schema.json").map(str::to_owned))
        .collect();
    let expected: BTreeSet<String> = all_schema_names().into_iter().collect();
    assert_eq!(
        found, expected,
        "the schema files and the version table differ"
    );
    assert_eq!(expected.len(), 16);

    let table: Vec<String> = MINORS.iter().map(|m| version_text(*m)).collect();
    assert_eq!(
        table, SUPPORTED_VERSIONS,
        "the version table and the contract's supported versions differ: extend MINORS, \
         OPERATION_INTRO and KIND_INTRO in tests/support/mod.rs (checklist item 6 of the crate documentation)"
    );
}

/// Each file is valid against the Draft-07 meta-schema and says so.
#[test]
fn every_schema_is_a_valid_draft_07_document() {
    for name in all_schema_names() {
        let schema = load_schema(&name);
        assert_eq!(
            schema.get("$schema").and_then(Value::as_str),
            Some("http://json-schema.org/draft-07/schema#"),
            "{name}: not declared Draft-07"
        );
        if let Err(error) = jsonschema::draft7::meta::validate(&schema) {
            panic!("{name}: not a valid Draft-07 schema: {error}");
        }
    }
}

/// Each file compiles, and the only references are local: the validator has no retriever
/// (its default features are off), so a remote reference could not be followed here, and
/// the corpus checks never need one.
#[test]
fn every_schema_compiles_and_refers_only_to_its_own_definitions() {
    fn references(value: &Value, found: &mut Vec<String>) {
        match value {
            Value::Object(members) => {
                for (key, child) in members {
                    if key == "$ref" {
                        found.push(child.as_str().unwrap_or("<not a string>").to_owned());
                    } else {
                        references(child, found);
                    }
                }
            }
            Value::Array(items) => items.iter().for_each(|item| references(item, found)),
            _ => {}
        }
    }
    for name in all_schema_names() {
        let schema = load_schema(&name);
        let mut refs = Vec::new();
        references(&schema, &mut refs);
        // The 0.1 request schema is one object with no definitions, so it has no reference.
        assert_eq!(
            refs.is_empty(),
            schema.get("definitions").is_none(),
            "{name}: definitions and references disagree, the check proves nothing"
        );
        for reference in &refs {
            let pointer = reference
                .strip_prefix('#')
                .unwrap_or_else(|| panic!("{name}: a non-local reference {reference}"));
            assert!(
                schema.pointer(pointer).is_some(),
                "{name}: {reference} points at nothing"
            );
        }
        let _ = build_validator(&name, &schema);
    }
}

/// The validator answers both ways on documents whose verdict is known without it: the
/// walking-skeleton request (accepted by the decoder, and by every request schema when it
/// names that schema's version) and `{}` (refused by every schema).
#[test]
fn the_validator_accepts_a_known_request_and_refuses_an_empty_object() {
    let validators = Validators::load();
    let request = json!({
        "version": "0.1",
        "tempo": {"value": "120", "note": "quarter"},
        "meter": {"numerator": 4, "denominator": 4},
        "beatGrouping": [1, 1, 1, 1],
        "sampleRate": 48000,
        "startBar": 1,
        "barCount": 1,
        "divisions": [5, 6]
    });
    for minor in MINORS {
        let named = with_version(&request, minor);
        assert!(
            decode_value(&named).is_ok(),
            "the decoder refuses the walking-skeleton request at {}",
            version_text(minor)
        );
        assert!(
            validators.request(minor).is_valid(&named),
            "{} refuses the walking-skeleton request",
            request_schema_name(minor)
        );
        assert!(
            !validators.request(minor).is_valid(&json!({})),
            "{} accepts an empty object",
            request_schema_name(minor)
        );
        assert!(
            !validators.outcome(minor).is_valid(&json!({})),
            "{} accepts an empty object",
            outcome_schema_name(minor)
        );
    }
}
