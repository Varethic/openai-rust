use openai::Omittable;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
fn Check<T: DeserializeOwned + Serialize>(sample: &str) {
    let original: Value = serde_json::from_str(sample).unwrap();
    let parsed: T = serde_json::from_value(original.clone()).unwrap();
    assert_eq!(serde_json::to_value(parsed).unwrap()["async"], true);
    let mut missing = original.clone();
    missing.as_object_mut().unwrap().remove("async");
    let parsed: T = serde_json::from_value(missing).unwrap();
    assert!(serde_json::to_value(parsed).unwrap().get("async").is_none());
    for value in [Value::Null, json!("true"), json!(1)] {
        let mut invalid = original.clone();
        invalid["async"] = value;
        assert!(serde_json::from_value::<T>(invalid).is_err());
    }
}
#[test]
fn ReservedAsyncField8() {
    Check::<openai::BetaPublic2Types::GenBetaBetaCustomToolParam>(
        r#"{"async":true,"name":"fixture","type":"custom","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","format":{"fixture":true}}"#,
    );
    let model:openai::BetaPublic2Types::GenBetaBetaCustomToolParam=serde_json::from_str(r#"{"async":true,"name":"fixture","type":"custom","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","format":{"fixture":true}}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField9() {
    Check::<openai::BetaPublic2Types::GenBetaBetaFunctionToolParam>(
        r#"{"async":true,"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
    );
    let model:openai::BetaPublic2Types::GenBetaBetaFunctionToolParam=serde_json::from_str(r#"{"async":true,"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField10() {
    Check::<openai::BetaPublic2Types::GenBetaBetaResponseCustomToolCallParam>(
        r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"namespace":"fixture"}"#,
    );
    let model:openai::BetaPublic2Types::GenBetaBetaResponseCustomToolCallParam=serde_json::from_str(r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"namespace":"fixture"}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField11() {
    Check::<openai::BetaPublic2Types::GenBetaBetaResponseFunctionToolCallParam>(
        r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#,
    );
    let model:openai::BetaPublic2Types::GenBetaBetaResponseFunctionToolCallParam=serde_json::from_str(r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","agent":{"agent_name":"fixture"},"caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
