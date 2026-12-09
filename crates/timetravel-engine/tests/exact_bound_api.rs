//! EngineApi maps a boundary error from the exact layer (BR5.3, NFR1.2).
//!
//! The test sits in the engine's suite because it uses `EngineApi`; the exact
//! crate cannot depend on the engine.

use timetravel_contract::{ContractError, ErrorCode, decode_request, limits};
use timetravel_engine::api::{answer_with, map_exact_error};
use timetravel_exact::{ExactError, ExactFraction, MAX_MAGNITUDE};

fn frac(numerator: i128, denominator: i128) -> ExactFraction {
    ExactFraction::new(numerator, denominator).expect("a valid fraction")
}

#[test]
fn exact_d_engine_api_maps_a_supplied_boundary_error_to_unrepresentable_value() {
    const REQUEST: &str = r#"{"version":"0.1","tempo":{"value":"120","note":"quarter"},"meter":{"numerator":4,"denominator":4},"beatGrouping":[1,1,1,1],"sampleRate":48000,"startBar":1,"barCount":1,"divisions":[5,6]}"#;
    let request = decode_request(REQUEST.as_bytes()).expect("a valid request");

    // A genuine boundary error from the exact layer travels through EngineApi.
    let boundary = frac(MAX_MAGNITUDE, 1)
        .checked_add(frac(1, 1))
        .expect_err("one beyond the bound");
    assert_eq!(boundary, ExactError::Overflow);
    let error = answer_with(&request, |_| Err(boundary)).expect_err("an error, not a result");
    assert_eq!(error, ContractError::unrepresentable_value());
    assert_eq!(error.code, ErrorCode::UnrepresentableValue);
    assert_eq!(error.rule.as_deref(), Some("exact-value-bound"));
    let limit = error.limit.as_ref().expect("the limit is named");
    assert_eq!(limit.name, "exact-integer-magnitude");
    assert_eq!(limit.value, MAX_MAGNITUDE.to_string());
    assert_eq!(limit.value, limits::EXACT_INTEGER_MAGNITUDE);
    assert_eq!(map_exact_error(boundary), error);
}
