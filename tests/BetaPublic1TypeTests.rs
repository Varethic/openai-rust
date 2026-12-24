// Native source-derived codec and presence assertions.
use openai::BetaPublic1Types::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
fn Subset(actual: &Value, expected: &Value) -> bool {
    match expected {
        Value::Object(m) => actual.as_object().is_some_and(|a| {
            m.iter()
                .all(|(k, v)| a.get(k).is_some_and(|item| Subset(item, v)))
        }),
        Value::Array(v) => actual
            .as_array()
            .is_some_and(|a| a.len() == v.len() && a.iter().zip(v).all(|(a, e)| Subset(a, e))),
        _ => actual == expected,
    }
}
fn Check<T: DeserializeOwned + Serialize>(
    sample: &str,
    required: &[&str],
    nullable: &[&str],
    optionalNonNull: &[&str],
    requiredNonNull: &[&str],
) {
    let expected: Value = serde_json::from_str(sample).unwrap();
    let parsed: T = serde_json::from_value(expected.clone())
        .unwrap_or_else(|error| panic!("Model fixture rejected: {error}"));
    let wire = serde_json::to_value(parsed).unwrap();
    assert!(Subset(&wire, &expected));
    for key in required {
        let mut v = expected.clone();
        v.as_object_mut().unwrap().remove(*key);
        assert!(
            serde_json::from_value::<T>(v).is_err(),
            "Missing required: {key}"
        );
    }
    for key in nullable {
        let mut v = expected.clone();
        v[*key] = Value::Null;
        assert!(
            serde_json::from_value::<T>(v).is_ok(),
            "Required nullable: {key}"
        );
    }
    for key in optionalNonNull.iter().chain(requiredNonNull) {
        let mut v = expected.clone();
        v[*key] = Value::Null;
        assert!(
            serde_json::from_value::<T>(v).is_err(),
            "Explicit null not allowed: {key}"
        );
    }
}
#[test]
fn PublicBetaPublic1Shape785423FAE4F2E678() {
    Check::<GenBetaAgentBrowserAuthenticationCancelParam>(
        r#"{"action":"cancel","type":"browser_authentication"}"#,
        &["action", "type"],
        &[],
        &[],
        &["action", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeDDBE3A2284DDAB2B() {
    Check::<GenBetaAgentBrowserAuthenticationSubmitParam>(
        r#"{"action":"submit","fields":[{"field_id":"fixture","value":"fixture"}],"type":"browser_authentication","selected_option":"fixture"}"#,
        &["action", "fields", "type"],
        &[],
        &[],
        &["action", "fields", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape733331C41CC45909() {
    Check::<GenBetaAgentBrowserOriginAccessParam>(
        r#"{"decision":"approve","type":"browser_origin_access"}"#,
        &["decision", "type"],
        &[],
        &[],
        &["decision", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape16D6D86EEB4A8FDD() {
    Check::<GenBetaAgentCloseSubagentCallItem>(
        r#"{"id":"fixture","recipient_agent_id":"fixture","sender_agent_id":"fixture","status":"in_progress","turn_id":"fixture","type":"close_subagent_call"}"#,
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeAD3BD58B26E38303() {
    Check::<GenBetaAgentCommandExecutionItem>(
        r#"{"id":"fixture","command":"fixture","cwd":"fixture","duration_ms":1,"exit_code":1,"output":"fixture","status":"in_progress","turn_id":"fixture","type":"command_execution"}"#,
        &["id", "command", "status", "turn_id", "type"],
        &[],
        &[],
        &["id", "command", "status", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape7B1CA3AD1A4CE388() {
    Check::<PublicBetaAgentContent>(
        r#"{"text":"fixture","type":"output_text"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1ShapeBD03B5AAF15FD732() {
    Check::<GenBetaAgentCreateSubagentCallItem>(
        r#"{"id":"fixture","agent_id":"fixture","content":[{"fixture":true}],"model":"fixture","reasoning_effort":"fixture","status":"in_progress","turn_id":"fixture","type":"create_subagent_call"}"#,
        &["id", "agent_id", "content", "status", "turn_id", "type"],
        &[],
        &[],
        &["id", "agent_id", "status", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape91271D78D0A718A0() {
    Check::<GenBetaAgentFunctionCallItem>(
        r#"{"id":"fixture","arguments":{"fixture":true},"call_id":"fixture","name":"fixture","status":"in_progress","turn_id":"fixture","type":"function_call"}"#,
        &[
            "id",
            "arguments",
            "call_id",
            "name",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &["id", "call_id", "name", "status", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape614361B4E0F230E6() {
    Check::<PublicBetaAgentFunctionCallOutput>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1Shape40BFF2962EE5B4D3() {
    Check::<PublicBetaAgentFunctionCallOutputParam>(r#""fixture""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1Shape31E0A8C9C079B755() {
    Check::<PublicBetaAgentFunctionCallStatus>(r#""in_progress""#, &[], &[], &[], &[]);
    Check::<PublicBetaAgentFunctionCallStatus>(r#""completed""#, &[], &[], &[], &[]);
    Check::<PublicBetaAgentFunctionCallStatus>(r#""failed""#, &[], &[], &[], &[]);
    Check::<PublicBetaAgentFunctionCallStatus>(r#""incomplete""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1ShapeEE8872CAD15B0A1B() {
    Check::<GenBetaAgentInterruptSubagentCallItem>(
        r#"{"id":"fixture","recipient_agent_id":"fixture","sender_agent_id":"fixture","status":"in_progress","turn_id":"fixture","type":"interrupt_subagent_call"}"#,
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeE71CDF6D1DF9C218() {
    Check::<GenBetaAgentMcpCallItem>(
        r#"{"id":"fixture","arguments":{"fixture":true},"error":{"fixture":true},"name":"fixture","output":{"fixture":true},"server_label":"fixture","status":"in_progress","turn_id":"fixture","type":"mcp_call"}"#,
        &[
            "id",
            "arguments",
            "error",
            "name",
            "output",
            "server_label",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &["id", "name", "server_label", "status", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape8048DC424FEF4E3C() {
    Check::<GenBetaAgentOutputCommandExecutionOutputDeltaEvent>(
        r#"{"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.output.command_execution_output.delta","obfuscation":"fixture"}"#,
        &[
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeBE59B58C13EDA187() {
    Check::<PublicBetaAgentOutputItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"phase":"commentary","role":"assistant","status":{"fixture":true},"turn_id":"fixture","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape5A58D0EDAC57AF46() {
    Check::<PublicBetaAgentOutputItemStatus>(r#""in_progress""#, &[], &[], &[], &[]);
    Check::<PublicBetaAgentOutputItemStatus>(r#""completed""#, &[], &[], &[], &[]);
    Check::<PublicBetaAgentOutputItemStatus>(r#""incomplete""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1Shape99FFBE8D913BE693() {
    Check::<GenBetaAgentReasoningItem>(
        r#"{"id":"fixture","status":{"fixture":true},"summary":[{"fixture":true}],"turn_id":"fixture","type":"reasoning"}"#,
        &["id", "summary", "turn_id", "type"],
        &[],
        &[],
        &["id", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape922D5694C3B798C4() {
    Check::<GenBetaAgentResumeSubagentCallItem>(
        r#"{"id":"fixture","recipient_agent_id":"fixture","sender_agent_id":"fixture","status":{"fixture":true},"turn_id":"fixture","type":"resume_subagent_call"}"#,
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "turn_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeCBC80BF4906EBDA2() {
    Check::<GenBetaAgentSendSubagentInputCallItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"recipient_agent_id":"fixture","sender_agent_id":"fixture","status":{"fixture":true},"turn_id":"fixture","type":"send_subagent_input_call"}"#,
        &[
            "id",
            "content",
            "recipient_agent_id",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &[
            "id",
            "recipient_agent_id",
            "sender_agent_id",
            "turn_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape7E691E7B3C85B994() {
    Check::<GenBetaAgentSessionAssistantMessage>(
        r#"{"id":"fixture","content":[{"fixture":true}],"phase":"commentary","role":"assistant","status":{"fixture":true},"turn_id":"fixture","type":"message"}"#,
        &["id", "content", "role", "status", "turn_id", "type"],
        &[],
        &[],
        &["id", "role", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeB35723BE7CC8772F() {
    Check::<GenBetaAgentSessionBudgetConsumedPercentageEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","spend_control":{"currency":"usd","limit":1},"threshold_percentage":1,"type":"agent.session.budget_consumed_percentage","obfuscation":"fixture"}"#,
        &[
            "event_id",
            "session_id",
            "spend_control",
            "threshold_percentage",
            "type",
        ],
        &[],
        &[],
        &[
            "event_id",
            "session_id",
            "spend_control",
            "threshold_percentage",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape91F1F78FAC380ACC() {
    Check::<GenBetaAgentSessionBudgetReachedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.budget_reached","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeED6907FC535A0FEA() {
    Check::<GenBetaAgentSessionCreatedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.created","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeFF8131203D2F13E7() {
    Check::<GenBetaAgentSessionEnvironmentConnectedEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.connected","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape2EF119B560E488C7() {
    Check::<GenBetaAgentSessionEnvironmentDisconnectedEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.disconnected","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape304C92B56CFADD51() {
    Check::<GenBetaAgentSessionEnvironmentExpiredEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.expired","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeEA22EEB714E23DBE() {
    Check::<GenBetaAgentSessionEnvironmentFailedEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.failed","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeE08387DFDA910A7D() {
    Check::<GenBetaAgentSessionEnvironmentPendingEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.pending","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape0F43F184989611AC() {
    Check::<GenBetaAgentSessionEnvironmentReadyEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.ready","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape1C4B74F0A22D51EE() {
    Check::<GenBetaAgentSessionEnvironmentResetEvent>(
        r#"{"environment_id":"fixture","event_id":"fixture","reset_count":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.reset","obfuscation":"fixture"}"#,
        &[
            "environment_id",
            "event_id",
            "reset_count",
            "session_id",
            "type",
        ],
        &[],
        &[],
        &[
            "environment_id",
            "event_id",
            "reset_count",
            "session_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape31A338809F95D908() {
    Check::<GenBetaAgentSessionEnvironmentState>(
        r#"{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"}"#,
        &["id", "status", "type"],
        &[],
        &[],
        &["id", "status", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeFCFEECFA8B438B94() {
    Check::<GenBetaAgentSessionEnvironmentSuspendedEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.suspended","obfuscation":"fixture"}"#,
        &["environment", "event_id", "session_id", "type"],
        &[],
        &[],
        &["environment", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeDC2567E79533B9AD() {
    Check::<GenBetaAgentSessionErrorEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture"},"event_id":"fixture","session_id":"fixture","type":"error","obfuscation":"fixture"}"#,
        &["error", "event_id", "session_id", "type"],
        &[],
        &[],
        &["error", "event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape84C5403D4D6678E9() {
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture"},"event_id":"fixture","session_id":"fixture","type":"error","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","spend_control":{"currency":"usd","limit":1},"threshold_percentage":1,"type":"agent.session.budget_consumed_percentage","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.ready","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.suspended","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.expired","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment_id":"fixture","event_id":"fixture","reset_count":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.reset","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.output.command_execution_output.delta","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.created","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.created","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.in_progress","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.completed","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.failed","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.cancelled","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.item.added","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.expired","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.idle","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.budget_reached","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.in_progress","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.requires_action","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.failed","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.pending","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.connected","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.disconnected","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"environment":{"id":"fixture","error":{"code":"fixture","message":"fixture","type":"fixture"},"status":"pending","type":"fixture"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.environment.failed","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","subagent":{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}},"type":"agent.session.subagent.created","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","subagent":{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}},"type":"agent.session.subagent.active","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","subagent":{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}},"type":"agent.session.subagent.closed","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.item.done","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"output_text"},"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.content_part.added","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"output_text"},"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.content_part.done","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.output_text.delta","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","text":"fixture","turn_id":"fixture","type":"agent.session.turn.output_text.done","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"summary_text"},"session_id":"fixture","summary_index":1,"turn_id":"fixture","type":"agent.session.turn.reasoning_summary_part.added","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"summary_text"},"session_id":"fixture","status":"incomplete","summary_index":1,"turn_id":"fixture","type":"agent.session.turn.reasoning_summary_part.done","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","summary_index":1,"turn_id":"fixture","type":"agent.session.turn.reasoning_summary_text.delta","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","summary_index":1,"text":"fixture","turn_id":"fixture","type":"agent.session.turn.reasoning_summary_text.done","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","outcome_id":"fixture","session_id":"fixture","type":"agent.session.outcome.set","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"event_id":"fixture","outcome_id":"fixture","session_id":"fixture","type":"agent.session.outcome.cleared","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"evaluation":{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.outcome.evaluation.started","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"evaluation":{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.outcome.evaluation.heartbeat","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"evaluation":{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.outcome.evaluation.completed","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"evaluation":{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.outcome.evaluation.failed","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionEvent>(
        r#"{"evaluation":{"id":"fixture","error":{"code":"fixture","message":"fixture"},"feedback":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"},"event_id":"fixture","session_id":"fixture","turn_id":"fixture","type":"agent.session.outcome.evaluation.interrupted","obfuscation":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape19E0D2A3CD6FB940() {
    Check::<GenBetaAgentSessionExpiredEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.expired","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape12786770FB1A2E59() {
    Check::<GenBetaAgentSessionFailedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.failed","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeFF45067E70CD4206() {
    Check::<GenBetaAgentSessionIdleEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.idle","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape3124DFE62C20A707() {
    Check::<GenBetaAgentSessionInProgressEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.in_progress","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape1DDBDD21D965C0DE() {
    Check::<GenBetaAgentSessionInputMessageParam>(
        r#"{"content":[{"fixture":true}],"role":"user","type":"message"}"#,
        &["content", "role"],
        &[],
        &["type"],
        &["role"],
    );
}
#[test]
fn PublicBetaPublic1Shape533F2B1F18B47932() {
    Check::<PublicBetaAgentSessionInputParam>(
        r#"{"outcome":{"input":{"fixture":true},"max_iterations":1,"model":"fixture"},"type":"agent.session.input.set_outcome"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape4338520104AF94C3() {
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","status":{"fixture":true},"summary":[{"fixture":true}],"turn_id":"fixture","type":"reasoning"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","arguments":{"fixture":true},"call_id":"fixture","name":"fixture","status":"in_progress","turn_id":"fixture","type":"function_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","call_id":"fixture","error":"fixture","output":"fixture","status":"in_progress","turn_id":"fixture","type":"function_call_output"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"recipient_agent_id":"fixture","sender_agent_id":"fixture","turn_id":"fixture","type":"agent_message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","arguments":{"fixture":true},"error":{"fixture":true},"name":"fixture","output":{"fixture":true},"server_label":"fixture","status":"in_progress","turn_id":"fixture","type":"mcp_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","output":{"image_url":"fixture","type":"computer_screenshot"},"status":"in_progress","title":"fixture","turn_id":"fixture","type":"computer_use_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","request":{"credential_origin":"fixture","fields":[{"fixture":true}],"options":[{"fixture":true}],"reason":"fixture","type":"browser_authentication"},"request_id":"fixture","turn_id":"fixture","type":"computer_use_approval_request"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","request_id":"fixture","response":{"fixture":true},"turn_id":"fixture","type":"computer_use_approval_request_result"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","action":{"fixture":true},"status":{"fixture":true},"turn_id":"fixture","type":"web_search_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","command":"fixture","cwd":"fixture","duration_ms":1,"exit_code":1,"output":"fixture","status":"in_progress","turn_id":"fixture","type":"command_execution"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","agent_id":"fixture","content":[{"fixture":true}],"model":"fixture","reasoning_effort":"fixture","status":"in_progress","turn_id":"fixture","type":"create_subagent_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","content":[{"fixture":true}],"recipient_agent_id":"fixture","sender_agent_id":"fixture","status":{"fixture":true},"turn_id":"fixture","type":"send_subagent_input_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","recipient_agent_id":"fixture","sender_agent_id":"fixture","status":{"fixture":true},"turn_id":"fixture","type":"resume_subagent_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","recipient_agent_ids":["fixture"],"sender_agent_id":"fixture","status":{"fixture":true},"turn_id":"fixture","type":"wait_for_subagents_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","recipient_agent_id":"fixture","sender_agent_id":"fixture","status":"in_progress","turn_id":"fixture","type":"interrupt_subagent_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAgentSessionItem>(
        r#"{"id":"fixture","recipient_agent_id":"fixture","sender_agent_id":"fixture","status":"in_progress","turn_id":"fixture","type":"close_subagent_call"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape3BB60BA62B39346E() {
    Check::<GenBetaAgentSessionMessage>(
        r#"{"id":"fixture","content":[{"fixture":true}],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}"#,
        &["content", "role", "status", "turn_id", "type"],
        &[],
        &[],
        &["role", "status", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape4DDB5994451B3D10() {
    Check::<PublicBetaAgentSessionMessageContent>(
        r#"{"text":"fixture","type":"input_text"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1ShapeD45FC54E91125C07() {
    Check::<GenBetaAgentSessionRequiresActionEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","agent":{"id":"fixture","instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"created_at":1,"environment":{"fixture":true},"error":"fixture","last_active_at":1,"metadata":{"fixture":"fixture"},"object":"agent.session","required_actions":[{"fixture":true}],"spend_control":{"consumed":1,"limit":1},"status":"idle","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"vault_ids":["fixture"],"expires_after":{"anchor":"last_active_at","minutes":1},"outcome":{"id":"fixture","input":"fixture","max_iterations":1,"model":"fixture","remaining_iterations":1},"prompt_cache_options":{"ttl":"30m"},"review":"none"},"type":"agent.session.requires_action","obfuscation":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape9D7FBBCEBCAB466A() {
    Check::<GenBetaAgentSessionSubagentActiveEvent>(
        r#"{"event_id":"fixture","subagent":{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}},"type":"agent.session.subagent.active","obfuscation":"fixture"}"#,
        &["event_id", "subagent", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeAA34AA36DCC77724() {
    Check::<GenBetaAgentSessionSubagentClosedEvent>(
        r#"{"event_id":"fixture","subagent":{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}},"type":"agent.session.subagent.closed","obfuscation":"fixture"}"#,
        &["event_id", "subagent", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape5A3166C7DD04F88F() {
    Check::<GenBetaAgentSessionSubagentCreatedEvent>(
        r#"{"event_id":"fixture","subagent":{"id":"fixture","closed_at":1,"instructions":[{"fixture":true}],"name":"fixture","object":"agent.session.subagent","opened_at":1,"parent_agent_id":"fixture","session_id":"fixture","status":"active","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}},"type":"agent.session.subagent.created","obfuscation":"fixture"}"#,
        &["event_id", "subagent", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeDECEDEFC46B8704C() {
    Check::<GenBetaAgentSessionTurnCancelledEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.cancelled","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"obfuscation":"fixture"}"#,
        &["event_id", "session_id", "turn", "turn_id", "type"],
        &[],
        &[],
        &["event_id", "session_id", "turn", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape4A6752E2CF479316() {
    Check::<GenBetaAgentSessionTurnCompletedEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.completed","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"obfuscation":"fixture"}"#,
        &["event_id", "session_id", "turn", "turn_id", "type"],
        &[],
        &[],
        &["event_id", "session_id", "turn", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeF6FC8C9B44ACD3FD() {
    Check::<GenBetaAgentSessionTurnContentPartAddedEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"output_text"},"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.content_part.added","obfuscation":"fixture"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape40FF60CB4248ABBF() {
    Check::<GenBetaAgentSessionTurnContentPartDoneEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"output_text"},"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.content_part.done","obfuscation":"fixture"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeCFA36470E1AE1A91() {
    Check::<GenBetaAgentSessionTurnCreatedEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.created","obfuscation":"fixture"}"#,
        &["event_id", "session_id", "turn", "turn_id", "type"],
        &[],
        &[],
        &["event_id", "session_id", "turn", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape3FCC2C3DEE162B08() {
    Check::<GenBetaAgentSessionTurnFailedEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.failed","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"obfuscation":"fixture"}"#,
        &["event_id", "session_id", "turn", "turn_id", "type"],
        &[],
        &[],
        &["event_id", "session_id", "turn", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape8B386991BA7B3BEA() {
    Check::<GenBetaAgentSessionTurnInProgressEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","turn":{"id":"fixture","agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"object":"agent.session.turn","session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"prompt_cache_options":{"ttl":"30m"}},"turn_id":"fixture","type":"agent.session.turn.in_progress","obfuscation":"fixture"}"#,
        &["event_id", "session_id", "turn", "turn_id", "type"],
        &[],
        &[],
        &["event_id", "session_id", "turn", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeA224AE383B98B1F6() {
    Check::<GenBetaAgentSessionTurnItemAddedEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.item.added","obfuscation":"fixture"}"#,
        &["event_id", "item", "session_id", "type"],
        &[],
        &[],
        &["event_id", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeF8433D4C74C4BA83() {
    Check::<GenBetaAgentSessionTurnItemDoneEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.item.done","obfuscation":"fixture"}"#,
        &["event_id", "item", "output_index", "session_id", "type"],
        &[],
        &[],
        &["event_id", "output_index", "session_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape4C0DF7BCB14F4505() {
    Check::<GenBetaAgentSessionTurnOutputTextDeltaEvent>(
        r#"{"content_index":1,"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","turn_id":"fixture","type":"agent.session.turn.output_text.delta","obfuscation":"fixture"}"#,
        &[
            "content_index",
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeCFF5659C6DC9FB6D() {
    Check::<GenBetaAgentSessionTurnOutputTextDoneEvent>(
        r#"{"content_index":1,"event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","text":"fixture","turn_id":"fixture","type":"agent.session.turn.output_text.done","obfuscation":"fixture"}"#,
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "text",
            "type",
        ],
        &[],
        &[],
        &[
            "content_index",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "text",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeAF8D9A0F27624AA8() {
    Check::<GenBetaAgentSessionTurnReasoningSummaryPartAddedEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"summary_text"},"session_id":"fixture","summary_index":1,"turn_id":"fixture","type":"agent.session.turn.reasoning_summary_part.added","obfuscation":"fixture"}"#,
        &[
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "summary_index",
            "type",
        ],
        &[],
        &[],
        &[
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "summary_index",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape811A2106C005F7D9() {
    Check::<GenBetaAgentSessionTurnReasoningSummaryPartDoneEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"part":{"text":"fixture","type":"summary_text"},"session_id":"fixture","status":"incomplete","summary_index":1,"turn_id":"fixture","type":"agent.session.turn.reasoning_summary_part.done","obfuscation":"fixture"}"#,
        &[
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "summary_index",
            "type",
        ],
        &[],
        &[],
        &[
            "event_id",
            "item_id",
            "output_index",
            "part",
            "session_id",
            "summary_index",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape34DD2C88495F82A1() {
    Check::<GenBetaAgentSessionTurnReasoningSummaryTextDeltaEvent>(
        r#"{"delta":"fixture","event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","summary_index":1,"turn_id":"fixture","type":"agent.session.turn.reasoning_summary_text.delta","obfuscation":"fixture"}"#,
        &[
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "summary_index",
            "type",
        ],
        &[],
        &[],
        &[
            "delta",
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "summary_index",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1ShapeCCFE4AFAEF811DE2() {
    Check::<GenBetaAgentSessionTurnReasoningSummaryTextDoneEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","output_index":1,"session_id":"fixture","summary_index":1,"text":"fixture","turn_id":"fixture","type":"agent.session.turn.reasoning_summary_text.done","obfuscation":"fixture"}"#,
        &[
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "summary_index",
            "text",
            "type",
        ],
        &[],
        &[],
        &[
            "event_id",
            "item_id",
            "output_index",
            "session_id",
            "summary_index",
            "text",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape065120066C317772() {
    Check::<PublicBetaAgentTool>(
        r#"{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","async":true}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1ShapeF53F2132FE06AA01() {
    Check::<PublicBetaAgentToolParam>(
        r#"{"async":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","defer_loading":true}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1ShapeA11F170643856D1A() {
    Check::<GenBetaAgentWaitForSubagentsCallItem>(
        r#"{"id":"fixture","recipient_agent_ids":["fixture"],"sender_agent_id":"fixture","status":{"fixture":true},"turn_id":"fixture","type":"wait_for_subagents_call"}"#,
        &[
            "id",
            "recipient_agent_ids",
            "sender_agent_id",
            "status",
            "turn_id",
            "type",
        ],
        &[],
        &[],
        &[
            "id",
            "recipient_agent_ids",
            "sender_agent_id",
            "turn_id",
            "type",
        ],
    );
}
#[test]
fn PublicBetaPublic1Shape45D5035F9A3681B5() {
    Check::<GenBetaAgentWebSearchCallItem>(
        r#"{"id":"fixture","action":{"fixture":true},"status":{"fixture":true},"turn_id":"fixture","type":"web_search_call"}"#,
        &["id", "status", "turn_id", "type"],
        &[],
        &[],
        &["id", "turn_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape447E21E81468F90A() {
    Check::<PublicBetaAssistantResponseFormatOption>(r#""auto""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1Shape358908286BA9F258() {
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","created_at":1,"metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"fixture":true},"file_search":{"fixture":true}}},"event":"thread.created","enabled":true}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.created"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.queued"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.requires_action"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.incomplete"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.cancelling"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.cancelled"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"fixture":true},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":{"fixture":true},"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"truncation_strategy":{"type":"auto","last_messages":1},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1},"temperature":0.5,"top_p":0.5},"event":"thread.run.expired"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"event":"thread.run.step.created"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"event":"thread.run.step.in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","delta":{"step_details":{"fixture":true}},"object":"thread.run.step.delta"},"event":"thread.run.step.delta"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"event":"thread.run.step.completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"event":"thread.run.step.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"event":"thread.run.step.cancelled"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}},"event":"thread.run.step.expired"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","attachments":[{"fixture":true}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"},"event":"thread.message.created"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","attachments":[{"fixture":true}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"},"event":"thread.message.in_progress"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","delta":{"content":[{"fixture":true}],"role":"user"},"object":"thread.message.delta"},"event":"thread.message.delta"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","attachments":[{"fixture":true}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"},"event":"thread.message.completed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"id":"fixture","assistant_id":"fixture","attachments":[{"fixture":true}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"},"event":"thread.message.incomplete"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicBetaAssistantStreamEvent>(
        r#"{"data":{"code":"fixture","message":"fixture","param":"fixture","type":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}}},"event":"error"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape56BF1F282E5ECD88() {
    Check::<PublicBetaAssistantTool>(r#"{"type":"code_interpreter"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1Shape413EB061C440832C() {
    Check::<GenBetaAssistantToolChoice>(
        r#"{"type":"function","function":{"name":"fixture"}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1Shape65E49B2F49A1CF27() {
    Check::<GenBetaAssistantToolChoiceFunction>(
        r#"{"name":"fixture"}"#,
        &["name"],
        &[],
        &[],
        &["name"],
    );
}
#[test]
fn PublicBetaPublic1Shape6880EFE1D866306D() {
    Check::<PublicBetaAssistantToolChoiceOption>(r#""none""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1ShapeCB04FCD715355997() {
    Check::<GenBetaBetaApplyPatchTool>(
        r#"{"type":"apply_patch","allowed_callers":["direct"]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeB7053E21F601C559() {
    Check::<GenBetaBetaClockTool>(r#"{"type":"clock"}"#, &["type"], &[], &[], &["type"]);
}
#[test]
fn PublicBetaPublic1ShapeA3E5EC6BB057EB1F() {
    Check::<PublicBetaBetaComputerAction>(
        r#"{"button":"left","type":"click","x":1,"y":1,"keys":["fixture"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1ShapeA66656613D47211F() {
    Check::<PublicBetaBetaComputerActionList>(r#"[{"fixture":true}]"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1Shape9C17F32C0EF4D70E() {
    Check::<GenBetaBetaComputerTool>(r#"{"type":"computer"}"#, &["type"], &[], &[], &["type"]);
}
#[test]
fn PublicBetaPublic1Shape7DF844AAAF6327EB() {
    Check::<GenBetaBetaComputerUsePreviewTool>(
        r#"{"display_height":1,"display_width":1,"environment":"windows","type":"computer_use_preview"}"#,
        &["display_height", "display_width", "environment", "type"],
        &[],
        &[],
        &["display_height", "display_width", "environment", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeBCCC5DC5922C85ED() {
    Check::<GenBetaBetaContainerAuto>(
        r#"{"type":"container_auto","file_ids":["fixture"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"fixture":true}]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1Shape318AED3C5C0D4593() {
    Check::<GenBetaBetaContainerNetworkPolicyAllowlist>(
        r#"{"allowed_domains":["fixture"],"type":"allowlist","domain_secrets":[{"fixture":true}]}"#,
        &["allowed_domains", "type"],
        &[],
        &[],
        &["allowed_domains", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeE8C9FBB3C9E342C4() {
    Check::<GenBetaBetaContainerNetworkPolicyDisabled>(
        r#"{"type":"disabled"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1Shape03A746542E09F196() {
    Check::<GenBetaBetaContainerNetworkPolicyDomainSecret>(
        r#"{"domain":"fixture","name":"fixture","value":"fixture"}"#,
        &["domain", "name", "value"],
        &[],
        &[],
        &["domain", "name", "value"],
    );
}
#[test]
fn PublicBetaPublic1Shape4DBE0F2D1FC8724D() {
    Check::<GenBetaBetaContainerReference>(
        r#"{"container_id":"fixture","type":"container_reference"}"#,
        &["container_id", "type"],
        &[],
        &[],
        &["container_id", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape797E0A58B3DF73D9() {
    Check::<GenBetaBetaCustomTool>(
        r#"{"name":"fixture","type":"custom","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","format":{"type":"text"}}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape67E54DF1D439B151() {
    Check::<GenBetaBetaCustomToolReference>(
        r#"{"name":"fixture","type":"custom","namespace":"fixture"}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeAD0B8017F609FA58() {
    Check::<GenBetaBetaEasyInputMessage>(
        r#"{"content":"fixture","role":"user","phase":"commentary","type":"message"}"#,
        &["content", "role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicBetaPublic1ShapeD5B98967CA5E3FE0() {
    Check::<GenBetaBetaFileSearchTool>(
        r#"{"type":"file_search","vector_store_ids":["fixture"],"filters":{"key":"fixture","type":"eq","value":{"fixture":true}},"max_num_results":1,"ranking_options":{"hybrid_search":{"embedding_weight":0.5,"text_weight":0.5},"ranker":"auto","score_threshold":0.5}}"#,
        &["type", "vector_store_ids"],
        &[],
        &[],
        &["type", "vector_store_ids"],
    );
}
#[test]
fn PublicBetaPublic1ShapeC57D17AD665FBA85() {
    Check::<GenBetaBetaFunctionShellTool>(
        r#"{"type":"shell","allowed_callers":["direct"],"environment":{"type":"container_auto","file_ids":["fixture"],"memory_limit":"1g","network_policy":{"type":"disabled"},"skills":[{"fixture":true}]}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1Shape6E9891F156BE7232() {
    Check::<GenBetaBetaFunctionTool>(
        r#"{"name":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"fixture","output_schema":{"fixture":{"fixture":true}}}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeFAA8A0593DC04DEC() {
    Check::<GenBetaBetaFunctionToolReference>(
        r#"{"name":"fixture","type":"function","namespace":"fixture"}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape4FDDB16B4AD222F2() {
    Check::<GenBetaBetaHostedToolReference>(
        r#"{"type":"code_interpreter"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeDE9CB20751E7BF8E() {
    Check::<PublicBetaBetaImageDetail>(r#""low""#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaImageDetail>(r#""high""#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaImageDetail>(r#""auto""#, &[], &[], &[], &[]);
    Check::<PublicBetaBetaImageDetail>(r#""original""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic1ShapeD37594A30A06F38F() {
    Check::<GenBetaBetaIncrementalToolUpdate>(
        r#"{"add":[{"fixture":true}],"remove":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape7404A1C90F609EAC() {
    Check::<GenBetaBetaInlineSkill>(
        r#"{"description":"fixture","name":"fixture","source":{"data":"fixture","media_type":"application/zip","type":"base64"},"type":"inline"}"#,
        &["description", "name", "source", "type"],
        &[],
        &[],
        &["description", "name", "source", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeCF9E8BDFA297E2B8() {
    Check::<GenBetaBetaInlineSkillSource>(
        r#"{"data":"fixture","media_type":"application/zip","type":"base64"}"#,
        &["data", "media_type", "type"],
        &[],
        &[],
        &["data", "media_type", "type"],
    );
}
#[test]
fn PublicBetaPublic1Shape007B7A60B8B35ACA() {
    Check::<GenBetaBetaLocalEnvironment>(
        r#"{"type":"local","skills":[{"fixture":true}]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeDCBFBB37ABF216E0() {
    Check::<GenBetaBetaLocalSkill>(
        r#"{"description":"fixture","name":"fixture","path":"fixture"}"#,
        &["description", "name", "path"],
        &[],
        &[],
        &["description", "name", "path"],
    );
}
#[test]
fn PublicBetaPublic1ShapeC7F6682FBF363863() {
    Check::<PublicBetaBetaMcpToolCallError>(
        r#"{"code":1,"message":"fixture","type":"mcp_protocol_error"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic1Shape31E703B18F32B8AE() {
    Check::<GenBetaBetaMcpToolReference>(
        r#"{"server_label":"fixture","type":"mcp","name":"fixture"}"#,
        &["server_label", "type"],
        &[],
        &[],
        &["server_label", "type"],
    );
}
#[test]
fn PublicBetaPublic1ShapeD1F9AC896FD7AFA5() {
    Check::<GenBetaBetaNamespaceTool>(
        r#"{"description":"fixture","name":"fixture","tools":[{"fixture":true}],"type":"namespace"}"#,
        &["description", "name", "tools", "type"],
        &[],
        &[],
        &["description", "name", "type"],
    );
}
