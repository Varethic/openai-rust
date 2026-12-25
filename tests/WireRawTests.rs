#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{
    StrictStableResources::GenModel,
    WireContract::{
        ParseBoundedWireJson, PlanBodyValidation, ValidateIndexedPlanBody,
        ValidateRawRouteResponse, WireFailureKind, WireRawError, WireRawJsonFailure,
        WireValidation, WireValidationLimits,
    },
};
use serde_json::{Value, json};

#[test]
fn StrictOriginalWireRejectsDuplicationTrailingAndBounds() -> TestResult {
    let limits = WireValidationLimits::default();
    assert_eq!(
        ParseBoundedWireJson(br#"{"nested":{"value":null},"list":[1,true,"x"]}"#, limits)?,
        json!({"nested":{"value":null},"list":[1,true,"x"]})
    );
    for bytes in [
        br#"{"x":1,"x":2}"#.as_slice(),
        br#"{"nested":{"x":1,"\u0078":2}}"#.as_slice(),
        br#"[{"a":1,"a":2}]"#.as_slice(),
    ] {
        assert!(matches!(
            ParseBoundedWireJson(bytes, limits),
            Err(WireRawError::Json(WireRawJsonFailure::DuplicateMember))
        ));
    }
    for bytes in [b"{".as_slice(), b"{}[]".as_slice(), b"1e999".as_slice()] {
        assert!(matches!(
            ParseBoundedWireJson(bytes, limits),
            Err(WireRawError::Json(WireRawJsonFailure::InvalidJson))
        ));
    }
    for (bytes, l) in [
        (
            b"{}".as_slice(),
            WireValidationLimits {
                maxBytes: 1,
                ..limits
            },
        ),
        (
            b"[[1]]".as_slice(),
            WireValidationLimits {
                maxDepth: 2,
                ..limits
            },
        ),
        (
            b"[1,2]".as_slice(),
            WireValidationLimits {
                maxNodes: 2,
                ..limits
            },
        ),
    ] {
        assert!(matches!(
            ParseBoundedWireJson(bytes, l),
            Err(WireRawError::Json(WireRawJsonFailure::Limit))
        ));
    }
    Ok(())
}

#[tokio::test]
async fn ActualTypedRawModelResultHasCompleteSourceValidationAndOriginalBytes() -> TestResult {
    let fixture = r#"{"id":"fixture-model","object":"model","created":1,"owned_by":"fixture","future":{"nullable":null}}"#;
    let mock = Mock::New(fixture)?;
    let client = mock.Client()?;
    let strict = client.StrictStable();
    let resource = strict.Models();
    let plan = resource.PrepareRetrieve("fixture-model")?;
    let limits = WireValidationLimits::default();
    assert!(matches!(
        ValidateIndexedPlanBody("client.models.retrieve", &plan, limits)?,
        PlanBodyValidation::Absent
    ));
    let raw = plan.SendRaw(&client).await?;
    let validated = ValidateRawRouteResponse::<GenModel>("client.models.retrieve", &raw, limits)?;
    assert_eq!(validated.validation, WireValidation::Complete);
    assert_eq!(validated.value.id, "fixture-model");
    assert_eq!(
        validated.value.additional.get("future"),
        Some(&json!({"nullable":null}))
    );
    assert_eq!(raw.Body(), fixture.as_bytes());
    let record = mock.Finish()?;
    assert_eq!(record.method, "GET");
    assert_eq!(record.target, "/v1/models/fixture-model");
    Ok(())
}

#[tokio::test]
async fn ActualRawRouteRejectsBadSourceShapeAndPreservesErrorBody() -> TestResult {
    let limits = WireValidationLimits::default();
    for (fixture, expected) in [
        (
            r#"{"id":"model","object":"model","created":1}"#,
            Some(WireFailureKind::MissingRequiredField),
        ),
        (
            r#"{"id":"model","object":"not-model","created":1,"owned_by":"fixture"}"#,
            Some(WireFailureKind::LiteralMismatch),
        ),
        (
            r#"{"id":"model","id":"other","object":"model","created":1,"owned_by":"fixture"}"#,
            None,
        ),
    ] {
        let mock = Mock::New(fixture)?;
        let client = mock.Client()?;
        let raw = client
            .RequestRaw(reqwest::Method::GET, "models/model", &[], None)
            .await?;
        let result = ValidateRawRouteResponse::<GenModel>("client.models.retrieve", &raw, limits);
        if let Some(kind) = expected {
            assert!(matches!(result,Err(WireRawError::Contract(error)) if error.kind==kind));
        } else {
            assert!(matches!(
                result,
                Err(WireRawError::Json(WireRawJsonFailure::DuplicateMember))
            ));
        }
        assert_eq!(raw.Body(), fixture.as_bytes());
        assert_eq!(mock.Finish()?.target, "/v1/models/model");
    }
    Ok(())
}

#[tokio::test]
async fn RawRouteValidationDoesNotInventJsonForBinaryOperation() -> TestResult {
    let mock = Mock::New("{}")?;
    let client = mock.Client()?;
    let raw = client
        .RequestRaw(reqwest::Method::GET, "files/f/content", &[], None)
        .await?;
    let result = ValidateRawRouteResponse::<Value>(
        "client.files.content",
        &raw,
        WireValidationLimits::default(),
    );
    assert!(
        matches!(result,Err(WireRawError::Contract(error)) if error.kind==WireFailureKind::UnmodeledRouteLocation)
    );
    assert_eq!(raw.Body(), b"{}");
    assert_eq!(mock.Finish()?.target, "/v1/files/f/content");
    Ok(())
}

#[test]
fn GraderRunStructuredMetadataRequiredWireAliasesArePreserved() -> TestResult {
    use openai::{DataPublic1Types, StrictStableResources};
    use serde::{Serialize, de::DeserializeOwned};
    fn Check<T: DeserializeOwned + Serialize>(expected: &Value) -> TestResult {
        let decoded: T = serde_json::from_value(expected.clone())?;
        assert_eq!(serde_json::to_value(decoded)?, expected.clone());
        let mut missing = expected.clone();
        missing
            .as_object_mut()
            .expect("fixture")
            .remove("model_grader_token_usage_per_model");
        assert!(serde_json::from_value::<T>(missing).is_err());
        for key in [
            "model_grader_parse_error",
            "model_grader_refusal_error",
            "model_grader_server_error",
        ] {
            let mut missing = expected.clone();
            missing["metadata"]["errors"]
                .as_object_mut()
                .expect("fixture errors")
                .remove(key);
            assert!(serde_json::from_value::<T>(missing.clone()).is_err());
            missing["metadata"]["errors"][key] = Value::Null;
            assert!(serde_json::from_value::<T>(missing).is_err());
        }
        let mut optional = expected.clone();
        optional["metadata"]["errors"]
            .as_object_mut()
            .expect("fixture errors")
            .remove("model_grader_server_error_details");
        let decoded: T = serde_json::from_value(optional.clone())?;
        assert_eq!(serde_json::to_value(decoded)?, optional);
        optional["metadata"]["errors"]["model_grader_server_error_details"] = Value::Null;
        let decoded: T = serde_json::from_value(optional.clone())?;
        assert_eq!(serde_json::to_value(decoded)?, optional);
        Ok(())
    }
    let fixtures: Value = serde_json::from_str(include_str!("fixtures/RouteWireFixtures.json"))?;
    let expected = fixtures["rows"]
        .as_array()
        .expect("source fixture rows")
        .iter()
        .find(|row| {
            row["operation"] == "client.fine_tuning.alpha.graders.run"
                && row["location"] == "Result"
        })
        .and_then(|row| row.get("rich"))
        .expect("exact grader rich result");
    Check::<StrictStableResources::GenFineTuningAlphaGraderRunResponse>(expected)?;
    Check::<DataPublic1Types::GenFineTuningAlphaGraderRunResponse>(expected)?;
    Ok(())
}
