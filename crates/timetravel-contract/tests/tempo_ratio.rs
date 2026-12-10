//! Contract 0.5: the version, the gate method, the new limits and the new error
//! entries for the exact rational tempo.
//!
//! Written before the behaviour (the red state): this file names
//! `ContractVersion::tempo_forms`, `TempoForms`, the two limit constants and the
//! four error constructors, so it does not compile on the 0.4 tree.

use timetravel_contract::limits::{TEMPO_DENOMINATOR_DIGITS, TEMPO_NUMERATOR_DIGITS};
use timetravel_contract::{
    CURRENT_VERSION, ContractError, ContractVersion, LATEST_VERSION, Operation, SUPPORTED_VERSIONS,
    TempoForms, encode_error,
};

fn version(text: &str) -> ContractVersion {
    ContractVersion::parse(text).expect("a version written major.minor")
}

#[test]
fn tempo_ratio_the_supported_versions_are_0_1_to_0_8_and_0_1_stays_the_error_version() {
    assert_eq!(
        SUPPORTED_VERSIONS.as_slice(),
        ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"]
    );
    assert_eq!(LATEST_VERSION, "0.8");
    assert_eq!(CURRENT_VERSION, "0.1");
    assert_eq!(ContractVersion::latest().as_str(), "0.8");
    assert_eq!(ContractVersion::current().as_str(), "0.1");
    for supported in ["0.1", "0.2", "0.3", "0.4", "0.5", "0.6", "0.7", "0.8"] {
        assert!(version(supported).is_supported(), "{supported}");
    }
    for unsupported in ["0.9", "0.05", "0.50", "1.0", "99.0"] {
        assert!(!version(unsupported).is_supported(), "{unsupported}");
    }
}

#[test]
fn tempo_ratio_version_0_5_defines_all_ten_operations() {
    assert_eq!(version("0.5").operations(), &Operation::ALL);
    assert_eq!(version("0.5").operations().len(), 10);
    assert_eq!(version("0.4").operations(), &Operation::ALL);
}

#[test]
fn tempo_ratio_only_0_5_reads_a_ratio() {
    for older in ["0.1", "0.2", "0.3", "0.4"] {
        assert_eq!(
            version(older).tempo_forms(),
            TempoForms::DecimalOnly,
            "{older}"
        );
    }
    assert_eq!(version("0.5").tempo_forms(), TempoForms::DecimalOrRatio);
    // A version this build does not support never reaches the tempo; if asked,
    // it reads no ratio.
    for unsupported in ["0.9", "99.0"] {
        assert_eq!(
            version(unsupported).tempo_forms(),
            TempoForms::DecimalOnly,
            "{unsupported}"
        );
    }
}

#[test]
fn tempo_ratio_the_written_limits_are_12_numerator_digits_and_7_denominator_digits() {
    assert_eq!(TEMPO_NUMERATOR_DIGITS, 12);
    assert_eq!(TEMPO_DENOMINATOR_DIGITS, 7);
}

#[test]
fn tempo_ratio_the_new_errors_have_the_contract_wording() {
    let at_0_5 = version("0.5");
    assert_eq!(
        encode_error(&ContractError::tempo_ratio_text().at_version(&at_0_5)),
        r#"{"kind":"error","version":"0.5","code":"invalid-field","field":"tempo.value","rule":"tempo-ratio-text","message":"A ratio tempo must be written as two whole numbers separated by one slash, such as 400/3: digits only, with no sign, space or decimal point."}"#
    );
    assert_eq!(
        encode_error(&ContractError::tempo_numerator_digits().at_version(&at_0_5)),
        r#"{"kind":"error","version":"0.5","code":"limit-exceeded","field":"tempo.value","limit":{"name":"tempo-numerator-digits","value":"12"},"message":"Tempo ratio has more than 12 digits before the slash."}"#
    );
    assert_eq!(
        encode_error(&ContractError::tempo_denominator_digits().at_version(&at_0_5)),
        r#"{"kind":"error","version":"0.5","code":"limit-exceeded","field":"tempo.value","limit":{"name":"tempo-denominator-digits","value":"7"},"message":"Tempo ratio has more than 7 digits after the slash."}"#
    );
    assert_eq!(
        encode_error(&ContractError::tempo_ratio_denominator().at_version(&at_0_5)),
        r#"{"kind":"error","version":"0.5","code":"invalid-field","field":"tempo.value","rule":"tempo-ratio-denominator","message":"Tempo ratio denominator must be greater than zero."}"#
    );
}

#[test]
fn tempo_ratio_the_unsupported_version_error_lists_eight_versions() {
    assert_eq!(
        encode_error(&ContractError::unsupported_version("0.9")),
        r#"{"kind":"error","version":"0.1","requestedVersion":"0.9","code":"unsupported-version","message":"Contract version 0.9 is not supported. Supported versions: 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8.","supportedVersions":["0.1","0.2","0.3","0.4","0.5","0.6","0.7","0.8"]}"#
    );
}
