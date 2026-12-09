//! The version gate of contract 0.7's `changes` member: its own file so that
//! `changes.rs` still compiles and runs red at run time. Written before the
//! behaviour: `ContractVersion::timeline_changes` does not exist yet, so this
//! file does not compile on the 0.6 tree, and the compile error is the evidence.
//! The gate is read like `position_domain()` and `tempo_forms()`: the one place a
//! version selects whether a request may carry `changes`.

use timetravel_contract::ContractVersion;

fn version(text: &str) -> ContractVersion {
    ContractVersion::parse(text).expect("a version written major.minor")
}

#[test]
fn changes_gate_only_0_7_reads_changes() {
    for older in ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6"] {
        assert!(!version(older).timeline_changes(), "{older}");
    }
    assert!(version("0.7").timeline_changes());
}
