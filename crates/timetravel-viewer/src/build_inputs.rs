//! The inputs of the recorded build's script (Bolt 8, security design S5).
//!
//! Std only, included by `build.rs` with `#[path]` and by the crate under
//! `#[cfg(test)]` (with the feature on), so the one small decision the script
//! makes about its environment is tested natively. This file is not named in
//! the code plan's layout table; it holds `extra_dir` so that `build.rs` itself
//! need not be a test target.

use std::path::PathBuf;

/// The extra fixture directory a build for tests may add (`TT_RECORDED_EXTRA_DIR`,
/// FS M6): with the feature off the value is ignored whatever it is; with the
/// feature on and no value there is none; with the feature on and a value, that
/// directory.
pub fn extra_dir(feature_on: bool, value: Option<&str>) -> Option<PathBuf> {
    if !feature_on {
        return None;
    }
    value.map(PathBuf::from)
}

#[cfg(all(test, feature = "recorded"))]
mod tests {
    use std::path::PathBuf;

    use super::extra_dir;

    #[test]
    fn extra_dir_with_the_feature_off_ignores_the_variable() {
        assert_eq!(extra_dir(false, Some("/somewhere/else")), None);
        assert_eq!(extra_dir(false, None), None);
    }

    #[test]
    fn extra_dir_with_the_feature_on_and_no_variable_is_none() {
        assert_eq!(extra_dir(true, None), None);
    }

    #[test]
    fn extra_dir_with_the_feature_on_and_a_variable_is_that_directory() {
        assert_eq!(
            extra_dir(true, Some("/work/target/recorded-test")),
            Some(PathBuf::from("/work/target/recorded-test"))
        );
    }

    #[test]
    fn extra_dir_is_a_pure_function_of_its_inputs() {
        let first = extra_dir(true, Some("relative/dir"));
        assert_eq!(first, extra_dir(true, Some("relative/dir")));
        assert_eq!(first, Some(PathBuf::from("relative/dir")));
    }
}
