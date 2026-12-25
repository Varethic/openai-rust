#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use base64::{Engine, engine::general_purpose::STANDARD};
use openai::{
    Embeddings::{EmbeddingCreateRequest, EmbeddingEncoding, EmbeddingResponse, EmbeddingVector},
    RequestOptions,
};
use serde_json::{Value, json};
#[tokio::test]
async fn PinnedEmbeddingEndpointEveryFormatAndResponseMode() -> TestResult {
    let expectedValues = json!([0.125, -2.5, 3.75]);
    let encoded = STANDARD.encode(
        [0.125f32, -2.5, 3.75]
            .into_iter()
            .flat_map(f32::to_le_bytes)
            .collect::<Vec<_>>(),
    );
    for format in [
        None,
        Some(EmbeddingEncoding::Float),
        Some(EmbeddingEncoding::Base64),
    ] {
        for mode in ["normal", "raw", "streaming"] {
            let inputVector = if format == Some(EmbeddingEncoding::Float) {
                expectedValues.clone()
            } else {
                json!(encoded)
            };
            let body=json!({"data":[{"embedding":inputVector,"index":0,"object":"embedding"}],"model":"text-embedding-3-small","object":"list","usage":{"prompt_tokens":1,"total_tokens":1}}).to_string();
            let fixture = Mock::New(&body)?;
            let client = fixture.Client()?;
            let mut request = EmbeddingCreateRequest::New("text-embedding-3-small", "test input");
            request.user = Some("fake-user".into());
            request.dimensions = Some(3);
            request.encodingFormat = format;
            let resource = client.Embeddings();
            let response: EmbeddingResponse = match mode {
                "normal" => resource.Create(&request).await?,
                "raw" => {
                    let raw = resource.CreateRawParsed(&request).await?;
                    assert_eq!(raw.Raw().Body(), body.as_bytes());
                    raw.Parse()?
                }
                _ => {
                    let mut opened = resource
                        .OpenCreate(&request, &RequestOptions::New())
                        .await?;
                    let mut bytes = Vec::new();
                    assert!(!opened.Stream().IsClosed());
                    while let Some(chunk) = opened.Stream().Next().await? {
                        bytes.extend(chunk);
                    }
                    assert_eq!(bytes, body.as_bytes());
                    assert!(opened.Stream().IsClosed());
                    opened.ParseBody(&bytes)?
                }
            };
            let expectedFormat = if format == Some(EmbeddingEncoding::Float) {
                "float"
            } else {
                "base64"
            };
            let expectedVector = if format == Some(EmbeddingEncoding::Base64) {
                json!(encoded)
            } else {
                expectedValues.clone()
            };
            assert_eq!(
                serde_json::to_value(&response.data[0].embedding)?,
                expectedVector
            );
            if format == Some(EmbeddingEncoding::Base64) {
                assert!(matches!(
                    response.data[0].embedding,
                    EmbeddingVector::Base64(_)
                ));
            }
            assert_eq!(response.model, "text-embedding-3-small");
            let captured = fixture.Finish()?;
            assert_eq!(captured.method, "POST");
            assert_eq!(captured.target, "/v1/embeddings");
            assert_eq!(
                serde_json::from_slice::<Value>(&captured.body)?,
                json!({"input":"test input","model":"text-embedding-3-small","user":"fake-user","dimensions":3,"encoding_format":expectedFormat})
            );
        }
    }
    Ok(())
}
