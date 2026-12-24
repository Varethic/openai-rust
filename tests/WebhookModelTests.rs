// Generated actual verification+typed event decode fixtures for each source arm.
use base64::{Engine, engine::general_purpose::STANDARD};
use openai::{Webhook::WebhookVerifier, WebhookTypes::*};
use ring::hmac;
use serde_json::Value;
fn Verify(sample: &str) -> UnwrapWebhookEvent {
    let now = 1750000000i128;
    let timestamp = now.to_string();
    let key = hmac::Key::new(hmac::HMAC_SHA256, b"synthetic-event-secret");
    let input = format!("evt_synthetic.{timestamp}.{sample}");
    let signature = format!(
        "v1,{}",
        STANDARD.encode(hmac::sign(&key, input.as_bytes()).as_ref())
    );
    let headers = [
        ("webhook-id", "evt_synthetic"),
        ("webhook-timestamp", &timestamp),
        ("webhook-signature", &signature),
    ];
    WebhookVerifier::New("synthetic-event-secret")
        .unwrap()
        .UnwrapAt(sample.as_bytes(), &headers, now)
        .unwrap()
}
#[test]
fn WebhookModelAgentEnvironmentExpired() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"agent.environment.expired"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentEnvironmentExpired(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.environment.expired");
}
#[test]
fn WebhookModelAgentEnvironmentFailed() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"agent.environment.failed"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentEnvironmentFailed(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.environment.failed");
}
#[test]
fn WebhookModelAgentEnvironmentReady() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"agent.environment.ready"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentEnvironmentReady(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.environment.ready");
}
#[test]
fn WebhookModelAgentEnvironmentSuspended() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"agent.environment.suspended"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentEnvironmentSuspended(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.environment.suspended");
}
#[test]
fn WebhookModelAgentSessionActionRequired() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture","required_action":{"type":"computer_use_approval_request"}},"object":"event","type":"agent.session.action_required"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentSessionActionRequired(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.session.action_required");
}
#[test]
fn WebhookModelAgentSessionCreated() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture","environment_type":"fixture","connect":{"remote_url":"fixture"},"environment_id":"fixture"},"object":"event","type":"agent.session.created"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentSessionCreated(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.session.created");
}
#[test]
fn WebhookModelAgentSessionFailed() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture","environment_type":"fixture","environment_id":"fixture"},"object":"event","type":"agent.session.failed"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::AgentSessionFailed(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.session.failed");
}
#[test]
fn WebhookModelAgentSessionIdle() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture","environment_type":"fixture","environment_id":"fixture"},"object":"event","type":"agent.session.idle"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::AgentSessionIdle(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.session.idle");
}
#[test]
fn WebhookModelAgentSessionInProgress() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture","environment_type":"fixture","environment_id":"fixture"},"object":"event","type":"agent.session.in_progress"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::AgentSessionInProgress(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "agent.session.in_progress");
}
#[test]
fn WebhookModelBatchCancelled() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"batch.cancelled","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::BatchCancelled(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "batch.cancelled");
}
#[test]
fn WebhookModelBatchCompleted() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"batch.completed","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::BatchCompleted(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "batch.completed");
}
#[test]
fn WebhookModelBatchExpired() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"batch.expired","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::BatchExpired(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "batch.expired");
}
#[test]
fn WebhookModelBatchFailed() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"batch.failed","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::BatchFailed(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "batch.failed");
}
#[test]
fn WebhookModelEvalRunCanceled() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"eval.run.canceled","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::EvalRunCanceled(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "eval.run.canceled");
}
#[test]
fn WebhookModelEvalRunFailed() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"eval.run.failed","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::EvalRunFailed(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "eval.run.failed");
}
#[test]
fn WebhookModelEvalRunSucceeded() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"eval.run.succeeded","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::EvalRunSucceeded(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "eval.run.succeeded");
}
#[test]
fn WebhookModelFineTuningJobCancelled() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"fine_tuning.job.cancelled","object":"event"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::FineTuningJobCancelled(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "fine_tuning.job.cancelled");
}
#[test]
fn WebhookModelFineTuningJobFailed() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"fine_tuning.job.failed","object":"event"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::FineTuningJobFailed(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "fine_tuning.job.failed");
}
#[test]
fn WebhookModelFineTuningJobSucceeded() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"fine_tuning.job.succeeded","object":"event"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::FineTuningJobSucceeded(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "fine_tuning.job.succeeded");
}
#[test]
fn WebhookModelLiveCallIncoming() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"session_id":"fixture","sip_headers":[{"name":"fixture","value":"fixture"}],"sip_media_security":"fixture"},"type":"live.call.incoming","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::LiveCallIncoming(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "live.call.incoming");
}
#[test]
fn WebhookModelLiveTransportConnected() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"session_id":"fixture","type":"webrtc"},"object":"event","type":"live.transport.connected"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::LiveTransportConnected(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "live.transport.connected");
}
#[test]
fn WebhookModelLiveTransportIncoming() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"session_id":"fixture","sip_headers":[{"name":"fixture","value":"fixture"}],"type":"sip","sip_media_security":"fixture"},"type":"live.transport.incoming","object":"event"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::LiveTransportIncoming(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "live.transport.incoming");
}
#[test]
fn WebhookModelRealtimeCallIncoming() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"call_id":"fixture","sip_headers":[{"name":"fixture","value":"fixture"}],"sip_media_security":"fixture"},"type":"realtime.call.incoming","object":"event"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::RealtimeCallIncoming(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "realtime.call.incoming");
}
#[test]
fn WebhookModelResponseCancelled() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"response.cancelled","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::ResponseCancelled(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "response.cancelled");
}
#[test]
fn WebhookModelResponseCompleted() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"response.completed","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::ResponseCompleted(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "response.completed");
}
#[test]
fn WebhookModelResponseFailed() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"response.failed","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::ResponseFailed(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "response.failed");
}
#[test]
fn WebhookModelResponseIncomplete() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"type":"response.incomplete","object":"event"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::ResponseIncomplete(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "response.incomplete");
}
#[test]
fn WebhookModelSafetyAlertCreated() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"safety.alert.created"}"#,
    );
    assert!(matches!(&parsed, UnwrapWebhookEvent::SafetyAlertCreated(_)));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "safety.alert.created");
}
#[test]
fn WebhookModelSafetyDeactivationIssued() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"safety.deactivation_issued"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::SafetyDeactivationIssued(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "safety.deactivation_issued");
}
#[test]
fn WebhookModelSafetyOrgAlertCreated() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"safety.org_alert.created"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::SafetyOrgAlertCreated(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "safety.org_alert.created");
}
#[test]
fn WebhookModelSafetyWarningIssued() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"safety.warning_issued"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::SafetyWarningIssued(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "safety.warning_issued");
}
#[test]
fn WebhookModelHealthAlertResolved() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"health.alert.resolved"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::HealthAlertResolved(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "health.alert.resolved");
}
#[test]
fn WebhookModelHealthAlertTriggered() {
    let parsed = Verify(
        r#"{"id":"fixture","created_at":1,"data":{"id":"fixture"},"object":"event","type":"health.alert.triggered"}"#,
    );
    assert!(matches!(
        &parsed,
        UnwrapWebhookEvent::HealthAlertTriggered(_)
    ));
    let wire: Value = serde_json::to_value(parsed).unwrap();
    assert_eq!(wire["type"], "health.alert.triggered");
}
