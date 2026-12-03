//! The viewer crate's build script (Bolt 8, security design S2 and S5).
//!
//! It always runs and, with the feature `recorded` off, does nothing but declare
//! what it would watch. With the feature on it checks the stem of every
//! `*.json` file of `fixtures/grid/`, `fixtures/viewer/` and the optional
//! `TT_RECORDED_EXTRA_DIR` against the name rule, and writes the list of the
//! files (stem and text, `include_str!`) that `src/recorded.rs` embeds. A
//! rejected name stops the build naming the file. The variable is read only with
//! the feature on, so a value left in a developer's shell cannot reach the
//! shipped or measurement builds.

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

#[path = "src/build_inputs.rs"]
mod build_inputs;
#[path = "src/name_rule.rs"]
mod name_rule;

const EXTRA_DIR_VARIABLE: &str = "TT_RECORDED_EXTRA_DIR";

/// Stops the build with a message.
fn fail(message: &str) -> ! {
    eprintln!("recorded: {message}");
    process::exit(1);
}

/// The `*.json` files of a folder in file-name order; the folder must be readable.
fn json_files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder)
        .unwrap_or_else(|error| fail(&format!("fixture folder {}: {error}", folder.display())));
    let mut files: Vec<PathBuf> = entries
        .map(|entry| {
            entry
                .unwrap_or_else(|error| {
                    fail(&format!("fixture folder {}: {error}", folder.display()))
                })
                .path()
        })
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    files
}

fn main() {
    let manifest = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").unwrap_or_else(|| fail("CARGO_MANIFEST_DIR is not set")),
    );
    let fixtures = manifest.join("..").join("..").join("fixtures");
    let grid = fixtures.join("grid");
    let viewer = fixtures.join("viewer");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed={EXTRA_DIR_VARIABLE}");
    println!("cargo:rerun-if-changed={}", grid.display());
    println!("cargo:rerun-if-changed={}", viewer.display());

    let feature_on = env::var_os("CARGO_FEATURE_RECORDED").is_some();
    // The variable is read only with the feature on (S5).
    let value = if feature_on {
        env::var(EXTRA_DIR_VARIABLE).ok()
    } else {
        None
    };
    let extra = build_inputs::extra_dir(feature_on, value.as_deref());
    if let Some(extra) = &extra {
        println!("cargo:rerun-if-changed={}", extra.display());
    }
    if !feature_on {
        return;
    }

    let mut folders = vec![grid, viewer];
    folders.extend(extra);
    let mut list = String::from("&[\n");
    for folder in &folders {
        for path in json_files(folder) {
            let stem = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .unwrap_or_else(|| {
                    fail(&format!(
                        "fixture file {}: not a usable name",
                        path.display()
                    ))
                });
            if let Err(error) = name_rule::check_name(stem) {
                fail(&format!(
                    "fixture file {}: name rejected: {}",
                    path.display(),
                    error.reason()
                ));
            }
            let absolute = fs::canonicalize(&path)
                .unwrap_or_else(|error| fail(&format!("fixture file {}: {error}", path.display())));
            println!("cargo:rerun-if-changed={}", absolute.display());
            let _ = writeln!(
                list,
                "    EmbeddedFixture {{ stem: {stem:?}, text: include_str!({:?}) }},",
                absolute.display().to_string()
            );
        }
    }
    list.push_str("]\n");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap_or_else(|| fail("OUT_DIR is not set")))
        .join("embedded.rs");
    fs::write(&out, list).unwrap_or_else(|error| fail(&format!("{}: {error}", out.display())));
}
