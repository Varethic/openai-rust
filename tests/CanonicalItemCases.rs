#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{CheckDecoded, CheckPinnedWire, Mock, TestResult};
use openai::WireContract::{
    ParseBoundedWireJson, RouteWireLocation, ValidateRawRouteResponse, ValidateRouteWire,
    WireValidation, WireValidationLimits,
};
#[tokio::test]
async fn CanonicalItemOrdinary04921E53BB45F860() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsTurnsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true,"last_id":"opaque-cursor"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionOpaqueItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .ListCanonical("session_id", "turn_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .PrepareListCanonical("session_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionOpaqueItemPage>(
        "client.beta.agents.sessions.turns.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.turns.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionOpaqueItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary050E0219115AFDDA() -> TestResult {
    let params: openai::IndexedResources::GenConversationsItemsListRequest = serde_json::from_str(
        r#"{"after":"after","include":["file_search_call.results"],"limit":0,"order":"asc"}"#,
    )?;
    let response = r#"{"data":[{"id":"fixture","content":[],"role":"unknown","status":"in_progress","type":"message","phase":"commentary"}],"has_more":true,"last_id":"opaque-cursor"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::ConversationItemPage = client
        .Conversations()
        .Items()
        .ListCanonical("conv_123", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareListCanonical("conv_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::ConversationItemPage>(
        "client.conversations.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.conversations.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::ConversationItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary319D3BC031DD8E08() -> TestResult {
    let params: openai::IndexedResources::GenConversationsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"role":"unknown","status":"in_progress","type":"message","phase":"commentary"}],"has_more":true,"last_id":"opaque-cursor"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::ConversationItemPage = client
        .Conversations()
        .Items()
        .ListCanonical("conv_123", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareListCanonical("conv_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::ConversationItemPage>(
        "client.conversations.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.conversations.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::ConversationItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary47F3A6B0E87170C0() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .ListCanonical("session_id", "subagent_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .PrepareListCanonical("session_id", "subagent_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionItemPage>(
        "client.beta.agents.sessions.subagents.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.subagents.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary49C3AAA13854BEC1() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsTurnsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true,"last_id":"opaque-cursor"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionOpaqueItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .ListCanonical("session_id", "turn_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Turns()
        .Items()
        .PrepareListCanonical("session_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionOpaqueItemPage>(
        "client.beta.agents.sessions.turns.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.turns.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionOpaqueItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("opaque-cursor"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary5783FE40F0AB0328() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .ListCanonical("session_id", "subagent_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Items()
        .PrepareListCanonical("session_id", "subagent_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionItemPage>(
        "client.beta.agents.sessions.subagents.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.subagents.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary81E4526F2EBDB574() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .ListCanonical("session_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .PrepareListCanonical("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionItemPage>(
        "client.beta.agents.sessions.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinary8B6F4AB24C392AC2() -> TestResult {
    let params: openai::IndexedResources::GenBetaResponsesInputItemsListRequest =
        serde_json::from_str(
            r#"{"after":"after","include":["file_search_call.results"],"limit":0,"openai-beta":["responses_multi_agent=v1"],"order":"asc"}"#,
        )?;
    let response = r#"{"data":[{"id":"fixture","content":[],"role":"user","type":"message","agent":{"agent_name":"fixture"},"status":"in_progress"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::BetaResponseItemPage = client
        .Beta()
        .Responses()
        .InputItems()
        .ListCanonical("response_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic2Types::PublicBetaBetaResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Responses()
        .InputItems()
        .PrepareListCanonical("response_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::BetaResponseItemPage>(
        "client.beta.responses.input_items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic2Types::PublicBetaBetaResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.responses.input_items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::BetaResponseItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic2Types::PublicBetaBetaResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["beta","true"],["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinaryA3CFB8929B96E53E() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .ListCanonical("session_id", "subagent_id", "turn_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .PrepareListCanonical("session_id", "subagent_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionItemPage>(
        "client.beta.agents.sessions.subagents.turns.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.subagents.turns.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinaryAF228FA2F0F93227() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .ListCanonical("session_id", "subagent_id", "turn_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .PrepareListCanonical("session_id", "subagent_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionItemPage>(
        "client.beta.agents.sessions.subagents.turns.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.subagents.turns.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id/items",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinaryB013C8FDEB7F71BD() -> TestResult {
    let params: openai::IndexedResources::GenConversationsItemsRetrieveRequest =
        serde_json::from_str(r#"{"include":["file_search_call.results"]}"#)?;
    let response = r#"{"id":"fixture","content":[],"role":"unknown","status":"in_progress","type":"message","phase":"commentary"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::ConversationItem = client
        .Conversations()
        .Items()
        .RetrieveCanonical("conv_123", "msg_abc", &params)
        .await?;
    assert!(matches!(
        &value,
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareRetrieveCanonical("conv_123", "msg_abc", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::ConversationItem>(
        "client.conversations.items.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert!(matches!(
        &value,
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.conversations.items.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::ConversationItem = serde_json::from_slice(&bytes)?;
    assert!(matches!(
        &value,
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[["include","file_search_call.results"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinaryBC593949084A020C() -> TestResult {
    let params: openai::IndexedResources::GenBetaResponsesInputItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"role":"user","type":"message","agent":{"agent_name":"fixture"},"status":"in_progress"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::BetaResponseItemPage = client
        .Beta()
        .Responses()
        .InputItems()
        .ListCanonical("response_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic2Types::PublicBetaBetaResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Responses()
        .InputItems()
        .PrepareListCanonical("response_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::BetaResponseItemPage>(
        "client.beta.responses.input_items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic2Types::PublicBetaBetaResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.responses.input_items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::BetaResponseItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic2Types::PublicBetaBetaResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinaryE1AB5B5A30F138B9() -> TestResult {
    let params: openai::IndexedResources::GenConversationsItemsRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"id":"fixture","content":[],"role":"unknown","status":"in_progress","type":"message","phase":"commentary"}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::ConversationItem = client
        .Conversations()
        .Items()
        .RetrieveCanonical("conv_123", "msg_abc", &params)
        .await?;
    assert!(matches!(
        &value,
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareRetrieveCanonical("conv_123", "msg_abc", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::ConversationItem>(
        "client.conversations.items.retrieve",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert!(matches!(
        &value,
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.conversations.items.retrieve",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::ConversationItem = serde_json::from_slice(&bytes)?;
    assert!(matches!(
        &value,
        openai::CommonPublicTypes::PublicConversationsConversationItem::Alternative1(_)
    ));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/conversations/conv_123/items/msg_abc",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemOrdinaryFD3ABDA0DB74EC63() -> TestResult {
    let params: openai::ExtraResources::GenBetaAgentsSessionsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"phase":"commentary","role":"user","status":"in_progress","turn_id":"fixture","type":"message"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::AgentSessionItemPage = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .ListCanonical("session_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .PrepareListCanonical("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::AgentSessionItemPage>(
        "client.beta.agents.sessions.items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.beta.agents.sessions.items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::AgentSessionItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::BetaPublic1Types::PublicBetaAgentSessionItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemStrict6C21D7135328328B() -> TestResult {
    let params: openai::StrictStableResources::GenResponsesInputItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = r#"{"data":[{"id":"fixture","content":[],"role":"user","type":"message","status":"in_progress"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::ResponseItemPage = client
        .StrictStable()
        .Responses()
        .InputItems()
        .ListCanonical("response_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::ResponsePublic2Types::PublicResponsesResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .StrictStable()
        .Responses()
        .InputItems()
        .PrepareListCanonical("response_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::ResponseItemPage>(
        "client.responses.input_items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::ResponsePublic2Types::PublicResponsesResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.responses.input_items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::ResponseItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::ResponsePublic2Types::PublicResponsesResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn CanonicalItemStrictC83FFAF166670583() -> TestResult {
    let params: openai::StrictStableResources::GenResponsesInputItemsListRequest =
        serde_json::from_str(
            r#"{"after":"after","include":["file_search_call.results"],"limit":0,"order":"asc"}"#,
        )?;
    let response = r#"{"data":[{"id":"fixture","content":[],"role":"user","type":"message","status":"in_progress"}],"has_more":true}"#;
    let expected: serde_json::Value = serde_json::from_str(response)?;
    let limits = WireValidationLimits::default();
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let value: openai::CanonicalItems::ResponseItemPage = client
        .StrictStable()
        .Responses()
        .InputItems()
        .ListCanonical("response_id", &params)
        .await?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::ResponsePublic2Types::PublicResponsesResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let plan = client
        .StrictStable()
        .Responses()
        .InputItems()
        .PrepareListCanonical("response_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let validated = ValidateRawRouteResponse::<openai::CanonicalItems::ResponseItemPage>(
        "client.responses.input_items.list",
        &raw,
        limits,
    )?;
    assert_eq!(validated.validation, WireValidation::Complete);
    let value = validated.value;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::ResponsePublic2Types::PublicResponsesResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected.clone())?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.Client()?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = Vec::new();
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let parsed = ParseBoundedWireJson(&bytes, limits)?;
    assert_eq!(
        ValidateRouteWire(
            "client.responses.input_items.list",
            RouteWireLocation::Result,
            &parsed,
            limits
        )?,
        WireValidation::Complete
    );
    let value: openai::CanonicalItems::ResponseItemPage = serde_json::from_slice(&bytes)?;
    assert_eq!(value.data.len(), 1);
    assert!(matches!(
        &value.data[0],
        openai::ResponsePublic2Types::PublicResponsesResponseItem::Alternative1(_)
    ));
    assert_eq!(value.NextAfter()?.as_deref(), Some("fixture"));
    CheckDecoded(serde_json::to_value(value)?, expected)?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/responses/response_id/input_items",
        serde_json::from_str(
            r#"[["after","after"],["include","file_search_call.results"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
