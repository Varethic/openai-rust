use super::*;
use openai::{Client, Config, Error, IndexedNextPage, RequestOptions};
use serde_json::json;

#[tokio::test]
async fn AdminCredentialsDoNotFallThroughOrLeak() -> TestResult {
    let input: GenAdminOrganizationAdminApiKeysCreateRequest =
        serde_json::from_value(json!({"name":"fixture"}))?;
    let response = json!({"created_at":1,"id":"fixture","object":"organization.admin_api_key",
      "owner":{},"redacted_value":"fixture","value":"fake-issued-admin-secret"});
    let mock = Mock::New(&response.to_string())?;
    let client =
        mock.ClientWith(Config::New("ordinary-key-must-not-leak")?.WithAdminKey("fixture")?)?;
    let result = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .Create(&input)
        .await?;
    assert_eq!(result.value, "fake-issued-admin-secret");
    assert!(!format!("{result:?} {client:?}").contains("fake-issued-admin-secret"));
    assert!(!format!("{client:?}").contains("ordinary-key-must-not-leak"));
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/admin_api_keys",
        vec![],
        json!({"name":"fixture"}),
        None,
    )?;

    let mock = Mock::New(r#"{"object":"list","data":[]}"#)?;
    let client =
        mock.ClientWith(Config::New("fixture")?.WithAdminKey("admin-key-must-not-leak")?)?;
    client.Models().List().await?;
    CheckWire(
        mock.Finish()?,
        "GET",
        "/v1/models",
        vec![],
        Value::Null,
        None,
    )?;

    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(matches!(
        client
            .Admin()
            .Organization()
            .AdminApiKeys()
            .Create(&input)
            .await,
        Err(Error::InvalidRequest(_))
    ));
    let only = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(matches!(
        only.Models().List().await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(Config::AdminOnly("fake\r\nkey").is_err());
    Ok(())
}

#[tokio::test]
async fn AdminWebhookCreationNeverRetriesEvenWithExplicitReplayOptions() -> TestResult {
    let input: GenAdminOrganizationWebhooksCreateRequest = serde_json::from_value(json!({
      "name":"fixture","url":"https://example.invalid/webhook","event_types":["response.completed"]
    }))?;
    let mock = Mock::Status(
        r#"{"error":{"message":"fixture"}}"#,
        "429 Too Many Requests",
    )?;
    let client = mock.ClientWith(Config::AdminOnly("fixture")?)?;
    let prepared = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareCreate(&input)?
        .WithOptions(
            RequestOptions::New()
                .WithMaxRetries(3)?
                .WithIdempotencyKey("fixture")?,
        );
    assert!(
        matches!(prepared.Send(&client).await,Err(Error::Api(error)) if error.status.as_u16()==429)
    );
    CheckWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints",
        vec![],
        serde_json::to_value(input)?,
        None,
    )?;
    Ok(())
}

#[test]
fn AdminExactNextAndTokenPageContinuations() -> TestResult {
    let value = json!({"data":[{"id":"not-the-token"}],"next":"opaque","has_more":true});
    let next: IndexedNextPage<Value, false> = serde_json::from_value(value.clone())?;
    let token: IndexedNextPage<Value, true> = serde_json::from_value(value)?;
    assert_eq!(next.NextQuery(), Some(("after", "opaque".into())));
    assert_eq!(token.NextQuery(), Some(("page", "opaque".into())));
    let empty = json!({"data":[],"has_more":true,"next":"opaque"});
    assert!(
        serde_json::from_value::<IndexedNextPage<Value, false>>(empty.clone())?
            .NextQuery()
            .is_none()
    );
    assert_eq!(
        serde_json::from_value::<IndexedNextPage<Value, true>>(empty)?.NextQuery(),
        Some(("page", "opaque".into()))
    );
    let stop = json!({"data":[{"id":"id"}],"has_more":false,"next":"opaque"});
    assert!(
        serde_json::from_value::<IndexedNextPage<Value, true>>(stop)?
            .NextQuery()
            .is_none()
    );
    Ok(())
}

#[test]
fn AdminExternalKeyUnionChecksDiscriminatorAndRequiredFields() {
    let missing =
        json!({"type":"aws","name":"fixture","kms_arn":"fixture","external_id":"fixture"});
    let mixed = json!({"type":"aws","name":"fixture","kms_arn":"fixture","external_id":"fixture","role_arn":"fixture","key_name":"wrong-provider"});
    for invalid in [missing, mixed, json!({"type":"unknown","name":"fixture"})] {
        assert!(
            serde_json::from_value::<GenAdminOrganizationExternalKeysCreateRequest>(invalid)
                .is_err()
        );
    }
}
