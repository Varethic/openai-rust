use super::*;
use openai::IndexedResources::*;
use serde_json::{Value, json};

#[tokio::test]
async fn PinnedBetaResponseCreateAndRetrieveStreamingWire() -> TestResult {
    let params: GenBetaResponsesCreateRequest = serde_json::from_value(
        json!({"model":"fixture","input":"hello","openai-beta":["responses_multi_agent=v1"]}),
    )?;
    let fixture = Mock::Sse(
        "data: {\"type\":\"response.output_text.delta\",\"delta\":\"fixture\"}\n\ndata: [DONE]\n\n",
    )?;
    let client = fixture.Client()?;
    let mut reader = client.Beta().Responses().CreateStream(&params).await?;
    let event: Value = reader.NextJson().await?.ok_or("Missing response delta")?;
    assert_eq!(event["delta"], "fixture");
    assert!(reader.NextJson::<Value>().await?.is_none());
    assert!(reader.IsClosed());
    CheckEventWire(
        fixture.Finish()?,
        "POST",
        "/v1/responses",
        vec![("beta".into(), "true".into())],
        json!({"model":"fixture","input":"hello","stream":true}),
        Some("responses_multi_agent=v1".into()),
    )?;

    let params: GenBetaResponsesRetrieveRequest = serde_json::from_value(
        json!({"include":["file_search_call.results"],"include_obfuscation":true,"starting_after":0,"openai-beta":["responses_multi_agent=v1"]}),
    )?;
    let fixture = Mock::Sse("data: [DONE]\n\n")?;
    let client = fixture.Client()?;
    let mut reader = client
        .Beta()
        .Responses()
        .RetrieveStream("fixture/id", &params)
        .await?;
    reader.Close();
    assert!(reader.IsClosed());
    CheckEventWire(
        fixture.Finish()?,
        "GET",
        "/v1/responses/fixture%2Fid",
        vec![
            ("beta".into(), "true".into()),
            ("include".into(), "file_search_call.results".into()),
            ("include_obfuscation".into(), "true".into()),
            ("starting_after".into(), "0".into()),
            ("stream".into(), "true".into()),
        ],
        Value::Null,
        Some("responses_multi_agent=v1".into()),
    )?;
    Ok(())
}

#[tokio::test]
async fn PinnedLegacyCompletionsStreamAndRequiredNullablePrompt() -> TestResult {
    let params: GenCompletionsCreateRequest =
        serde_json::from_value(json!({"model":"fixture","prompt":null}))?;
    let fixture = Mock::Sse(
        "data: {\"id\":\"fixture\",\"object\":\"text_completion\",\"choices\":[]}\n\ndata: [DONE]\n\n",
    )?;
    let client = fixture.Client()?;
    let mut reader = client.Completions().CreateStream(&params).await?;
    assert_eq!(
        reader
            .NextJson::<Value>()
            .await?
            .ok_or("Missing completion")?["id"],
        "fixture"
    );
    assert!(reader.NextJson::<Value>().await?.is_none());
    assert!(reader.IsClosed());
    CheckEventWire(
        fixture.Finish()?,
        "POST",
        "/v1/completions",
        vec![],
        json!({"model":"fixture","prompt":null,"stream":true}),
        None,
    )?;
    assert!(
        serde_json::from_value::<GenCompletionsCreateRequest>(json!({"model":"fixture"})).is_err()
    );
    Ok(())
}
