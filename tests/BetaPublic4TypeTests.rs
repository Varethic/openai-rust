// Native source-derived codec and presence assertions.
use openai::BetaPublic4Types::*;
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
fn PublicBetaPublic4Shape6A61A79912510514() {
    Check::<PublicBetaHostedEnvironmentFile>(
        r#"{"id":"fixture","file_id":"fixture","path":"fixture","size_bytes":1,"type":"file_id"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape609880F7FF04336B() {
    Check::<GenBetaHostedEnvironmentFileID>(
        r#"{"id":"fixture","file_id":"fixture","path":"fixture","size_bytes":1,"type":"file_id"}"#,
        &["id", "file_id", "path", "size_bytes", "type"],
        &[],
        &[],
        &["id", "file_id", "path", "size_bytes", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape8C8C3D625D88A906() {
    Check::<PublicBetaHostedEnvironmentFileParam>(
        r#"{"file_id":"fixture","path":"fixture","type":"file_id"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape2A3D9595CFF71C91() {
    Check::<PublicBetaHostedSkill>(
        r#"{"description":"fixture","name":"fixture","skill_id":"fixture","type":"skill_reference","version":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape63B4582DE15C8D50() {
    Check::<PublicBetaHostedSkillParam>(
        r#"{"skill_id":"fixture","type":"skill_reference","version":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape13064341376A87E9() {
    Check::<GenBetaHostedSkillReference>(
        r#"{"description":"fixture","name":"fixture","skill_id":"fixture","type":"skill_reference","version":"fixture"}"#,
        &["description", "name", "skill_id", "type", "version"],
        &[],
        &[],
        &["description", "name", "skill_id", "type", "version"],
    );
}
#[test]
fn PublicBetaPublic4Shape6F035672F0E7095C() {
    Check::<GenBetaInlineCapabilitySourceParam>(
        r#"{"data":"fixture","media_type":"application/zip","type":"base64"}"#,
        &["data", "media_type", "type"],
        &[],
        &[],
        &["data", "media_type", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape4B3A9733AA65643E() {
    Check::<PublicBetaInputContent>(
        r#"{"text":"fixture","type":"input_text"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeCF70774738504A14() {
    Check::<PublicBetaInputContentParam>(
        r#"{"text":"fixture","type":"input_text"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeD4BBD7341D53B4E7() {
    Check::<PublicBetaMcpTransport>(
        r#"{"server_url":"fixture","type":"http"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeCBE4A0375C555F61() {
    Check::<PublicBetaMcpTransportParam>(
        r#"{"server_url":"fixture","type":"http","authorization":"fixture","headers":{"fixture":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape4935E89535F5B9E2() {
    Check::<GenBetaOutputText>(
        r#"{"text":"fixture","type":"output_text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape9CDA5547B659AF9E() {
    Check::<PublicBetaPersistedAgentTool>(
        r#"{"defer_loading":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","async":true}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape4F697DFC9A570087() {
    Check::<PublicBetaPersistedAgentToolParam>(
        r#"{"async":true,"description":"fixture","name":"fixture","parameters":{"fixture":{"fixture":true}},"type":"function","defer_loading":true}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape6FF72BEAD2D4B4C6() {
    Check::<PublicBetaPersistedMcpTransport>(
        r#"{"headers":{"fixture":"fixture"},"server_url":"fixture","type":"http"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape6C0F23FF510F70EC() {
    Check::<PublicBetaPersistedMcpTransportParam>(
        r#"{"server_url":"fixture","type":"http","headers":{"fixture":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeBFA6CCC660AB2E32() {
    Check::<GenBetaSessionError>(
        r#"{"code":"fixture","message":"fixture","param":"fixture","type":"fixture"}"#,
        &["message", "type"],
        &[],
        &[],
        &["message", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape7CE9570835A548AB() {
    Check::<GenBetaSummaryText>(
        r#"{"text":"fixture","type":"summary_text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape4CD88C5710E9AEC9() {
    Check::<PublicBetaTextFormat>(r#"{"type":"text"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4ShapeFC795433CDE9ED1A() {
    Check::<PublicBetaTextFormatParam>(r#"{"type":"text"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4Shape950AF86837E1CE77() {
    Check::<PublicBetaWebSearchAction>(
        r#"{"queries":["fixture"],"query":"fixture","type":"search"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape1FC26E98488F6B59() {
    Check::<PublicBetaAgentsAutomation>(
        r#"{"id":"fixture","created_at":1,"created_by":{"fixture":true},"expression":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic","pause_reason":"target_session_failed"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape1CE54B0A29F05FAE() {
    Check::<GenBetaAgentsAutomationAgentConfig>(
        r#"{"instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}}"#,
        &[
            "model",
            "multi_agent",
            "reasoning",
            "service_tier",
            "text",
            "tools",
        ],
        &[],
        &[],
        &["model", "multi_agent", "reasoning", "service_tier"],
    );
}
#[test]
fn PublicBetaPublic4Shape4B7B782B923309BB() {
    Check::<PublicBetaAgentsAutomationCreatedBy>(r#"{"type":"developer"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4Shape65D3293D6C7B9C37() {
    Check::<PublicBetaAgentsAutomationEnvironment>(r#"{"type":"none"}"#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4ShapeADDBDCFAD880E8A8() {
    Check::<PublicBetaAgentsAutomationMetadataParam>(
        r#"{"fixture":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeCE856506F6627BE4() {
    Check::<PublicBetaAgentsAutomationTarget>(
        r#"{"agent":{"instructions":"fixture","model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"compaction":{"async":true},"experimental":{"time_awareness":true}},"agent_id":"fixture","environment":{"fixture":true},"input":[{"fixture":true}],"metadata":{"fixture":"fixture"},"type":"new_session","vault_ids":["fixture"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape9BDBB4646BDC6113() {
    Check::<PublicBetaAgentsAutomationTargetParam>(
        r#"{"environment":{"fixture":true},"input":[{"fixture":true}],"type":"new_session","agent":{"compaction":{"fixture":true},"experimental":{"fixture":true},"instructions":"fixture","model":"fixture","multi_agent":{"fixture":true},"reasoning":{"fixture":true},"service_tier":"auto","text":{"fixture":true},"tools":[{"fixture":true}]},"agent_id":"fixture","metadata":{"fixture":"fixture"},"vault_ids":["fixture"]}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeC90A538C41BA3D4D() {
    Check::<PublicBetaAgentsVaultStatus>(r#""active""#, &[], &[], &[], &[]);
    Check::<PublicBetaAgentsVaultStatus>(r#""archived""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4Shape362E3FB54B1DE161() {
    Check::<PublicBetaAgentsVaultStatusFilterParam>(r#""active""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4Shape42005E39EE5EE27F() {
    Check::<PublicBetaAgentsAutomationsAutomationInvocationSource>(
        r#"{"type":"manual"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape8202C5A710BA3736() {
    Check::<PublicBetaAgentsVaultsCredentialAuth>(
        r#"{"expires_at":"fixture","mcp_server_url":"fixture","refresh":{"client_id":"fixture","resource":"fixture","scope":"fixture","token_endpoint":"fixture","token_endpoint_auth":{"fixture":true}},"type":"mcp_oauth"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape02E016CEC9FAAAFE() {
    Check::<PublicBetaAgentsVaultsCredentialAuthCreateParam>(
        r#"{"access_token":"fixture","mcp_server_url":"fixture","type":"mcp_oauth","expires_at":"fixture","refresh":{"client_id":"fixture","refresh_token":"fixture","token_endpoint":"fixture","token_endpoint_auth":{"fixture":true},"resource":"fixture","scope":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeD1CD0AC539A87A87() {
    Check::<PublicBetaAgentsVaultsCredentialAuthRotateParam>(
        r#"{"type":"mcp_oauth","access_token":"fixture","expires_at":"fixture","refresh":{"refresh_token":"fixture","scope":"fixture","token_endpoint_auth":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape028CFC3C92132B16() {
    Check::<PublicBetaAgentsVaultsCredentialNetworking>(
        r#"{"type":"unrestricted"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeE641A545AFB779E9() {
    Check::<PublicBetaAgentsVaultsCredentialNetworkingParam>(
        r#"{"type":"unrestricted"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape8CE02B7883F04721() {
    Check::<PublicBetaAgentsVaultsMcpOauthTokenEndpointAuth>(
        r#"{"type":"none"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeFC9EEFE3D0AC235C() {
    Check::<PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthCreateParam>(
        r#"{"type":"none"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeC982B54E625350E0() {
    Check::<PublicBetaAgentsVaultsMcpOauthTokenEndpointAuthRotateParam>(
        r#"{"type":"client_secret_basic","client_secret":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape99AB073B8CEF8786() {
    Check::<GenBetaChatkitChatKitAttachment>(
        r#"{"id":"fixture","mime_type":"fixture","name":"fixture","preview_url":"fixture","type":"image"}"#,
        &["id", "mime_type", "name", "type"],
        &[],
        &[],
        &["id", "mime_type", "name", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape00A8A412BB887F4D() {
    Check::<GenBetaChatkitChatKitResponseOutputText>(
        r#"{"annotations":[{"fixture":true}],"text":"fixture","type":"output_text"}"#,
        &["annotations", "text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeB55AF400CFDA6DD2() {
    Check::<GenBetaChatkitChatKitThreadItemList>(
        r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        &["data", "has_more", "object"],
        &[],
        &[],
        &["has_more", "object"],
    );
}
#[test]
fn PublicBetaPublic4Shape1FC8D13414311DD5() {
    Check::<PublicBetaChatkitChatSessionStatus>(r#""active""#, &[], &[], &[], &[]);
    Check::<PublicBetaChatkitChatSessionStatus>(r#""expired""#, &[], &[], &[], &[]);
    Check::<PublicBetaChatkitChatSessionStatus>(r#""cancelled""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4Shape947A1F2443036FC9() {
    Check::<GenBetaResponsesBetaResponseItemList>(
        r#"{"data":[{"fixture":true}],"first_id":"fixture","has_more":true,"last_id":"fixture","object":"list"}"#,
        &["data", "first_id", "has_more", "last_id", "object"],
        &[],
        &[],
        &["first_id", "has_more", "last_id", "object"],
    );
}
#[test]
fn PublicBetaPublic4Shape4E71DE3EBAA0503A() {
    Check::<PublicBetaThreadsAnnotation>(
        r#"{"end_index":1,"file_citation":{"file_id":"fixture"},"start_index":1,"text":"fixture","type":"file_citation"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape7A73212BA3BE3693() {
    Check::<PublicBetaThreadsAnnotationDelta>(
        r#"{"index":1,"type":"file_citation","end_index":1,"file_citation":{"file_id":"fixture","quote":"fixture"},"start_index":1,"text":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeE5E59565208DF8AD() {
    Check::<GenBetaThreadsFileCitationAnnotation>(
        r#"{"end_index":1,"file_citation":{"file_id":"fixture"},"start_index":1,"text":"fixture","type":"file_citation"}"#,
        &["end_index", "file_citation", "start_index", "text", "type"],
        &[],
        &[],
        &["end_index", "file_citation", "start_index", "text", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeF1BFD6E8286838A6() {
    Check::<GenBetaThreadsFileCitationDeltaAnnotation>(
        r#"{"index":1,"type":"file_citation","end_index":1,"file_citation":{"file_id":"fixture","quote":"fixture"},"start_index":1,"text":"fixture"}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeBE8BD87C4FD1E3D6() {
    Check::<GenBetaThreadsFilePathAnnotation>(
        r#"{"end_index":1,"file_path":{"file_id":"fixture"},"start_index":1,"text":"fixture","type":"file_path"}"#,
        &["end_index", "file_path", "start_index", "text", "type"],
        &[],
        &[],
        &["end_index", "file_path", "start_index", "text", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeB6578EF30CEC46A4() {
    Check::<GenBetaThreadsFilePathDeltaAnnotation>(
        r#"{"index":1,"type":"file_path","end_index":1,"file_path":{"file_id":"fixture"},"start_index":1,"text":"fixture"}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape0DA2482FB44D87EC() {
    Check::<GenBetaThreadsImageFile>(
        r#"{"file_id":"fixture","detail":"auto"}"#,
        &["file_id"],
        &[],
        &[],
        &["file_id"],
    );
}
#[test]
fn PublicBetaPublic4ShapeFAB7E0DF4C9B5972() {
    Check::<GenBetaThreadsImageFileContentBlock>(
        r#"{"image_file":{"file_id":"fixture","detail":"auto"},"type":"image_file"}"#,
        &["image_file", "type"],
        &[],
        &[],
        &["image_file", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape9EE2715CF7C52812() {
    Check::<GenBetaThreadsImageFileDelta>(
        r#"{"detail":"auto","file_id":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape27A32FAB88B2959C() {
    Check::<GenBetaThreadsImageFileDeltaBlock>(
        r#"{"index":1,"type":"image_file","image_file":{"detail":"auto","file_id":"fixture"}}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape4BD08D4B54083EDD() {
    Check::<GenBetaThreadsImageURL>(
        r#"{"url":"fixture","detail":"auto"}"#,
        &["url"],
        &[],
        &[],
        &["url"],
    );
}
#[test]
fn PublicBetaPublic4Shape33CC13E5C57336AF() {
    Check::<GenBetaThreadsImageURLContentBlock>(
        r#"{"image_url":{"url":"fixture","detail":"auto"},"type":"image_url"}"#,
        &["image_url", "type"],
        &[],
        &[],
        &["image_url", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeB2E5205A4066DCA1() {
    Check::<GenBetaThreadsImageURLDelta>(
        r#"{"detail":"auto","url":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeC30D817840D84819() {
    Check::<GenBetaThreadsImageURLDeltaBlock>(
        r#"{"index":1,"type":"image_url","image_url":{"detail":"auto","url":"fixture"}}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape4E40E0FA954FC17D() {
    Check::<PublicBetaThreadsMessageContent>(
        r#"{"image_file":{"file_id":"fixture","detail":"auto"},"type":"image_file"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeC10393E5A83FAC95() {
    Check::<PublicBetaThreadsMessageContentDelta>(
        r#"{"index":1,"type":"image_file","image_file":{"detail":"auto","file_id":"fixture"}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape765628E125E8836E() {
    Check::<PublicBetaThreadsMessageContentPartParam>(
        r#"{"image_file":{"file_id":"fixture","detail":"auto"},"type":"image_file"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape35859AB93C9ABFB0() {
    Check::<GenBetaThreadsMessageDelta>(
        r#"{"content":[{"fixture":true}],"role":"user"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeC3A3B3FE10AB336D() {
    Check::<GenBetaThreadsMessageDeltaEvent>(
        r#"{"id":"fixture","delta":{"content":[{"fixture":true}],"role":"user"},"object":"thread.message.delta"}"#,
        &["id", "delta", "object"],
        &[],
        &[],
        &["id", "object"],
    );
}
#[test]
fn PublicBetaPublic4Shape0E5923D4485A9736() {
    Check::<GenBetaThreadsRefusalContentBlock>(
        r#"{"refusal":"fixture","type":"refusal"}"#,
        &["refusal", "type"],
        &[],
        &[],
        &["refusal", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeDA629915D05BD986() {
    Check::<GenBetaThreadsRefusalDeltaBlock>(
        r#"{"index":1,"type":"refusal","refusal":"fixture"}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape795E423EE77B1E30() {
    Check::<GenBetaThreadsRequiredActionFunctionToolCall>(
        r#"{"id":"fixture","function":{"arguments":"fixture","name":"fixture"},"type":"function"}"#,
        &["id", "function", "type"],
        &[],
        &[],
        &["id", "function", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeE9E8461292A6EC84() {
    Check::<PublicBetaThreadsRunStatus>(r#""queued""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""in_progress""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""requires_action""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""cancelling""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""cancelled""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""failed""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""completed""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""incomplete""#, &[], &[], &[], &[]);
    Check::<PublicBetaThreadsRunStatus>(r#""expired""#, &[], &[], &[], &[]);
}
#[test]
fn PublicBetaPublic4Shape3825E9EA941A46A3() {
    Check::<GenBetaThreadsText>(
        r#"{"annotations":[{"fixture":true}],"value":"fixture"}"#,
        &["annotations", "value"],
        &[],
        &[],
        &["value"],
    );
}
#[test]
fn PublicBetaPublic4Shape8397F70CB2DF6A06() {
    Check::<GenBetaThreadsTextContentBlock>(
        r#"{"text":{"annotations":[{"fixture":true}],"value":"fixture"},"type":"text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic4Shape86EC6315AFE23B8D() {
    Check::<GenBetaThreadsTextContentBlockParam>(
        r#"{"text":"fixture","type":"text"}"#,
        &["text", "type"],
        &[],
        &[],
        &["text", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape354ED7566AC5F481() {
    Check::<GenBetaThreadsTextDelta>(
        r#"{"annotations":[{"fixture":true}],"value":"fixture"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape89BEA87339C5775B() {
    Check::<GenBetaThreadsTextDeltaBlock>(
        r#"{"index":1,"type":"text","text":{"annotations":[{"fixture":true}],"value":"fixture"}}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeD807070A89080544() {
    Check::<GenBetaThreadsRunsCodeInterpreterLogs>(
        r#"{"index":1,"type":"logs","logs":"fixture"}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape09017163BEEB948C() {
    Check::<GenBetaThreadsRunsCodeInterpreterOutputImage>(
        r#"{"index":1,"type":"image","image":{"file_id":"fixture"}}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeC5BFE10CD4CF3373() {
    Check::<GenBetaThreadsRunsCodeInterpreterToolCall>(
        r#"{"id":"fixture","code_interpreter":{"input":"fixture","outputs":[{"fixture":true}]},"type":"code_interpreter"}"#,
        &["id", "code_interpreter", "type"],
        &[],
        &[],
        &["id", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape2E97595ABC3DE82D() {
    Check::<GenBetaThreadsRunsCodeInterpreterToolCallDelta>(
        r#"{"index":1,"type":"code_interpreter","id":"fixture","code_interpreter":{"input":"fixture","outputs":[{"fixture":true}]}}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeF6817006A34EA4F3() {
    Check::<GenBetaThreadsRunsFileSearchToolCall>(
        r#"{"id":"fixture","file_search":{"ranking_options":{"ranker":"auto","score_threshold":0.5},"results":[{"file_id":"fixture","file_name":"fixture","score":0.5,"content":[{"fixture":true}]}]},"type":"file_search"}"#,
        &["id", "file_search", "type"],
        &[],
        &[],
        &["id", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape1D4A29DC111E2474() {
    Check::<GenBetaThreadsRunsFileSearchToolCallDelta>(
        r#"{"file_search":{"fixture":true},"index":1,"type":"file_search","id":"fixture"}"#,
        &["file_search", "index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeAC9D57457911E40C() {
    Check::<GenBetaThreadsRunsFunctionToolCall>(
        r#"{"id":"fixture","function":{"arguments":"fixture","name":"fixture","output":"fixture"},"type":"function"}"#,
        &["id", "function", "type"],
        &[],
        &[],
        &["id", "function", "type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeD43CCC649C50C27A() {
    Check::<GenBetaThreadsRunsFunctionToolCallDelta>(
        r#"{"index":1,"type":"function","id":"fixture","function":{"arguments":"fixture","name":"fixture","output":"fixture"}}"#,
        &["index", "type"],
        &[],
        &[],
        &["index", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape883A7EE3D35C0469() {
    Check::<GenBetaThreadsRunsMessageCreationStepDetails>(
        r#"{"message_creation":{"message_id":"fixture"},"type":"message_creation"}"#,
        &["message_creation", "type"],
        &[],
        &[],
        &["message_creation", "type"],
    );
}
#[test]
fn PublicBetaPublic4Shape2DACCB88E79FBC48() {
    Check::<GenBetaThreadsRunsRunStepDelta>(
        r#"{"step_details":{"type":"message_creation","message_creation":{"fixture":true}}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape17810B4001045A9A() {
    Check::<GenBetaThreadsRunsRunStepDeltaEvent>(
        r#"{"id":"fixture","delta":{"step_details":{"type":"message_creation","message_creation":{"fixture":true}}},"object":"thread.run.step.delta"}"#,
        &["id", "delta", "object"],
        &[],
        &[],
        &["id", "object"],
    );
}
#[test]
fn PublicBetaPublic4Shape705E84EB5F871030() {
    Check::<GenBetaThreadsRunsRunStepDeltaMessageDelta>(
        r#"{"type":"message_creation","message_creation":{"fixture":true}}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic4ShapeDD6A4F34D468A827() {
    Check::<PublicBetaThreadsRunsRunStepInclude>(
        r#""step_details.tool_calls[*].file_search.results[*].content""#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape0EF2327C1F3F8563() {
    Check::<PublicBetaThreadsRunsToolCall>(
        r#"{"id":"fixture","code_interpreter":{"input":"fixture","outputs":[{"fixture":true}]},"type":"code_interpreter"}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4ShapeE27980890E539AB7() {
    Check::<PublicBetaThreadsRunsToolCallDelta>(
        r#"{"index":1,"type":"code_interpreter","id":"fixture","code_interpreter":{"input":"fixture","outputs":[{"fixture":true}]}}"#,
        &[],
        &[],
        &[],
        &[],
    );
}
#[test]
fn PublicBetaPublic4Shape1994A9EED500ED43() {
    Check::<GenBetaThreadsRunsToolCallDeltaObject>(
        r#"{"type":"tool_calls","tool_calls":[{"fixture":true}]}"#,
        &["type"],
        &[],
        &[],
        &["type"],
    );
}
#[test]
fn PublicBetaPublic4Shape726377CD457F9AAA() {
    Check::<GenBetaThreadsRunsToolCallsStepDetails>(
        r#"{"tool_calls":[{"fixture":true}],"type":"tool_calls"}"#,
        &["tool_calls", "type"],
        &[],
        &[],
        &["type"],
    );
}
