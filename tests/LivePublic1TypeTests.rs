// Native source-derived codec and presence assertions.
use openai::LivePublic1Types::*;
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
fn PublicLivePublic1Shape5A9FF8F245072F0B() {
    Check::<PublicLiveAudioFormat>(r#"{"rate":16000,"type":"audio/pcm"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicLivePublic1Shape8889AEAD94B1A585() {
    Check::<PublicLiveBuiltInVoice>(r#""alloy""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""ash""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""ballad""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""beacon""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""bossa""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""cedar""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""cinder""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""coral""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""delta""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""echo""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""gleam""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""marin""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""meridian""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""quartz""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""ripple""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""sage""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""shida""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""shimmer""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""stone""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""tempo""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""verse""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""vesper""#, &[], &[], &[], &[]);
    Check::<PublicLiveBuiltInVoice>(r#""willow""#, &[], &[], &[], &[]);
}
#[test]
fn PublicLivePublic1ShapeD550C29DC2DE7F3E() {
    Check::<GenLiveClientConfig>(
        r#"{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}}"#,
        &["data_channel"],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeB2AF422BC93CA658() {
    Check::<GenLiveClientDelegation>(
        r#"{"type":"client","acknowledgement_delay_ms":1}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape343816E4B7AE0372() {
    Check::<PublicLiveClientEvent>(
        r#"{"session":{"model":"fixture","audio":{"fixture":true},"client":{"fixture":true},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.start","event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape465AC89010A88B30() {
    Check::<GenLiveCommentaryAppendEvent>(
        r#"{"content":"fixture","delegation_id":"fixture","type":"session.commentary.append","event_id":"fixture"}"#,
        &["content", "type"],
        &[],
        &[],
        &["content", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape203DCAD771C78B05() {
    Check::<GenLiveCommentaryAppendedEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.commentary.appended","client_event_id":"fixture"}"#,
        &["end_ms", "event_id", "start_ms", "type"],
        &[],
        &[],
        &["end_ms", "event_id", "start_ms", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape07EAD95686432EE6() {
    Check::<PublicLiveConnectClientEvent>(
        r#"{"session":{"delegation":{"fixture":true},"triggers":[{"fixture":true}]},"type":"session.update","event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeED1EA9BB7265A2A7() {
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.started","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.updated","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.resumed","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.paused","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.muted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.unmuted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.playing","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.played","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.instructions.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.thinking.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.commentary.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.input_transcript.delta","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.output_transcript.delta","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"delegation":{"id":"fixture","target":"client","type":"delegation","response_id":"fixture"},"event_id":"fixture","offset_ms":1,"type":"session.delegation.created","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"delegation_id":"fixture","event":{"decision":{"answers":[{"fixture":true}],"model":"fixture","usage":{"fixture":true}},"type":"decision.completed"},"event_id":"fixture","source_event_id":"fixture","source_event_type":"session.input_transcript.delta","trigger_id":"fixture","type":"decision.event"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"type":"decision.item.created","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"decision.item.deleted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event":{"fixture":{"fixture":true}},"event_id":"fixture","type":"response.event","client_event_id":"fixture","delegation_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","type":"session.usage.updated","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture","context_window":{"usage_ratio":0.5}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","reason":"close_requested","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.closed","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"fixture","client_event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"code":"fixture","event_id":"fixture","message":"fixture","type":"info","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"audio":"fixture","type":"session.input_audio.append"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"delta":"fixture","type":"session.output_audio.delta","end_ms":1,"start_ms":1}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.received"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.send","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.sent","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","type":"transport.ringing"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","type":"transport.answered"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveConnectServerEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"call_error","param":"fixture"},"event_id":"fixture","session_id":"fixture","type":"transport.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeF98B44C31AF9B5BD() {
    Check::<GenLiveCustomVoice>(r#"{"id":"fixture"}"#, &["id"], &[], &[], &["id"]);
}
#[test]
fn PublicLivePublic1Shape4D2C4DDA690D0EF7() {
    Check::<GenLiveDataChannelConfig>(
        r#"{"allowed_client_events":"all","allowed_server_events":"all"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape3AAFBC3A10ABC8A2() {
    Check::<GenLiveDecisionAssistantMessage>(
        r#"{"content":"fixture","role":"assistant","id":"fixture","phase":"commentary","type":"message"}"#,
        &["content", "role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicLivePublic1Shape3C283D7BFE3C4913() {
    Check::<GenLiveDecisionChoiceOption>(
        r#"{"value":"fixture","description":"fixture"}"#,
        &["value"],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeE3B374927C0FD6F4() {
    Check::<GenLiveDecisionCreateEvent>(
        r#"{"event_id":"fixture","type":"decision.create"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeEEFD646053905246() {
    Check::<GenLiveDecisionDeveloperMessage>(
        r#"{"content":"fixture","role":"developer","id":"fixture","type":"message"}"#,
        &["content", "role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicLivePublic1ShapeFCEF84A51FF520E9() {
    Check::<GenLiveDecisionEvent>(
        r#"{"delegation_id":"fixture","event":{"decision":{"answers":[{"fixture":true}],"model":"fixture","usage":{"fixture":true}},"type":"decision.completed"},"event_id":"fixture","source_event_id":"fixture","source_event_type":"session.input_transcript.delta","trigger_id":"fixture","type":"decision.event"}"#,
        &["event", "event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape890592FF703B6ACE() {
    Check::<GenLiveDecisionInputText>(
        r#"{"text":"fixture","type":"input_text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeEF69F303A890AD87() {
    Check::<GenLiveDecisionItemCreateEvent>(
        r#"{"item":{"fixture":true},"type":"decision.item.create","event_id":"fixture"}"#,
        &["item", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1ShapeA8BCE58500AD40D8() {
    Check::<GenLiveDecisionItemCreatedEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"type":"decision.item.created","client_event_id":"fixture"}"#,
        &["event_id", "item", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape248D44C96472217F() {
    Check::<GenLiveDecisionItemDeleteEvent>(
        r#"{"item_id":"fixture","type":"decision.item.delete","event_id":"fixture"}"#,
        &["item_id", "type"],
        &[],
        &[],
        &["item_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape39708207F6EF53CF() {
    Check::<GenLiveDecisionItemDeletedEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"decision.item.deleted","client_event_id":"fixture"}"#,
        &["event_id", "item_id", "type"],
        &[],
        &[],
        &["event_id", "item_id", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeE539F53BB0119354() {
    Check::<PublicLiveDecisionJSONObject>(r#"{"fixture":{"fixture":true}}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicLivePublic1ShapeB1ADB884C7E66BD6() {
    Check::<PublicLiveDecisionQuestion>(
        r#"{"choices":[{"fixture":true}],"instructions":"fixture","type":"choice","name":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeEC59D29DA6426391() {
    Check::<GenLiveDecisionStoredAssistantMessage>(
        r#"{"id":"fixture","content":"fixture","role":"assistant","phase":"commentary","type":"message"}"#,
        &["id", "content", "role"],
        &[],
        &[],
        &["id", "role"],
    );
}
#[test]
fn PublicLivePublic1ShapeFACBFB5B728FBED1() {
    Check::<GenLiveDecisionStoredDeveloperMessage>(
        r#"{"id":"fixture","content":"fixture","role":"developer","type":"message"}"#,
        &["id", "content", "role"],
        &[],
        &[],
        &["id", "role"],
    );
}
#[test]
fn PublicLivePublic1ShapeAB1576E49599E385() {
    Check::<GenLiveDecisionStoredSystemMessage>(
        r#"{"id":"fixture","content":"fixture","role":"system","type":"message"}"#,
        &["id", "content", "role"],
        &[],
        &[],
        &["id", "role"],
    );
}
#[test]
fn PublicLivePublic1Shape4A2674F0FCC07E71() {
    Check::<GenLiveDecisionStoredUserMessage>(
        r#"{"id":"fixture","content":"fixture","role":"user","type":"message"}"#,
        &["id", "content", "role"],
        &[],
        &[],
        &["id", "role"],
    );
}
#[test]
fn PublicLivePublic1Shape7AAF8F634A063AA0() {
    Check::<GenLiveDecisionSystemMessage>(
        r#"{"content":"fixture","role":"system","id":"fixture","type":"message"}"#,
        &["content", "role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicLivePublic1ShapeBBC393B81F75E960() {
    Check::<GenLiveDecisionTrigger>(
        r#"{"decisions":{"questions":[{"fixture":true}]},"event_type":"session.input_transcript.delta","type":"decisions"}"#,
        &["decisions", "event_type", "type"],
        &[],
        &[],
        &["event_type", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeF38BDEAE2DC5CFBC() {
    Check::<GenLiveDecisionUserMessage>(
        r#"{"content":"fixture","role":"user","id":"fixture","type":"message"}"#,
        &["content", "role"],
        &[],
        &[],
        &["role"],
    );
}
#[test]
fn PublicLivePublic1Shape62621037A870A5A0() {
    Check::<GenLiveDecisionsDelegationConfig>(
        r#"{"model":"fixture","questions":[{"fixture":true}]}"#,
        &["model", "questions"],
        &[],
        &[],
        &["model"],
    );
}
#[test]
fn PublicLivePublic1Shape516FBC358A98A594() {
    Check::<GenLiveDecisionsDelegationUpdateConfig>(
        r#"{"model":"fixture","questions":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape158E39E32E9B230E() {
    Check::<GenLiveDelegationCreatedEvent>(
        r#"{"delegation":{"id":"fixture","target":"client","type":"delegation","response_id":"fixture"},"event_id":"fixture","offset_ms":1,"type":"session.delegation.created","client_event_id":"fixture"}"#,
        &["delegation", "event_id", "offset_ms", "type"],
        &[],
        &[],
        &["delegation", "event_id", "offset_ms", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeEF3DE0619471D6A1() {
    Check::<GenLiveError>(
        r#"{"code":"fixture","message":"fixture","type":"fixture","client_event_id":"fixture","param":"fixture"}"#,
        &["code", "message", "type"],
        &[],
        &[],
        &["code", "message", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeD298C868B0FAC933() {
    Check::<GenLiveErrorEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"fixture","client_event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error","client_event_id":"fixture"}"#,
        &["error", "event_id", "type"],
        &[],
        &[],
        &["error", "event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeB99C88B3C1A3079C() {
    Check::<PublicLiveForkClientEvent>(
        r#"{"session":{"audio":{"fixture":true},"client":{"fixture":true},"delegation":{"fixture":true},"store":true},"type":"session.start","event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape440EA5B713CBEA71() {
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.started","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.updated","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.muted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.unmuted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.playing","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.played","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.instructions.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.thinking.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.commentary.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"audio":"fixture","type":"session.input_audio.append"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"delta":"fixture","type":"session.output_audio.delta","end_ms":1,"start_ms":1}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.input_transcript.delta","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.output_transcript.delta","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"delegation":{"id":"fixture","target":"client","type":"delegation","response_id":"fixture"},"event_id":"fixture","offset_ms":1,"type":"session.delegation.created","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"delegation_id":"fixture","event":{"decision":{"answers":[{"fixture":true}],"model":"fixture","usage":{"fixture":true}},"type":"decision.completed"},"event_id":"fixture","source_event_id":"fixture","source_event_type":"session.input_transcript.delta","trigger_id":"fixture","type":"decision.event"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"type":"decision.item.created","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"decision.item.deleted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event":{"fixture":{"fixture":true}},"event_id":"fixture","type":"response.event","client_event_id":"fixture","delegation_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","type":"session.usage.updated","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture","context_window":{"usage_ratio":0.5}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","reason":"close_requested","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.closed","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"fixture","client_event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"code":"fixture","event_id":"fixture","message":"fixture","type":"info","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.received"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.send","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.sent","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","type":"transport.ringing"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","type":"transport.answered"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveForkServerEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"call_error","param":"fixture"},"event_id":"fixture","session_id":"fixture","type":"transport.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeB6D48EC3DBB8631F() {
    Check::<GenLiveForkSessionConfig>(
        r#"{"audio":{"fixture":true},"client":{"fixture":true},"delegation":{"fixture":true},"store":true}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeCCD15F666B69C3E2() {
    Check::<GenLiveForkSessionStartEvent>(
        r#"{"session":{"audio":{"fixture":true},"client":{"fixture":true},"delegation":{"fixture":true},"store":true},"type":"session.start","event_id":"fixture"}"#,
        &["session", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape0FD949BC40DD1432() {
    Check::<GenLiveFunctionTool>(
        r#"{"name":"fixture","type":"function","description":"fixture","parameters":{"fixture":{"fixture":true}},"strict":true}"#,
        &["name", "type"],
        &[],
        &[],
        &["name", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape1267598557EB1C7D() {
    Check::<GenLiveInfoEvent>(
        r#"{"code":"fixture","event_id":"fixture","message":"fixture","type":"info","client_event_id":"fixture"}"#,
        &["code", "event_id", "message", "type"],
        &[],
        &[],
        &["code", "event_id", "message", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape65B18055EBA59989() {
    Check::<PublicLiveInitialItem>(
        r#"{"content":[{"fixture":true}],"role":"developer","id":"fixture","status":"incomplete","type":"message"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape4C322C9B9D98417B() {
    Check::<GenLiveInputAudioAppendEvent>(
        r#"{"audio":"fixture","type":"session.input_audio.append","event_id":"fixture"}"#,
        &["audio", "type"],
        &[],
        &[],
        &["audio", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape62DD496577847A44() {
    Check::<GenLiveInputAudioMuteEvent>(
        r#"{"type":"session.input_audio.mute","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1ShapeBD1078F2AF175B49() {
    Check::<GenLiveInputAudioMutedEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.muted","client_event_id":"fixture"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeB19E2C61A9151CCB() {
    Check::<GenLiveInputAudioUnmuteEvent>(
        r#"{"type":"session.input_audio.unmute","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape26A3828204051BA0() {
    Check::<GenLiveInputAudioUnmutedEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.unmuted","client_event_id":"fixture"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeCA8E94F430A5BF3C() {
    Check::<GenLiveInputTranscriptDeltaEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.input_transcript.delta","client_event_id":"fixture"}"#,
        &["delta", "end_ms", "event_id", "start_ms", "type"],
        &[],
        &[],
        &["delta", "end_ms", "event_id", "start_ms", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape6765A64A9C8BBB29() {
    Check::<GenLiveInstructionsAppendEvent>(
        r#"{"content":"fixture","delegation_id":"fixture","type":"session.instructions.append","event_id":"fixture"}"#,
        &["content", "type"],
        &[],
        &[],
        &["content", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeB220BE5B1B9E7A98() {
    Check::<GenLiveInstructionsAppendedEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.instructions.appended","client_event_id":"fixture"}"#,
        &["end_ms", "event_id", "start_ms", "type"],
        &[],
        &[],
        &["end_ms", "event_id", "start_ms", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeA58A6E1843DCBA40() {
    Check::<GenLiveOutputAudioDeltaEvent>(
        r#"{"delta":"fixture","type":"session.output_audio.delta","end_ms":1,"start_ms":1}"#,
        &["delta", "type"],
        &[],
        &[],
        &["delta", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeFC6E870B42FC985F() {
    Check::<GenLiveOutputAudioFixturePlayEvent>(
        r#"{"audio":"fixture","type":"session.output_audio.fixture.play","event_id":"fixture"}"#,
        &["audio", "type"],
        &[],
        &[],
        &["audio", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeAEB1AC2AC77A59D1() {
    Check::<GenLiveOutputAudioFixturePlayedEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.played","client_event_id":"fixture"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape7E5F4B35ADED0989() {
    Check::<GenLiveOutputAudioFixturePlayingEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.playing","client_event_id":"fixture"}"#,
        &["event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape35E539EBD8F788C6() {
    Check::<GenLiveOutputTranscriptDeltaEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.output_transcript.delta","client_event_id":"fixture"}"#,
        &["delta", "end_ms", "event_id", "start_ms", "type"],
        &[],
        &[],
        &["delta", "end_ms", "event_id", "start_ms", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape383EF6E084103A10() {
    Check::<GenLiveResponseCreateEvent>(
        r#"{"type":"response.create","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape526C98407DD4AF38() {
    Check::<GenLiveResponseEvent>(
        r#"{"event":{"fixture":{"fixture":true}},"event_id":"fixture","type":"response.event","client_event_id":"fixture","delegation_id":"fixture"}"#,
        &["event", "event_id", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape56BA103F99C8D0D0() {
    Check::<GenLiveResponseItemCreateEvent>(
        r#"{"item":{"fixture":true},"type":"response.item.create","event_id":"fixture"}"#,
        &["item", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape3FB2F889CB03B0FA() {
    Check::<GenLiveResponsesDelegationConfig>(
        r#"{"model":"fixture","include_input_audio":true,"instructions":"fixture","max_output_tokens":1,"parallel_tool_calls":true,"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"verbosity":"low"},"tool_choice":"auto","tools":[{"fixture":true}]}"#,
        &["model"],
        &[],
        &[],
        &["model"],
    );
}
#[test]
fn PublicLivePublic1Shape88B364FC4D6A51C7() {
    Check::<GenLiveResponsesDelegationUpdateConfig>(
        r#"{"instructions":"fixture","max_output_tokens":1,"model":"fixture","parallel_tool_calls":true,"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"verbosity":"low"},"tool_choice":"auto","tools":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1ShapeEA61406097F9BEE1() {
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.started","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.updated","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.muted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","type":"session.input_audio.unmuted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.playing","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","type":"session.output_audio.fixture.played","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.instructions.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.thinking.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.commentary.appended","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"audio":"fixture","type":"session.input_audio.append"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"delta":"fixture","type":"session.output_audio.delta","end_ms":1,"start_ms":1}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.input_transcript.delta","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"delta":"fixture","end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.output_transcript.delta","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"delegation":{"id":"fixture","target":"client","type":"delegation","response_id":"fixture"},"event_id":"fixture","offset_ms":1,"type":"session.delegation.created","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"delegation_id":"fixture","event":{"decision":{"answers":[{"fixture":true}],"model":"fixture","usage":{"fixture":true}},"type":"decision.completed"},"event_id":"fixture","source_event_id":"fixture","source_event_type":"session.input_transcript.delta","trigger_id":"fixture","type":"decision.event"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","item":{"fixture":true},"type":"decision.item.created","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","item_id":"fixture","type":"decision.item.deleted","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event":{"fixture":{"fixture":true}},"event_id":"fixture","type":"response.event","client_event_id":"fixture","delegation_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","type":"session.usage.updated","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture","context_window":{"usage_ratio":0.5}}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","reason":"close_requested","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.closed","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"fixture","client_event_id":"fixture","param":"fixture"},"event_id":"fixture","type":"error","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"code":"fixture","event_id":"fixture","message":"fixture","type":"info","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.received"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.send","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event":"fixture","event_id":"fixture","type":"transport.dtmf.sent","client_event_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","type":"transport.ringing"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"event_id":"fixture","session_id":"fixture","type":"transport.answered"}"#,
        &[],
        &[],
        &[],
        &[],
    );
    Check::<PublicLiveServerEvent>(
        r#"{"error":{"code":"fixture","message":"fixture","type":"call_error","param":"fixture"},"event_id":"fixture","session_id":"fixture","type":"transport.failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape867CE9B8D7FE846E() {
    Check::<GenLiveServerEventSelector>(
        r#"{"type":"fixture","response_event":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape16D628A94E88860D() {
    Check::<GenLiveSessionCloseEvent>(
        r#"{"type":"session.close","event_id":"fixture"}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape5E991BC7CAC67E66() {
    Check::<GenLiveSessionClosedEvent>(
        r#"{"event_id":"fixture","reason":"close_requested","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.closed","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture"}"#,
        &["event_id", "reason", "session", "type", "usage"],
        &[],
        &[],
        &["event_id", "reason", "type", "usage"],
    );
}
#[test]
fn PublicLivePublic1Shape91CC0EA176A78397() {
    Check::<GenLiveSessionConfig>(
        r#"{"model":"fixture","audio":{"fixture":true},"client":{"fixture":true},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]}"#,
        &["model"],
        &[],
        &[],
        &["model"],
    );
}
#[test]
fn PublicLivePublic1ShapeF07C55E9EE0C04FC() {
    Check::<GenLiveSessionResource>(
        r#"{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]}"#,
        &["id", "expires_at", "model", "status"],
        &[],
        &[],
        &["id", "expires_at", "model", "status"],
    );
}
#[test]
fn PublicLivePublic1Shape07977CAD51FA1392() {
    Check::<GenLiveSessionStartEvent>(
        r#"{"session":{"model":"fixture","audio":{"fixture":true},"client":{"fixture":true},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.start","event_id":"fixture"}"#,
        &["session", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape825B7845CDFB5635() {
    Check::<GenLiveSessionStartedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.started","client_event_id":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape39A1C903CE2143A0() {
    Check::<GenLiveSessionUpdateConfig>(
        r#"{"delegation":{"fixture":true},"triggers":[{"fixture":true}]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicLivePublic1Shape427267E0593B4A71() {
    Check::<GenLiveSessionUpdateEvent>(
        r#"{"session":{"delegation":{"fixture":true},"triggers":[{"fixture":true}]},"type":"session.update","event_id":"fixture"}"#,
        &["session", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicLivePublic1Shape3323318A4A3F5F60() {
    Check::<GenLiveSessionUpdatedEvent>(
        r#"{"event_id":"fixture","session":{"id":"fixture","expires_at":1,"model":"fixture","status":"active","audio":{"format":{"fixture":true},"output":{"fixture":true}},"client":{"data_channel":{"allowed_client_events":"all","allowed_server_events":"all"}},"delegation":{"fixture":true},"input":[{"fixture":true}],"instructions":"fixture","safety_identifier":"fixture","speech_eagerness":{"fixture":true},"store":true,"triggers":[{"fixture":true}]},"type":"session.updated","client_event_id":"fixture"}"#,
        &["event_id", "session", "type"],
        &[],
        &[],
        &["event_id", "type"],
    );
}
#[test]
fn PublicLivePublic1Shape0C67AA78E30DCCD3() {
    Check::<GenLiveSessionUsage>(
        r#"{"seconds":0.5,"active_seconds":1,"paused_seconds":1}"#,
        &["seconds"],
        &[],
        &[],
        &["seconds"],
    );
}
#[test]
fn PublicLivePublic1Shape178C14E1C640A24B() {
    Check::<GenLiveSessionUsageUpdatedEvent>(
        r#"{"event_id":"fixture","type":"session.usage.updated","usage":{"seconds":0.5,"active_seconds":1,"paused_seconds":1},"client_event_id":"fixture","context_window":{"usage_ratio":0.5}}"#,
        &["event_id", "type", "usage"],
        &[],
        &[],
        &["event_id", "type", "usage"],
    );
}
#[test]
fn PublicLivePublic1ShapeCA6D24C3B1DD3FA2() {
    Check::<PublicLiveSpeechEagerness>(r#""low""#, &[], &[], &[], &[]);
    Check::<PublicLiveSpeechEagerness>(r#""medium""#, &[], &[], &[], &[]);
    Check::<PublicLiveSpeechEagerness>(r#""high""#, &[], &[], &[], &[]);
}
#[test]
fn PublicLivePublic1Shape547D3FCFA2685535() {
    Check::<GenLiveThinkingAppendEvent>(
        r#"{"content":"fixture","delegation_id":"fixture","type":"session.thinking.append","event_id":"fixture"}"#,
        &["content", "type"],
        &[],
        &[],
        &["content", "type"],
    );
}
#[test]
fn PublicLivePublic1ShapeB84FBAB62BCE80C5() {
    Check::<GenLiveThinkingAppendedEvent>(
        r#"{"end_ms":1,"event_id":"fixture","start_ms":1,"type":"session.thinking.appended","client_event_id":"fixture"}"#,
        &["end_ms", "event_id", "start_ms", "type"],
        &[],
        &[],
        &["end_ms", "event_id", "start_ms", "type"],
    );
}
