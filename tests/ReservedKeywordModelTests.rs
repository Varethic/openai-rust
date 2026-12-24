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
fn ReservedAsyncField1() {
    Check::<openai::CommonPublicTypes::GenResponsesResponseCustomToolCallParam>(
        r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture"}"#,
    );
    let model:openai::CommonPublicTypes::GenResponsesResponseCustomToolCallParam=serde_json::from_str(r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture"}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField2() {
    Check::<openai::CommonPublicTypes::GenResponsesResponseFunctionToolCallParam>(
        r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#,
    );
    let model:openai::CommonPublicTypes::GenResponsesResponseFunctionToolCallParam=serde_json::from_str(r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField3() {
    Check::<openai::ResponsePublic1Types::GenResponsesCustomToolParam>(
        r#"{"async":true,"name":"fixture","type":"custom","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","format":{"fixture":true}}"#,
    );
    let model:openai::ResponsePublic1Types::GenResponsesCustomToolParam=serde_json::from_str(r#"{"async":true,"name":"fixture","type":"custom","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","format":{"fixture":true}}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField4() {
    Check::<openai::ResponsePublic1Types::GenResponsesFunctionToolParam>(
        r#"{"async":true,"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
    );
    let model:openai::ResponsePublic1Types::GenResponsesFunctionToolParam=serde_json::from_str(r#"{"async":true,"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField5() {
    Check::<openai::ResponsePublic1Types::GenResponsesResponseCustomToolCallParam>(
        r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture"}"#,
    );
    let model:openai::ResponsePublic1Types::GenResponsesResponseCustomToolCallParam=serde_json::from_str(r#"{"async":true,"call_id":"fixture","input":"fixture","name":"fixture","type":"custom_tool_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture"}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField6() {
    Check::<openai::ResponsePublic1Types::GenResponsesResponseFunctionToolCallParam>(
        r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#,
    );
    let model:openai::ResponsePublic1Types::GenResponsesResponseFunctionToolCallParam=serde_json::from_str(r#"{"async":true,"arguments":"fixture","call_id":"fixture","name":"fixture","type":"function_call","id":"fixture","caller":{"fixture":true},"namespace":"fixture","status":"in_progress"}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField7() {
    Check::<openai::BetaPublic1Types::GenBetaAgentToolParamAgentToolConfigParamFunction>(
        r#"{"async":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","defer_loading":true}"#,
    );
    let model:openai::BetaPublic1Types::GenBetaAgentToolParamAgentToolConfigParamFunction=serde_json::from_str(r#"{"async":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","defer_loading":true}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
#[test]
fn ReservedAsyncField12() {
    Check::<openai::BetaPublic4Types::GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction>(r#"{"async":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","defer_loading":true}"#);
    let model:openai::BetaPublic4Types::GenBetaPersistedAgentToolParamPersistedAgentToolConfigParamFunction=serde_json::from_str(r#"{"async":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","defer_loading":true}"#).unwrap();
    let field: Omittable<bool> = model.wireAsync;
    assert!(matches!(field, Omittable::Value(true)));
}
