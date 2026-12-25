// Exact public synthetic fixture values extracted from the pinned tests/lib/test_webhooks.py.
use base64::{Engine, engine::general_purpose::STANDARD};
use openai::{
    Client, Config, Models::Optional, Webhook::WebhookError, WebhookTypes::UnwrapWebhookEvent,
};
use ring::hmac;
use serde_json::{Value, json};
const TestSecret: &str = "whsec_RdvaYFYUXuIFuEbvZHwMfYFhUf7aMYjYcmM24+Aj40c=";
const TestPayload: &str = "{\"id\": \"evt_685c059ae3a481909bdc86819b066fb6\", \"object\": \"event\", \"created_at\": 1750861210, \"type\": \"response.completed\", \"data\": {\"id\": \"resp_123\"}}";
const TestTimestamp: i128 = 1750861210;
const TestWebhookId: &str = "wh_685c059ae39c8190af8c71ed1022a24d";
const TestSignature: &str = "v1,gUAg4R2hWouRZqRQG4uJypNS8YK885G838+EHb4nKBY=";

type TestResult = Result<(), Box<dyn std::error::Error>>;
fn Headers<'a>(timestamp: &'a str, signature: &'a str) -> [(&'a str, &'a str); 3] {
    [
        ("webhook-signature", signature),
        ("webhook-timestamp", timestamp),
        ("webhook-id", TestWebhookId),
    ]
}
fn Signed(payload: &[u8]) -> String {
    let secret = STANDARD
        .decode(TestSecret.strip_prefix("whsec_").unwrap())
        .unwrap();
    let key = hmac::Key::new(hmac::HMAC_SHA256, &secret);
    let prefix = format!("{TestWebhookId}.{TestTimestamp}.");
    let mut mac = hmac::Context::with_key(&key);
    mac.update(prefix.as_bytes());
    mac.update(payload);
    format!("v1,{}", STANDARD.encode(mac.sign().as_ref()))
}
fn ClientFixture(configured: bool) -> Result<Client, openai::Error> {
    let config = Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?;
    Client::New(if configured {
        config.WithWebhookSecret(TestSecret)?
    } else {
        config
    })
}
fn AssertMismatch(error: WebhookError) {
    assert_eq!(error, WebhookError::Mismatch);
    assert!(
        error
            .to_string()
            .contains("The given webhook signature does not match")
    );
}
#[test]
fn PinnedWebhookExactSignedResponseAndClientSecret() -> TestResult {
    assert_eq!(Signed(TestPayload.as_bytes()), TestSignature);
    let stamp = TestTimestamp.to_string();
    let headers = Headers(&stamp, TestSignature);
    for configured in [false, true] {
        let client = ClientFixture(configured)?;
        let resource = client.Webhooks();
        let secret = if configured { None } else { Some(TestSecret) };
        let event = resource.UnwrapAt(TestPayload.as_bytes(), &headers, secret, TestTimestamp)?;
        let UnwrapWebhookEvent::ResponseCompleted(typed) = &event else {
            panic!("response event required")
        };
        assert_eq!(typed.id, "evt_685c059ae3a481909bdc86819b066fb6");
        assert_eq!(typed.createdAt, 1750861210);
        let expected: Value = serde_json::from_str(TestPayload)?;
        assert_eq!(serde_json::to_value(event)?, expected);
        assert_eq!(
            resource.UnwrapRawAt(TestPayload.as_bytes(), &headers, secret, TestTimestamp)?,
            expected
        );
        resource.VerifySignatureAt(TestPayload.as_bytes(), &headers, secret, TestTimestamp, 300)?;
        let owned = TestPayload.as_bytes().to_vec();
        resource.VerifySignatureAt(&owned, &headers, secret, TestTimestamp, 300)?;
    }
    Ok(())
}
#[test]
fn PinnedWebhookExactSafetyEventsAndTampering() -> TestResult {
    let client = ClientFixture(false)?;
    let resource = client.Webhooks();
    let stamp = TestTimestamp.to_string();
    for eventType in ["safety.warning_issued", "safety.deactivation_issued"] {
        let payload = format!(
            r#"{{"id": "evt_safety_test", "object": "event", "created_at": {TestTimestamp}, "type": "{eventType}", "data": {{"id": "case_test"}}}}"#
        );
        let signature = Signed(payload.as_bytes());
        let headers = Headers(&stamp, &signature);
        let event = resource.UnwrapAt(
            payload.as_bytes(),
            &headers,
            Some(TestSecret),
            TestTimestamp,
        )?;
        match (&event, eventType) {
            (UnwrapWebhookEvent::SafetyWarningIssued(value), "safety.warning_issued") => {
                assert_eq!(value.data.id, "case_test")
            }
            (UnwrapWebhookEvent::SafetyDeactivationIssued(value), "safety.deactivation_issued") => {
                assert_eq!(value.data.id, "case_test")
            }
            _ => panic!("unexpected safety event variant"),
        }
        assert_eq!(
            serde_json::to_value(event)?,
            serde_json::from_str::<Value>(&payload)?
        );
        for tampered in [payload.replace("case_test", "case_tampered"), "{".into()] {
            AssertMismatch(
                resource
                    .UnwrapAt(
                        tampered.as_bytes(),
                        &headers,
                        Some(TestSecret),
                        TestTimestamp,
                    )
                    .unwrap_err(),
            );
        }
        AssertMismatch(
            resource
                .UnwrapAt(
                    payload.as_bytes(),
                    &headers,
                    Some("wrong_safety_webhook_secret"),
                    TestTimestamp,
                )
                .unwrap_err(),
        );
    }
    Ok(())
}
#[test]
fn PinnedWebhookExactAgentLifecycleEvents() -> TestResult {
    let client = ClientFixture(false)?;
    let resource = client.Webhooks();
    let stamp = TestTimestamp.to_string();
    for eventType in ["agent.environment.suspended", "agent.environment.expired"] {
        let payload = format!(
            r#"{{"id": "evt_agent_environment_test", "object": "event", "created_at": {TestTimestamp}, "type": "{eventType}", "data": {{"id": "ccarenv_test"}}}}"#
        );
        let signature = Signed(payload.as_bytes());
        let event = resource.UnwrapAt(
            payload.as_bytes(),
            &Headers(&stamp, &signature),
            Some(TestSecret),
            TestTimestamp,
        )?;
        match (&event, eventType) {
            (
                UnwrapWebhookEvent::AgentEnvironmentSuspended(value),
                "agent.environment.suspended",
            ) => assert_eq!(value.data.id, "ccarenv_test"),
            (UnwrapWebhookEvent::AgentEnvironmentExpired(value), "agent.environment.expired") => {
                assert_eq!(value.data.id, "ccarenv_test")
            }
            _ => panic!("unexpected environment event variant"),
        }
        assert_eq!(
            serde_json::to_value(event)?,
            serde_json::from_str::<Value>(&payload)?
        );
    }
    Ok(())
}
#[test]
fn PinnedWebhookExactSipIncomingMediaSecurityAllTwelveCases() -> TestResult {
    let client = ClientFixture(false)?;
    let resource = client.Webhooks();
    let stamp = TestTimestamp.to_string();
    for eventType in [
        "live.call.incoming",
        "live.transport.incoming",
        "realtime.call.incoming",
    ] {
        for media in [
            None,
            Some("rtp"),
            Some("srtp"),
            Some("future_media_security"),
        ] {
            let (idKey, id) = if eventType == "realtime.call.incoming" {
                ("call_id", "rtc_test")
            } else {
                ("session_id", "live_test")
            };
            let extraType = if eventType == "live.transport.incoming" {
                r#", "type": "sip""#
            } else {
                ""
            };
            let mediaPart = media
                .map(|v| format!(r#", "sip_media_security": "{v}""#))
                .unwrap_or_default();
            let payload = format!(
                r#"{{"id": "evt_sip_test", "object": "event", "created_at": {TestTimestamp}, "type": "{eventType}", "data": {{"{idKey}": "{id}", "sip_headers": [{{"name": "X-Test", "value": "example"}}]{extraType}{mediaPart}}}}}"#
            );
            let signature = Signed(payload.as_bytes());
            let event = resource.UnwrapAt(
                payload.as_bytes(),
                &Headers(&stamp, &signature),
                Some(TestSecret),
                TestTimestamp,
            )?;
            let projection = match &event {
                UnwrapWebhookEvent::LiveCallIncoming(value)
                    if eventType == "live.call.incoming" =>
                {
                    &value.data.sipMediaSecurity
                }
                UnwrapWebhookEvent::LiveTransportIncoming(value)
                    if eventType == "live.transport.incoming" =>
                {
                    &value.data.sipMediaSecurity
                }
                UnwrapWebhookEvent::RealtimeCallIncoming(value)
                    if eventType == "realtime.call.incoming" =>
                {
                    &value.data.sipMediaSecurity
                }
                _ => panic!("unexpected SIP variant"),
            };
            match (projection, media) {
                (Optional::Missing, None) => (),
                (Optional::Value(actual), Some(expected)) => assert_eq!(actual, expected),
                _ => panic!("unexpected omission/typed media value"),
            }
            let expected: Value = serde_json::from_str(&payload)?;
            assert_eq!(serde_json::to_value(event)?, expected);
            assert_eq!(
                expected["data"]["sip_headers"],
                json!([{"name":"X-Test","value":"example"}])
            );
        }
    }
    Ok(())
}
#[test]
fn PinnedWebhookExactMissingSecretAndEachSingleHeader() -> TestResult {
    let client = ClientFixture(false)?;
    let resource = client.Webhooks();
    let stamp = TestTimestamp.to_string();
    let headers = Headers(&stamp, TestSignature);
    for error in [
        resource
            .UnwrapAt(TestPayload.as_bytes(), &headers, None, TestTimestamp)
            .unwrap_err(),
        resource
            .VerifySignatureAt(TestPayload.as_bytes(), &headers, None, TestTimestamp, 300)
            .unwrap_err(),
    ] {
        assert_eq!(error, WebhookError::MissingSecret);
        assert!(
            error
                .to_string()
                .contains("The webhook secret must either be set")
        );
    }
    for missing in ["webhook-signature", "webhook-timestamp", "webhook-id"] {
        let subset: Vec<_> = headers.into_iter().filter(|(k, _)| *k != missing).collect();
        let error = resource
            .VerifySignatureAt(
                TestPayload.as_bytes(),
                &subset,
                Some(TestSecret),
                TestTimestamp,
                300,
            )
            .unwrap_err();
        assert_eq!(error, WebhookError::MissingHeader(missing));
        assert!(
            error
                .to_string()
                .contains(&format!("Could not find {missing} header"))
        );
    }
    Ok(())
}
#[test]
fn PinnedWebhookExactMismatchAndMultipleSignatures() -> TestResult {
    let client = ClientFixture(false)?;
    let resource = client.Webhooks();
    let stamp = TestTimestamp.to_string();
    AssertMismatch(
        resource
            .VerifySignatureAt(
                TestPayload.as_bytes(),
                &Headers(&stamp, TestSignature),
                Some("invalid_secret"),
                TestTimestamp,
                300,
            )
            .unwrap_err(),
    );
    let multiple = format!("v1,invalid_signature {TestSignature}");
    resource.VerifySignatureAt(
        TestPayload.as_bytes(),
        &Headers(&stamp, &multiple),
        Some(TestSecret),
        TestTimestamp,
        300,
    )?;
    for signature in [
        "v1,invalid_signature1 v1,invalid_signature2",
        "v1,dummy_signature",
    ] {
        AssertMismatch(
            resource
                .VerifySignatureAt(
                    TestPayload.as_bytes(),
                    &Headers(&stamp, signature),
                    Some(TestSecret),
                    TestTimestamp,
                    300,
                )
                .unwrap_err(),
        );
    }
    Ok(())
}
#[test]
fn PinnedWebhookExactReplayAndCustomTolerance() -> TestResult {
    let client = ClientFixture(false)?;
    let resource = client.Webhooks();
    for (delta, expected, message) in [
        (-400, WebhookError::TooOld, "Webhook timestamp is too old"),
        (400, WebhookError::TooNew, "Webhook timestamp is too new"),
    ] {
        let stamp = (TestTimestamp + delta).to_string();
        let error = resource
            .VerifySignatureAt(
                TestPayload.as_bytes(),
                &Headers(&stamp, "v1,dummy_signature"),
                Some(TestSecret),
                TestTimestamp,
                300,
            )
            .unwrap_err();
        assert_eq!(error, expected);
        assert!(error.to_string().contains(message));
    }
    let old = (TestTimestamp - 400).to_string();
    AssertMismatch(
        resource
            .VerifySignatureAt(
                TestPayload.as_bytes(),
                &Headers(&old, "v1,dummy_signature"),
                Some(TestSecret),
                TestTimestamp,
                600,
            )
            .unwrap_err(),
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWebhookSameSynchronousVerificationInsideNativeTasks() -> TestResult {
    // Python async client tests call the synchronous webhook verification API directly.
    // Run the same seven exact portable matrices inside an actual native task.
    tokio::task::spawn_blocking(|| -> Result<(), String> {
        for check in [
            PinnedWebhookExactSignedResponseAndClientSecret,
            PinnedWebhookExactSafetyEventsAndTampering,
            PinnedWebhookExactAgentLifecycleEvents,
            PinnedWebhookExactSipIncomingMediaSecurityAllTwelveCases,
            PinnedWebhookExactMissingSecretAndEachSingleHeader,
            PinnedWebhookExactMismatchAndMultipleSignatures,
            PinnedWebhookExactReplayAndCustomTolerance,
        ] {
            check().map_err(|e| e.to_string())?;
        }
        Ok(())
    })
    .await??;
    Ok(())
}
