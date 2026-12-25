#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::AdminResources as Admin;
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::{IndexedList, IndexedNextPage, IndexedPage};
use serde_json::Value;
#[tokio::test]
async fn PinnedOrdinary0043401A799562A2() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().HistoryStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsHistoryStore, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsHistoryStore, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary01A005F78BD250E8() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .Retrieve("project_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceTierSettings()
        .PrepareRetrieve("project_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceTierSettings = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectServiceTierSettings =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"default":"standard","enabled_tiers":"all","object":"project.service_tier_settings"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_tier_settings",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary02DEFDA5FC46C07D() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Retrieve("project_id", "user_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareRetrieve("project_id", "user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0443A70FED53AF8E() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageAudioTranscriptionsRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .AudioTranscriptions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareAudioTranscriptions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageAudioTranscriptionsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageAudioTranscriptionsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_transcriptions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary050E0219115AFDDA() -> TestResult {
    let params: Indexed::GenConversationsItemsListRequest = serde_json::from_str(
        r#"{"after":"after","include":["file_search_call.results"],"limit":0,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Conversations()
        .Items()
        .List("conv_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareList("conv_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Value, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"fixture":true}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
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
async fn PinnedOrdinary08318312DEC205FD() -> TestResult {
    let params: Extra::GenWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().Test("whe_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareTest("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpointTestResult = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenWebhooksWebhookEndpointTestResult =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"event_type":"fixture","object":"webhook_endpoint.test","status_code":1,"success":true,"webhook_endpoint_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/test",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0A064791D5C1C310() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_federation_rule.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Delete("x", "x")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_federation_rule.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareDelete("x", "x")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_federation_rule.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRuleDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_federation_rule.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0ACEA5BCCDBBF88E() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersCreateRequest =
        serde_json::from_str(r#"{"role":"role","email":"email","user_id":"user_id"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Create("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role","email":"email","user_id":"user_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareCreate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role","email":"email","user_id":"user_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role","email":"email","user_id":"user_id"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary0CD381833A95BEF5() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsCreateRequest = serde_json::from_str(
        r#"{"assistant_id":"assistant_id","include":["step_details.tool_calls[*].file_search.results[*].content"],"additional_instructions":"additional_instructions","additional_messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","stream":false,"temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Create("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":false,"assistant_id":"assistant_id","additional_instructions":"additional_instructions","additional_messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareCreate("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsRun = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":false,"assistant_id":"assistant_id","additional_instructions":"additional_instructions","additional_messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsRun =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":false,"assistant_id":"assistant_id","additional_instructions":"additional_instructions","additional_messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"reasoning_effort":"none","response_format":"auto","temperature":1,"tool_choice":"none","tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary107D1185F10FD6E8() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsEventsCreateRequest = serde_json::from_str(
        r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}],"idempotency_key":"x"}"#,
    )?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .Create("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("*/*", serde_json::from_str(r#""x""#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Events()
        .PrepareCreate("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("*/*", serde_json::from_str(r#""x""#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/sessions/session_id/events",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("*/*", serde_json::from_str(r#""x""#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary125A9843DB89B6A9() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsMessagesCreateRequest =
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Create("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareCreate("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsMessage = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsMessage =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary147817F7E4F88F5E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.retrieve")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Videos().Retrieve("video_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Videos().PrepareRetrieve("video_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenVideo = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenVideo =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"completed_at":1,"created_at":1,"error":{"code":"fixture","headers":{"fixture":"fixture"},"message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"expires_at":1,"id":"fixture","model":"fixture","object":"video","progress":1,"prompt":"fixture","remixed_from_video_id":"fixture","seconds":{"fixture":true},"size":"720x1280","status":"queued"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/video_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary16388F001C0D2311() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsTextWatermarkingUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .Update("proj_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .PrepareUpdate("proj_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectTextWatermarking = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectTextWatermarking =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1854644FA128E2C3() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageFileSearchCallsRequest = serde_json::from_str(
        r#"{"start_time":0,"api_key_ids":["string"],"bucket_width":"1m","end_time":0,"group_by":["project_id"],"limit":0,"page":"page","project_ids":["string"],"user_ids":["string"],"vector_store_ids":["string"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .FileSearchCalls(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"],["user_ids","string"],["vector_store_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareFileSearchCalls(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageFileSearchCallsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"],["user_ids","string"],["vector_store_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageFileSearchCallsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/file_search_calls",
        serde_json::from_str(
            r#"[["start_time","0"],["api_key_ids","string"],["bucket_width","1m"],["end_time","0"],["group_by","project_id"],["limit","0"],["page","page"],["project_ids","string"],["user_ids","string"],["vector_store_ids","string"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1A09FCD02125232C() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":["fixture"],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().EventTypes().List().await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().EventTypes().PrepareList()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEventTypeList = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenWebhooksWebhookEventTypeList =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1BE911C195CD30FB() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .MemoryStores()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsMemoryStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1D1C0B63DE9B5B3E() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsUsersUpdateRequest =
        serde_json::from_str(r#"{"role":"role"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Update("project_id", "user_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .PrepareUpdate("project_id", "user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"email":"fixture","id":"fixture","name":"fixture","object":"organization.project.user","role":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"role":"role"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1DB668B21301CD9C() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .Delete("project_id", "user_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Users()
        .Roles()
        .PrepareDelete("project_id", "user_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsUsersRoleDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/users/user_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary1EECFD0950798F9A() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Update("store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareUpdate("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsHistoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsHistoryStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2115D504967E12BB() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Update("automation_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .PrepareUpdate("automation_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenAutomationRootUnion = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenAutomationRootUnion =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"created_by":{"fixture":true},"expression":"fixture","id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"agent.automation","pause_reason":"target_session_failed","status":"active","target":{"fixture":true},"timezone":"fixture","type":"periodic"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/automations/automation_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary220AF19018A27FAD() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsApiKeysListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectAPIKey, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectAPIKey, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary23AD222A4B8DB529() -> TestResult {
    let params: Admin::GenAdminOrganizationRolesCreateRequest = serde_json::from_str(
        r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Roles()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationRole = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationRole =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"permissions":["string"],"role_name":"role_name","description":"description"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary24FE12B4A69A6AAF() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Update("project_id", "alert_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareUpdate("project_id", "alert_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary27A790E56A456A77() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .Create("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .SpendAlerts()
        .PrepareCreate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2901B751A09B19AA() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .Retrieve("session_id", "artifact_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts/artifact_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareRetrieve("session_id", "artifact_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsSessionsSessionArtifact = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts/artifact_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsSessionsSessionArtifact =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts/artifact_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2D09D46FD7E6C7F8() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Delete("store_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareDelete("store_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsHistoryStoreDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsHistoryStoreDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/history_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary2E4430277C487284() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Indexed::GenEvalListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Indexed::GenEvalListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary30A0682CBDF7E1E3() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresCreateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .HistoryStores()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsHistoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsHistoryStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary31FA76FF46EF8E09() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Roles()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationRole, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/roles",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary35659728F3E47B91() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsMessagesListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Messages()
        .PrepareList("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaThreadsMessage, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaThreadsMessage, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/messages",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary36EAE1B375699B98() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .Retrieve("group_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Roles()
        .PrepareRetrieve("group_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupsRoleRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationGroupsRoleRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3807548904D9E5F6() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.steps.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsStepsListRequest = serde_json::from_str(
        r#"{"after":"after","before":"before","include":["step_details.tool_calls[*].file_search.results[*].content"],"limit":0,"order":"asc"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .List("thread_id", "run_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["include","step_details.tool_calls[*].file_search.results[*].content"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan =
        client
            .Beta()
            .Threads()
            .Runs()
            .Steps()
            .PrepareList("thread_id", "run_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaThreadsRunsRunStep, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["include","step_details.tool_calls[*].file_search.results[*].content"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaThreadsRunsRunStep, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["include","step_details.tool_calls[*].file_search.results[*].content"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary392FCB8BD1863639() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_provider.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .Delete("x")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_provider.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareDelete("x")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProviderDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_provider.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProviderDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.workload_identity_provider.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/workload_identity_providers/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3BD997DFDDF80E7B() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"data":["fixture"],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .EventTypes()
        .List()
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .EventTypes()
        .PrepareList()?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEventTypeList = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEventTypeList =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":["fixture"],"object":"list"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_event_types",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary3E71D65E979D850C() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsArtifactsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Artifacts()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionArtifact, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsSessionArtifact, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"environment_id":"fixture","id":"fixture","object":"agent.session.artifact","path":"fixture","session_id":"fixture","size_bytes":1,"turn_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/artifacts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4102F7522EEFA4B8() -> TestResult {
    let params: Extra::GenContainersListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"name":"name","order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Containers().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["name","name"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Containers().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenContainerListResponse, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["name","name"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenContainerListResponse, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_after":{"anchor":"last_active_at","minutes":1},"id":"fixture","last_active_at":1,"memory_limit":"1g","name":"fixture","network_policy":{"allowed_domains":["fixture"],"type":"allowlist"},"object":"fixture","status":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/containers",
        serde_json::from_str(
            r#"[["after","after"],["limit","0"],["name","name"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary447EE750F77DC749() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCredentialsCreateRequest = serde_json::from_str(
        r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Create("vault_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareCreate("vault_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVaultsCredential = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsVaultsCredential =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary46BE0A87C40C81FD() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .Retrieve("project_id", "group_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareRetrieve("project_id", "group_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assignment_sources":[{"principal_id":"fixture","principal_type":"fixture"}],"created_at":1,"created_by":"fixture","created_by_user_obj":{"fixture":{"fixture":true}},"description":"fixture","id":"fixture","metadata":{"fixture":{"fixture":true}},"name":"fixture","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture","updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary480C00B6918802E6() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsCreateRequest = serde_json::from_str(
        r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom","include_sample_schema":true},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}],"metadata":{"foo":"string"},"name":"name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom","include_sample_schema":true},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}],"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom","include_sample_schema":true},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}],"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source_config":{"item_schema":{"foo":"bar"},"type":"custom","include_sample_schema":true},"testing_criteria":[{"input":[{"content":"content","role":"role"}],"labels":["string"],"model":"model","name":"name","passing_labels":["string"],"type":"label_model"}],"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary49D902325FFDF699() -> TestResult {
    let params: Extra::GenWebhooksCreateRequest = serde_json::from_str(
        r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpointWithSecret = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenWebhooksWebhookEndpointWithSecret =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["health.alert.triggered"],"name":"x","url":"https://"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4B93E9CFF00AC49A() -> TestResult {
    let params: Extra::GenRealtimeCallsRejectRequest =
        serde_json::from_str(r#"{"status_code":486}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Realtime().Calls().Reject("call_id", &params).await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":486}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Realtime()
        .Calls()
        .PrepareReject("call_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":486}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/reject",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"status_code":486}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4E081544033F475C() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageModerationsRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .Moderations(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareModerations(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageModerationsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageModerationsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/moderations",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4EEF07982E132009() -> TestResult {
    let params: Admin::GenAdminOrganizationAdminApiKeysListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .AdminApiKeys()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAdminAPIKey, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAdminAPIKey, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.admin_api_key","owner":{"created_at":1,"id":"fixture","name":"fixture","object":"fixture","role":"fixture","type":"fixture"},"redacted_value":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/admin_api_keys",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary4FDFCE2582609597() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsRunsCreateRequest = serde_json::from_str(
        r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"},"sample":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"},"metadata":{"foo":"string"},"name":"name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Create("eval_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"},"sample":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"},"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareCreate("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalsRunCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"},"sample":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"},"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalsRunCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source":{"fixture":true},"error":{"code":"fixture","message":"fixture"},"eval_id":"fixture","id":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"eval.run","per_model_usage":[{"cached_tokens":1,"completion_tokens":1,"invocation_count":1,"model_name":"fixture","prompt_tokens":1,"total_tokens":1}],"per_testing_criteria_results":[{"failed":1,"passed":1,"testing_criteria":"fixture"}],"report_url":"fixture","result_counts":{"errored":1,"failed":1,"passed":1,"total":1},"status":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"},"sample":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"},"metadata":{"foo":"string"},"name":"name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary50F124EB7BF34F0A() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"metadata":{"foo":"string"},"order":"asc","status":"active"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Vaults().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["metadata[foo]","string"],["order","asc"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().Vaults().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsVault, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["metadata[foo]","string"],["order","asc"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsVault, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["metadata[foo]","string"],["order","asc"],["status","active"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary533D2F9678113807() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsCertificatesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsCertificateListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsCertificateListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary57035B98B7E11777() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsListRequest =
        serde_json::from_str(r#"{"after":"after","include_archived":true,"limit":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[["after","after"],["include_archived","true"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProject, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[["after","after"],["include_archived","true"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProject, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"archived_at":1,"created_at":1,"external_key_id":"fixture","id":"fixture","name":"fixture","object":"organization.project","residency":"GLOBAL","status":"fixture"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects",
        serde_json::from_str(r#"[["after","after"],["include_archived","true"],["limit","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5AA89AA31D028B9B() -> TestResult {
    let params: Admin::GenAdminOrganizationAuditLogsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .AuditLogs()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .AuditLogs()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAuditLogListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationAuditLogListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"actor":{"api_key":{"id":"fixture","service_account":{"fixture":true},"type":"user","user":{"fixture":true}},"session":{"ip_address":"fixture","user":{"fixture":true}},"type":"session"},"api_key.created":{"data":{"scopes":["fixture"]},"id":"fixture"},"api_key.deleted":{"id":"fixture"},"api_key.updated":{"changes_requested":{"expires_in_seconds":1,"scopes":["fixture"]},"id":"fixture"},"certificate.created":{"id":"fixture","name":"fixture"},"certificate.deleted":{"certificate":"fixture","id":"fixture","name":"fixture"},"certificate.updated":{"id":"fixture","name":"fixture"},"certificates.activated":{"certificates":[{"fixture":true}]},"certificates.deactivated":{"certificates":[{"fixture":true}]},"checkpoint.permission.created":{"data":{"fine_tuned_model_checkpoint":"fixture","project_id":"fixture"},"id":"fixture"},"checkpoint.permission.deleted":{"id":"fixture"},"effective_at":1,"external_key.registered":{"data":{"fixture":true},"id":"fixture"},"external_key.removed":{"id":"fixture"},"external_storage.registered":{"data":{"geography":"fixture","provider":{"fixture":true}},"id":"fixture"},"external_storage.removed":{"id":"fixture"},"group.created":{"data":{"group_name":"fixture"},"id":"fixture"},"group.deleted":{"id":"fixture"},"group.updated":{"changes_requested":{"group_name":"fixture"},"id":"fixture"},"id":"fixture","invite.accepted":{"id":"fixture"},"invite.deleted":{"id":"fixture"},"invite.sent":{"data":{"email":"fixture","role":"fixture"},"id":"fixture"},"ip_allowlist.config.activated":{"configs":[{"fixture":true}]},"ip_allowlist.config.deactivated":{"configs":[{"fixture":true}]},"ip_allowlist.created":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.deleted":{"allowed_ips":["fixture"],"id":"fixture","name":"fixture"},"ip_allowlist.updated":{"allowed_ips":["fixture"],"id":"fixture"},"login.failed":{"error_code":"fixture","error_message":"fixture"},"login.succeeded":{"fixture":true},"logout.failed":{"error_code":"fixture","error_message":"fixture"},"logout.succeeded":{"fixture":true},"organization.updated":{"changes_requested":{"api_call_logging":"fixture","api_call_logging_project_ids":"fixture","description":"fixture","name":"fixture","threads_ui_visibility":"fixture","title":"fixture","usage_dashboard_visibility":"fixture"},"id":"fixture"},"project":{"id":"fixture","name":"fixture"},"project.archived":{"id":"fixture"},"project.created":{"data":{"name":"fixture","title":"fixture"},"id":"fixture"},"project.deleted":{"id":"fixture"},"project.updated":{"changes_requested":{"title":"fixture"},"id":"fixture"},"rate_limit.deleted":{"id":"fixture"},"rate_limit.updated":{"changes_requested":{"batch_1_day_max_input_tokens":1,"max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1},"id":"fixture"},"role.assignment.created":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.assignment.deleted":{"id":"fixture","principal_id":"fixture","principal_type":"fixture","resource_id":"fixture","resource_type":"fixture"},"role.bound_to_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.created":{"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"role.deleted":{"id":"fixture"},"role.unbound_from_resource":{"connector_id":"fixture","connector_name":"fixture","enabled":true,"id":"fixture","permissions":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_id":"fixture","source":"role_toggle","workspace_id":"fixture"},"role.updated":{"changes_requested":{"description":"fixture","metadata":{"fixture":true},"permissions_added":["fixture"],"permissions_removed":["fixture"],"resource_id":"fixture","resource_type":"fixture","role_name":"fixture"},"id":"fixture"},"scim.disabled":{"id":"fixture"},"scim.enabled":{"id":"fixture"},"service_account.created":{"data":{"role":"fixture"},"id":"fixture"},"service_account.deleted":{"id":"fixture"},"service_account.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"type":"api_key.created","user.added":{"data":{"role":"fixture"},"id":"fixture"},"user.deleted":{"id":"fixture"},"user.updated":{"changes_requested":{"role":"fixture"},"id":"fixture"},"workload_identity_provider.created":{"data":{"fixture":true},"id":"fixture"},"workload_identity_provider.deleted":{"id":"fixture","name":"fixture"},"workload_identity_provider.updated":{"changes_requested":{"fixture":true},"id":"fixture"},"workload_identity_provider_mapping.created":{"data":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"},"workload_identity_provider_mapping.deleted":{"id":"fixture","identity_provider_id":"fixture","project_id":"fixture","service_account_id":"fixture"},"workload_identity_provider_mapping.updated":{"changes_requested":{"fixture":true},"id":"fixture","identity_provider_id":"fixture"}}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/audit_logs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5C3B512AF6951886() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectHostedToolPermissions = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectHostedToolPermissions =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary5F320288147C448C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.videos.get_character")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Sora API is scheduled to permanently shut down on September 24, 2026."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Videos().GetCharacter("char_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"created_at":1,"id":"fixture","name":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/characters/char_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Videos().PrepareGetCharacter("char_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenVideoGetCharacterResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"created_at":1,"id":"fixture","name":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/characters/char_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenVideoGetCharacterResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"created_at":1,"id":"fixture","name":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/videos/characters/char_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary60B0880A3A321D89() -> TestResult {
    let params: Extra::GenBetaAgentsMemoryStoresUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .MemoryStores()
        .Update("store_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .MemoryStores()
        .PrepareUpdate("store_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsMemoryStore = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsMemoryStore =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/memory_stores/store_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary624D06ABA6F5D6C1() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesRetrieveRequest =
        serde_json::from_str(r#"{"include":["content"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Retrieve("certificate_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[["include","content"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareRetrieve("certificate_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationCertificate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[["include","content"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationCertificate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/certificates/certificate_id",
        serde_json::from_str(r#"[["include","content"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary64F27F6AD0919816() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesCreateRequest =
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Create("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareCreate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/x/health/alert_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300,"status_class":"all","status_codes":[0]},"name":"x","enabled":true,"filters":{"models":["string"],"observability_tags":["360"],"project_ids":["string"],"service_tiers":["default"]},"notifications":{"email":{"addresses":["xxx"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary672EF6A400BDDB6B() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().Update("thread_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .PrepareUpdate("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThread = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThread =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary68E0E480D82E37B5() -> TestResult {
    let params: Extra::GenBetaAgentsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgent, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgent, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary69B7CA94EA3D56E4() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.list")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsListRequest =
        serde_json::from_str(r#"{"after":"after","before":"before","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Assistants().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Assistants().PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAssistant, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAssistant, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/assistants",
        serde_json::from_str(
            r#"[["after","after"],["before","before"],["limit","0"],["order","asc"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6ABEA362A695111A() -> TestResult {
    let params: Indexed::GenBetaResponsesDeleteRequest =
        serde_json::from_str(r#"{"openai-beta":["responses_multi_agent=v1"]}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Beta()
        .Responses()
        .Delete("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareDelete("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary6C20A66033F27640() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .Delete("project_id", "group_id", "role_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Groups()
        .Roles()
        .PrepareDelete("project_id", "group_id", "role_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsGroupsRoleDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/projects/project_id/groups/group_id/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7031F8B7BB351D1B() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersListRequest =
        serde_json::from_str(r#"{"after":"x","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[["after","x"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvider, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[["after","x"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationWorkloadIdentityProvider, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_transformations":[{"attribute":"fixture","expression":"fixture"}],"audience":"fixture","created_at":1,"description":"fixture","enabled":true,"id":"fixture","issuer":"fixture","name":"fixture","object":"organization.workload_identity_provider","type":"oidc","updated_at":1,"verification":{"fixture":true}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers",
        serde_json::from_str(r#"[["after","x"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary71BF96A0EFE654B7() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsOutcomeEvaluationsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .List("session_id", "outcome_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .OutcomeEvaluations()
        .PrepareList("session_id", "outcome_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsOutcomeEvaluation, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsSessionsOutcomeEvaluation, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"error":{"code":"fixture","message":"fixture"},"feedback":"fixture","id":"fixture","iteration":1,"outcome_id":"fixture","session_id":"fixture","status":"queued","turn_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"verdict":"pass"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/outcomes/outcome_id/evaluations",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary737040418029F281() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .List("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareList("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
        false,
    > = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<
        Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule,
        false,
    > = serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary751E5E7B60F9CEC3() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsCertificatesActivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .Activate("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareActivate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedList<Admin::GenAdminOrganizationProjectsCertificateActivateResponse> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedList<Admin::GenAdminOrganizationProjectsCertificateActivateResponse> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/certificates/activate",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary765FAD739E1CAFD3() -> TestResult {
    let params: Extra::GenWebhooksUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().Update("whe_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareUpdate("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpoint = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenWebhooksWebhookEndpoint =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7846472C6E6F4D74() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.list")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .List("thread_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Threads()
        .Runs()
        .PrepareList("thread_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaThreadsRun, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaThreadsRun, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7D3888DC90BD9733() -> TestResult {
    let params: Admin::GenAdminOrganizationCertificatesCreateRequest =
        serde_json::from_str(r#"{"certificate":"certificate"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Certificates()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"certificate"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Certificates()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationCertificate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"certificate"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationCertificate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"active":true,"certificate_details":{"content":"fixture","expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"certificate"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/certificates",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"certificate":"certificate"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary7EC80C0638A4F508() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.retrieve")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Retrieve("eval_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareRetrieve("eval_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary81E4526F2EBDB574() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsItemsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
async fn PinnedOrdinary8449D5CD21682008() -> TestResult {
    let params: Extra::GenWebhooksRotateSecretRequest =
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Webhooks().RotateSecret("whe_123", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Webhooks().PrepareRotateSecret("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenWebhooksWebhookEndpointWithSecret = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenWebhooksWebhookEndpointWithSecret =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret":"fixture","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/webhook_endpoints/whe_123/rotate_secret",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"keep_old_secret_active_for_24_hours":true}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8897957C275A9A1B() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Update("user_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .PrepareUpdate("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8A64B8300767B12B() -> TestResult {
    let params: Extra::GenRealtimeTranslationsClientSecretsCreateRequest = serde_json::from_str(
        r#"{"session":{"model":"model","audio":{"input":{"noise_reduction":{"type":"near_field","strength":0},"transcription":{"model":"model"}},"output":{"language":"language"}}},"expires_after":{"anchor":"created_at","seconds":10}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"model","audio":{"input":{"noise_reduction":{"type":"near_field","strength":0},"transcription":{"model":"model"}},"output":{"language":"language"}}},"expires_after":{"anchor":"created_at","seconds":10}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Realtime()
        .Translations()
        .ClientSecrets()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"model","audio":{"input":{"noise_reduction":{"type":"near_field","strength":0},"transcription":{"model":"model"}},"output":{"language":"language"}}},"expires_after":{"anchor":"created_at","seconds":10}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenRealtimeRealtimeTranslationClientSecretCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"expires_at":1,"session":{"audio":{"input":{"fixture":true},"output":{"fixture":true}},"expires_at":1,"id":"fixture","model":"fixture","type":"translation"},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/translations/client_secrets",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"session":{"model":"model","audio":{"input":{"noise_reduction":{"type":"near_field","strength":0},"transcription":{"model":"model"}},"output":{"language":"language"}}},"expires_after":{"anchor":"created_at","seconds":10}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8B72017D5F7C0801() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"agent.session.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Delete("session_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.session.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .PrepareDelete("session_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentSessionDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.session.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentSessionDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.session.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/sessions/session_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8C5FDC8D289F4893() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .Retrieve("proj_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .SpendLimit()
        .PrepareRetrieve("proj_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendLimit = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectSpendLimit =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"fixture","enforcement":{"status":"fixture"},"interval":"fixture","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"project.spend_limit","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/proj_123/spend_limit",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary8E5999D849E54218() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendAlertsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationSpendAlert, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationSpendAlert, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/spend_alerts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary92667A1138403721() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectServiceAccount, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsProjectServiceAccount, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account","role":"owner"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/service_accounts",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary95B8A250002DBF6C() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"key_ocid":"key_ocid","name":"name","region":"region","type":"oci","vault_ocid":"vault_ocid","key_version_ocid":"key_version_ocid","purpose":"ekm"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"oci","purpose":"ekm","key_ocid":"key_ocid","region":"region","vault_ocid":"vault_ocid","key_version_ocid":"key_version_ocid"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"oci","purpose":"ekm","key_ocid":"key_ocid","region":"region","vault_ocid":"vault_ocid","key_version_ocid":"key_version_ocid"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"oci","purpose":"ekm","key_ocid":"key_ocid","region":"region","vault_ocid":"vault_ocid","key_version_ocid":"key_version_ocid"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9810C187F68F73CA() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksUpdateRequest = serde_json::from_str(
        r#"{"event_types":["safety.warning_issued"],"name":"Operations warnings","url":"https://example.com/openai/webhooks"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .Update("whe_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["safety.warning_issued"],"name":"Operations warnings","url":"https://example.com/openai/webhooks"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareUpdate("whe_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEndpoint = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["safety.warning_issued"],"name":"Operations warnings","url":"https://example.com/openai/webhooks"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationWebhookEndpoint =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/webhook_endpoints/whe_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"event_types":["safety.warning_issued"],"name":"Operations warnings","url":"https://example.com/openai/webhooks"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9A5C2DB00748121B() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Retrieve("session_id", "subagent_id", "turn_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .PrepareRetrieve("session_id", "subagent_id", "turn_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsSessionsTurn = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsSessionsTurn =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"agent_id":"fixture","completed_at":1,"created_at":1,"error":{"code":"context_length_exceeded","message":"fixture"},"id":"fixture","object":"agent.session.turn","prompt_cache_options":{"ttl":"30m"},"session_id":"fixture","started_at":1,"status":"queued","subagent_id":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/sessions/session_id/subagents/subagent_id/turns/turn_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9BC0B35965032533() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest =
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":0,"max_audio_megabytes_per_1_minute":0,"max_images_per_1_minute":0,"max_requests_per_1_day":0,"max_requests_per_1_minute":0,"max_tokens_per_1_minute":0}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .UpdateRateLimit("project_id", "rate_limit_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/rate_limits/rate_limit_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":0,"max_audio_megabytes_per_1_minute":0,"max_images_per_1_minute":0,"max_requests_per_1_day":0,"max_requests_per_1_minute":0,"max_tokens_per_1_minute":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .RateLimits()
        .PrepareUpdateRateLimit("project_id", "rate_limit_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectRateLimit = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/rate_limits/rate_limit_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":0,"max_audio_megabytes_per_1_minute":0,"max_images_per_1_minute":0,"max_requests_per_1_day":0,"max_requests_per_1_minute":0,"max_tokens_per_1_minute":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectRateLimit =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":1,"id":"fixture","max_audio_megabytes_per_1_minute":1,"max_images_per_1_minute":1,"max_requests_per_1_day":1,"max_requests_per_1_minute":1,"max_tokens_per_1_minute":1,"model":"fixture","object":"project.rate_limit"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/rate_limits/rate_limit_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"batch_1_day_max_input_tokens":0,"max_audio_megabytes_per_1_minute":0,"max_images_per_1_minute":0,"max_requests_per_1_day":0,"max_requests_per_1_minute":0,"max_tokens_per_1_minute":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9D348489ED0C5A81() -> TestResult {
    let params: Indexed::GenBetaResponsesInputTokensCountRequest = serde_json::from_str(
        r#"{"conversation":"string","input":"string","instructions":"instructions","model":"model","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto","openai-beta":["responses_multi_agent=v1"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"input_tokens":1,"object":"response.input_tokens"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Responses()
        .InputTokens()
        .Count(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"model","conversation":"string","input":"string","instructions":"instructions","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .InputTokens()
        .PrepareCount(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaResponsesInputTokenCountResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"model","conversation":"string","input":"string","instructions":"instructions","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenBetaResponsesInputTokenCountResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"input_tokens":1,"object":"response.input_tokens"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/input_tokens",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(
            r#"{"model":"model","conversation":"string","input":"string","instructions":"instructions","parallel_tool_calls":true,"personality":"friendly","previous_response_id":"resp_123","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"deadline":"24h"}},"generate_summary":"auto","mode":"standard","summary":"auto"},"text":{"format":{"type":"text"},"verbosity":"low"},"tool_choice":"none","tools":[{"name":"name","parameters":{"foo":"bar"},"strict":true,"type":"function","allowed_callers":["direct"],"async":true,"defer_loading":true,"description":"description","output_schema":{"foo":"bar"}}],"truncation":"auto"}"#,
        )?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinary9F055C98940D07CF() -> TestResult {
    let params: Extra::GenLiveSessionsAcceptRequest =
        serde_json::from_str(r#"{"session":{"model":"gpt-live-1.2","type":"live"}}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Live()
        .Sessions()
        .Accept("session_id", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"session":{"model":"gpt-live-1.2","type":"live"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Live()
        .Sessions()
        .PrepareAccept("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"session":{"model":"gpt-live-1.2","type":"live"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/live/sessions/session_id/accept",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"session":{"model":"gpt-live-1.2","type":"live"}}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA04F7AD58B6D6CB1() -> TestResult {
    let notice =
        *openai::Deprecation::OperationDeprecation("client.beta.threads.runs.steps.retrieve")
            .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsRunsStepsRetrieveRequest = serde_json::from_str(
        r#"{"include":["step_details.tool_calls[*].file_search.results[*].content"]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Runs()
        .Steps()
        .Retrieve("thread_id", "run_id", "step_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().Runs().Steps().PrepareRetrieve(
        "thread_id",
        "run_id",
        "step_id",
        &params,
    )?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsRunsRunStep = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsRunsRunStep =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expired_at":1,"failed_at":1,"id":"fixture","last_error":{"code":"server_error","message":"fixture"},"metadata":{"fixture":"value"},"object":"thread.run.step","run_id":"fixture","status":"in_progress","step_details":{"fixture":true},"thread_id":"fixture","type":"message_creation","usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/threads/thread_id/runs/run_id/steps/step_id",
        serde_json::from_str(
            r#"[["include","step_details.tool_calls[*].file_search.results[*].content"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA185B0225E2E8E01() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalStorageListRequest = serde_json::from_str(
        r#"{"after":"after","limit":1,"order":"asc","project_id":"proj_123"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["project_id","proj_123"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalStorage()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalStorageConfiguration, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["project_id","proj_123"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationExternalStorageConfiguration, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"geography":"fixture","id":"fixture","object":"organization.external_storage","project_id":"fixture","provider":{"fixture":true},"status":"pending"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/external_storage",
        serde_json::from_str(
            r#"[["after","after"],["limit","1"],["order","asc"],["project_id","proj_123"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA20852C7EEE04498() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.update")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Assistants()
        .Update("assistant_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Assistants()
        .PrepareUpdate("assistant_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAssistant = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAssistant =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA3CFB8929B96E53E() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .List("session_id", "subagent_id", "turn_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Subagents()
        .Turns()
        .Items()
        .PrepareList("session_id", "subagent_id", "turn_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
async fn PinnedOrdinaryA5BE9B6858ECF2B0() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Update("eval_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareUpdate("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalUpdateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalUpdateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"metadata":{"foo":"string"},"name":"name"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryA99933F3CF19D2E5() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.runs.delete")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"object":"fixture","run_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Runs().Delete("eval_id", "run_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture","run_id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/eval_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().Runs().PrepareDelete("eval_id", "run_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalsRunDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture","run_id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/eval_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalsRunDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"object":"fixture","run_id":"fixture"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/evals/eval_id/runs/run_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryAC5707669501AA0C() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest =
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"name","scopes":["string"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .ApiKeys()
        .Create("project_id", "service_account_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"name","scopes":["string"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .ApiKeys()
        .PrepareCreate("project_id", "service_account_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"name","scopes":["string"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountsAPIKeyCreateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"expires_at":1,"id":"fixture","name":"fixture","object":"organization.project.service_account.api_key","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"value":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/service_accounts/service_account_id/api_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"expires_in_seconds":1,"name":"name","scopes":["string"],"spend_limit":{"currency":"USD","interval":"month","threshold_amount":1}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryADF6890FBAF1CABC() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Retrieve("x", "x")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareRetrieve("x", "x")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB0550A95F47F9CB9() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .Retrieve("proj_123")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .PrepareRetrieve("proj_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectTextWatermarking = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectTextWatermarking =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB2ADE555FE65D769() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsTextWatermarkingUpdateRequest =
        serde_json::from_str(r#"{"enabled_model_ids":["model-id"],"source":"project_override"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .Update("proj_123", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"enabled_model_ids":["model-id"],"source":"project_override"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .TextWatermarking()
        .PrepareUpdate("proj_123", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectTextWatermarking = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"enabled_model_ids":["model-id"],"source":"project_override"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectTextWatermarking =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"enabled_model_ids":["fixture"],"object":"project.text_watermarking","source":"organization_default"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/proj_123/text_watermarking",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"enabled_model_ids":["model-id"],"source":"project_override"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB5B588F26766AF2D() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCredentialsUpdateRequest = serde_json::from_str(
        r#"{"auth":{"type":"mcp_oauth","access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"type":"client_secret_basic","client_secret":"client_secret"}}},"metadata":{"environment":"staging"}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .Update("vault_id", "credential_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"type":"mcp_oauth","access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"type":"client_secret_basic","client_secret":"client_secret"}}},"metadata":{"environment":"staging"}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareUpdate("vault_id", "credential_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsVaultsCredential = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"type":"mcp_oauth","access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"type":"client_secret_basic","client_secret":"client_secret"}}},"metadata":{"environment":"staging"}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsVaultsCredential =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/vaults/vault_id/credentials/credential_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"auth":{"type":"mcp_oauth","access_token":"access_token","expires_at":"expires_at","refresh":{"refresh_token":"refresh_token","scope":"scope","token_endpoint_auth":{"type":"client_secret_basic","client_secret":"client_secret"}}},"metadata":{"environment":"staging"}}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryB7311C05771A878D() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsCreateRequest = serde_json::from_str(
        r#"{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThread = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThread =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"id":"fixture","metadata":{"fixture":"value"},"object":"thread","tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryBB122AF65DF44895() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Update("environment_template_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareUpdate("environment_template_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryBD9BD7B50E6DDF1D() -> TestResult {
    let params: Indexed::GenDecisionsCreateRequest = serde_json::from_str(
        r#"{"input":"string","model":"model","questions":[{"instructions":"string","type":"predicate"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Decisions().Create(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","input":"string","questions":[{"instructions":"string","type":"predicate"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Decisions().PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenDecision = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","input":"string","questions":[{"instructions":"string","type":"predicate"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenDecision =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"answers":[{"fixture":true}],"model":"fixture","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/decisions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"model","input":"string","questions":[{"instructions":"string","type":"predicate"}]}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC0DC86521D252FB9() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"agent.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Delete("agent_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"agent.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().PrepareDelete("agent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"agent.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"agent.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC1C26FDB6F27EE55() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsApiKeysRetrieveRequest =
        serde_json::from_str(r#"{"include_disabled":true}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .Retrieve("project_id", "api_key_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[["include_disabled","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ApiKeys()
        .PrepareRetrieve("project_id", "api_key_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectAPIKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[["include_disabled","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectAPIKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"deleted_at":1,"expires_at":1,"id":"fixture","last_used_at":1,"name":"fixture","object":"organization.project.api_key","owner":{"service_account":{"created_at":1,"id":"fixture","name":"fixture","role":"fixture"},"type":"user","user":{"created_at":1,"email":"fixture","id":"fixture","name":"fixture","role":"fixture"}},"owner_project_access":"active","redacted_value":"fixture","spend_limit":{"currency":"USD","enforcement":{"status":"inactive"},"interval":"month","threshold_amount":1},"status":"active"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/api_keys/api_key_id",
        serde_json::from_str(r#"[["include_disabled","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC388FC8F85D9EA20() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client.Admin().Organization().Groups().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroup, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationGroup, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC4F81C2EBD11F37F() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesUpdateRequest = serde_json::from_str(
        r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Update("environment_template_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareUpdate("environment_template_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplate =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"capability_directories":["fixture"],"created_at":1,"desktop":{"enabled":true},"files":[{"fixture":true}],"id":"fixture","name":"fixture","network":{"access":"enabled","allowed_domains":["fixture"]},"object":"agent.environment.template","packages":{"npm":["fixture"],"python":["fixture"],"system":["fixture"]},"plugins":[{"description":"fixture","name":"fixture","type":"inline"}],"skills":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"capability_directories":["string"],"desktop":{"enabled":true},"env":{"foo":"string"},"files":[{"file_id":"x","path":"x","type":"file_id"}],"name":"x","network":{"access":"restricted","allowed_domains":["example.com"],"blocked_domains":[]},"packages":{"npm":["string"],"python":["string"],"system":["string"]},"plugins":[{"description":"description","name":"x","source":{"data":"x","media_type":"application/zip","type":"base64"},"type":"inline"}],"setup_commands":[{"command":"command","cwd":"cwd"}],"skills":[{"skill_id":"x","type":"skill_reference","version":"version"}]}"#,
        )?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC5D1EB7C0D9EB9F1() -> TestResult {
    let params: Admin::GenAdminOrganizationHealthAlertRulesListRequest =
        serde_json::from_str(r#"{"enabled":true,"limit":1,"page":"page","type":"error_rate"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","page"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","page"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Admin::GenAdminOrganizationHealthHealthAlertRule, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/health/alert_rules",
        serde_json::from_str(
            r#"[["enabled","true"],["limit","1"],["page","page"],["type","error_rate"]]"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC688C5ABDE169A83() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .Retrieve("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Health()
        .AlertRules()
        .PrepareRetrieve("x", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationHealthHealthAlertRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"condition":{"fixture":true},"created_at":1,"enabled":true,"filters":{"models":["fixture"],"observability_tags":["fixture"],"project_ids":["fixture"],"service_tiers":["default"]},"id":"fixture","name":"fixture","notifications":{"email":{"addresses":["fixture"],"enabled":true,"org_owners":true,"project_owners":true},"webhook":{"enabled":true}},"object":"health.alert_rule","organization_id":"fixture","updated_at":1,"version":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/x/health/alert_rules/alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC7A135C78DE10242() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"email":"fixture","id":"fixture","is_service_account":true,"name":"fixture","picture":"fixture","user_type":"user"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .Retrieve("group_id", "user_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"email":"fixture","id":"fixture","is_service_account":true,"name":"fixture","picture":"fixture","user_type":"user"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .Users()
        .PrepareRetrieve("group_id", "user_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroupsUserRetrieveResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"email":"fixture","id":"fixture","is_service_account":true,"name":"fixture","picture":"fixture","user_type":"user"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationGroupsUserRetrieveResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"email":"fixture","id":"fixture","is_service_account":true,"name":"fixture","picture":"fixture","user_type":"user"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/groups/group_id/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryC97EBDCB95927E25() -> TestResult {
    let params: Extra::GenBetaAgentsAutomationsInvocationsListRequest =
        serde_json::from_str(r#"{"after":"after","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .List("automation_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Automations()
        .Invocations()
        .PrepareList("automation_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsAutomationsAutomationInvocation, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsAutomationsAutomationInvocation, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"automation_id":"fixture","created_at":1,"error":{"code":"fixture","message":"fixture"},"id":"fixture","object":"agent.automation.invocation","scheduled_at":1,"session_id":"fixture","skip_reason":"pending_delivery","source":{"fixture":true},"status":"queued"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/automations/automation_id/invocations",
        serde_json::from_str(r#"[["after","after"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCBC189FE92EA1331() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.create_and_run")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsCreateAndRunRequest = serde_json::from_str(
        r#"{"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"model":"gpt-4.1","parallel_tool_calls":true,"response_format":"auto","stream":false,"temperature":1,"thread":{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Beta().Threads().CreateAndRun(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":false,"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"response_format":"auto","temperature":1,"thread":{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Beta().Threads().PrepareCreateAndRun(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsRun = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":false,"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"response_format":"auto","temperature":1,"thread":{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsRun =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","cancelled_at":1,"completed_at":1,"created_at":1,"expires_at":1,"failed_at":1,"id":"fixture","incomplete_details":{"reason":"max_completion_tokens"},"instructions":"fixture","last_error":{"code":"server_error","message":"fixture"},"max_completion_tokens":1,"max_prompt_tokens":1,"metadata":{"fixture":"value"},"model":"fixture","object":"thread.run","parallel_tool_calls":true,"required_action":{"submit_tool_outputs":{"tool_calls":[{"fixture":true}]},"type":"submit_tool_outputs"},"response_format":{"fixture":true},"started_at":1,"status":"queued","temperature":0.5,"thread_id":"fixture","tool_choice":{"fixture":true},"tools":[{"fixture":true}],"top_p":0.5,"truncation_strategy":{"last_messages":1,"type":"auto"},"usage":{"completion_tokens":1,"prompt_tokens":1,"total_tokens":1}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/runs",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-4.1","stream":false,"assistant_id":"assistant_id","instructions":"instructions","max_completion_tokens":256,"max_prompt_tokens":256,"metadata":{"foo":"string"},"parallel_tool_calls":true,"response_format":"auto","temperature":1,"thread":{"messages":[{"content":"string","role":"user","attachments":[{"file_id":"file_id","tools":[{"type":"code_interpreter"}]}],"metadata":{"foo":"string"}}],"metadata":{"foo":"string"},"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"],"vector_stores":[{"chunking_strategy":{"type":"auto"},"file_ids":["string"],"metadata":{"foo":"string"}}]}}},"tool_choice":"none","tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1,"truncation_strategy":{"type":"auto","last_messages":1}}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCD26ED508099E1EA() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"organization.project.service_account.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .Delete("project_id", "service_account_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.service_account.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .ServiceAccounts()
        .PrepareDelete("project_id", "service_account_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountDeleteResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.service_account.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsServiceAccountDeleteResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"organization.project.service_account.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/organization/projects/project_id/service_accounts/service_account_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryCE67BB86DB1A7B9E() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.evals.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead."
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Indexed::GenEvalsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client.Evals().Update("eval_id", &params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client.Evals().PrepareUpdate("eval_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenEvalUpdateResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenEvalUpdateResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"data_source_config":{"fixture":true},"id":"fixture","metadata":{"fixture":"value"},"name":"fixture","object":"eval","testing_criteria":[{"fixture":true}]}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/evals/eval_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD09F2E2B83D6D043() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().Retrieve("agent_id").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Beta().Agents().PrepareRetrieve("agent_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgent = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgent =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"compaction":{"async":true},"created_at":1,"default_environment":{"fixture":true},"experimental":{"time_awareness":true},"id":"fixture","instructions":"fixture","metadata":{"fixture":"fixture"},"model":"fixture","multi_agent":{"enabled":true,"max_concurrent_subagents":1},"name":"fixture","object":"agent","reasoning":{"effort":"none","summary":"concise"},"service_tier":"auto","text":{"format":{"fixture":true},"verbosity":"low"},"tools":[{"fixture":true}],"updated_at":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/agent_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD29D428141A5502E() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageAudioSpeechesRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .AudioSpeeches(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareAudioSpeeches(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageAudioSpeechesResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageAudioSpeechesResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/audio_speeches",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD4CCD39B60473060() -> TestResult {
    let params: Extra::GenBetaAgentsEnvironmentsFilesCreateRequest =
        serde_json::from_str(r#"{"data":"data","path":"x","type":"inline"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .Create("environment_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"path":"x","type":"inline","data":"data"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareCreate("environment_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentFile = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"path":"x","type":"inline","data":"data"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentFile =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"environment_id":"fixture","object":"agent.environment.file","path":"fixture","size_bytes":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/agents/environments/environment_id/files",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"path":"x","type":"inline","data":"data"}"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD72D673BDC1C041D() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x","description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Create("x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x","description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareCreate("x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x","description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x","description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryD86B65B8C73909F6() -> TestResult {
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .Update("x", "x", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .WorkloadIdentityProviders()
        .FederationRules()
        .PrepareUpdate("x", "x", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRule =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"fixture":{"fixture":true}},"created_at":1,"description":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"organization.workload_identity_federation_rule","permissions":{"fixture":true},"project_id":"fixture","service_account_id":"fixture","updated_at":1,"workload_identity_provider_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/workload_identity_providers/x/federation_rules/x",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"description":"description","enabled":true,"name":"name","permissions":{"type":"service_account_default"}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDBEA9152E52D16F9() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.threads.messages.update")
        .expect("exact source notice");
    assert_eq!(
        notice.message,
        "The Assistants API is deprecated in favor of the Responses API"
    );
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaThreadsMessagesUpdateRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Threads()
        .Messages()
        .Update("thread_id", "message_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan =
        client
            .Beta()
            .Threads()
            .Messages()
            .PrepareUpdate("thread_id", "message_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaThreadsMessage = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaThreadsMessage =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"assistant_id":"fixture","attachments":[{"file_id":"fixture","tools":[{"fixture":true}]}],"completed_at":1,"content":[{"fixture":true}],"created_at":1,"id":"fixture","incomplete_at":1,"incomplete_details":{"reason":"content_filter"},"metadata":{"fixture":"value"},"object":"thread.message","role":"user","run_id":"fixture","status":"in_progress","thread_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/threads/thread_id/messages/message_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{}"#)?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDCEC8B5484BA9AE1() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"conversation.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Conversations().Delete("conv_123").await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"conversation.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Conversations().PrepareDelete("conv_123")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenConversationsConversationDeletedResource = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"conversation.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenConversationsConversationDeletedResource =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"deleted":true,"id":"fixture","object":"conversation.deleted"}"#)?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/conversations/conv_123",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDE9A22D647167E2F() -> TestResult {
    let params: Indexed::GenBetaResponsesDeleteRequest = serde_json::from_str(r#"{}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client
        .Beta()
        .Responses()
        .Delete("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareDelete("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryDFBEADB02C74DBFF() -> TestResult {
    let params: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsRequest =
        serde_json::from_str(r#"{"start_time":0}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Usage()
        .CodeInterpreterSessions(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Usage()
        .PrepareCodeInterpreterSessions(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationUsageCodeInterpreterSessionsResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"end_time":1,"object":"bucket","results":[{"fixture":true}],"start_time":1}],"has_more":true,"next_page":"fixture","object":"page"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/usage/code_interpreter_sessions",
        serde_json::from_str(r#"[["start_time","0"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE0F7CCB1FE0AD859() -> TestResult {
    let params: Admin::GenAdminOrganizationGroupsCreateRequest =
        serde_json::from_str(r#"{"name":"x"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Groups()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Groups()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationGroup = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationGroup =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"group_type":"group","id":"fixture","is_scim_managed":true,"name":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/groups",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"name":"x"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE2F2E2499B134A37() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"key_name":"key_name","name":"name","tenant_id":"tenant_id","type":"azure","vault_uri":"vault_uri"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"azure","key_name":"key_name","tenant_id":"tenant_id","vault_uri":"vault_uri"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"azure","key_name":"key_name","tenant_id":"tenant_id","vault_uri":"vault_uri"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"azure","key_name":"key_name","tenant_id":"tenant_id","vault_uri":"vault_uri"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE39009FBBD35242D() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest =
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?;
    let response = if false {
        ""
    } else {
        r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .Update("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .HostedToolPermissions()
        .PrepareUpdate("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationProjectsProjectHostedToolPermissions = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationProjectsProjectHostedToolPermissions =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/projects/project_id/hosted_tool_permissions",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"code_interpreter":{"enabled":true},"file_search":{"enabled":true},"image_generation":{"enabled":true},"mcp":{"enabled":true},"web_search":{"enabled":true}}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE4CD6D20C3088A0C() -> TestResult {
    let notice = *openai::Deprecation::OperationDeprecation("client.beta.assistants.update")
        .expect("exact source notice");
    assert_eq!(notice.message, "deprecated");
    let observed = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let captured = observed.clone();
    let config = openai::Config::New("fixture")?
        .WithDeprecationObserver(move |event| captured.lock().expect("observer lock").push(event));
    let params: Extra::GenBetaAssistantsUpdateRequest = serde_json::from_str(
        r#"{"description":"description","instructions":"instructions","metadata":{"foo":"string"},"model":"gpt-5","name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let value = client
        .Beta()
        .Assistants()
        .Update("assistant_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-5","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config.clone())?;
    let plan = client
        .Beta()
        .Assistants()
        .PrepareUpdate("assistant_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAssistant = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-5","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(config)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAssistant =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"created_at":1,"description":"fixture","id":"fixture","instructions":"fixture","metadata":{"fixture":"value"},"model":"fixture","name":"fixture","object":"assistant","response_format":{"fixture":true},"temperature":0.5,"tool_resources":{"code_interpreter":{"file_ids":["fixture"]},"file_search":{"vector_store_ids":["fixture"]}},"tools":[{"fixture":true}],"top_p":0.5}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/assistants/assistant_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"model":"gpt-5","description":"description","instructions":"instructions","metadata":{"foo":"string"},"name":"name","reasoning_effort":"none","response_format":"auto","temperature":1,"tool_resources":{"code_interpreter":{"file_ids":["string"]},"file_search":{"vector_store_ids":["string"]}},"tools":[{"type":"code_interpreter"}],"top_p":1}"#,
        )?,
        serde_json::from_str(r#""assistants=v2""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    assert_eq!(
        observed.lock().expect("observer lock").as_slice(),
        &[notice; 3]
    );
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE689289BCABD6B62() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"key_name":"key_name","name":"name","tenant_id":"tenant_id","type":"azure","vault_uri":"vault_uri","key_version":"key_version","purpose":"ekm"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"azure","purpose":"ekm","key_name":"key_name","tenant_id":"tenant_id","vault_uri":"vault_uri","key_version":"key_version"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"azure","purpose":"ekm","key_name":"key_name","tenant_id":"tenant_id","vault_uri":"vault_uri","key_version":"key_version"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"name":"name","type":"azure","purpose":"ekm","key_name":"key_name","tenant_id":"tenant_id","vault_uri":"vault_uri","key_version":"key_version"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryE78E6CE10B9E6879() -> TestResult {
    let response = if false {
        ""
    } else {
        r#"{"deleted":true,"id":"fixture","object":"agent.environment.template.deleted"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .Delete("environment_template_id")
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.environment.template.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Templates()
        .PrepareDelete("environment_template_id")?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.environment.template.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Extra::GenBetaAgentsEnvironmentsEnvironmentTemplateDeleted =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"deleted":true,"id":"fixture","object":"agent.environment.template.deleted"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "DELETE",
        "/v1/agents/environments/templates/environment_template_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEA5432B7192E0980() -> TestResult {
    let params: Indexed::GenBetaResponsesCancelRequest =
        serde_json::from_str(r#"{"openai-beta":["responses_multi_agent=v1"]}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Responses()
        .Cancel("resp_677efb5139a88190b512bc3fef8e535d", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Responses()
        .PrepareCancel("resp_677efb5139a88190b512bc3fef8e535d", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Indexed::GenBetaBetaResponse = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Indexed::GenBetaBetaResponse =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"access_programs":{"cyber":"standard"},"background":true,"completed_at":0.5,"conversation":{"id":"fixture"},"created_at":0.5,"error":{"code":"server_error","message":"fixture","misalignment":{"detailed_explanation":"fixture","error_type":"fixture","review_target":"fixture","steer":{"fixture":true}},"param":"fixture","type":"fixture"},"id":"fixture","image":{"context_compression":"enabled"},"incomplete_details":{"reason":"max_output_tokens"},"input_transformations":[{"action":"removed","id":"fixture","reason":"organization_mismatch","type":"reasoning"}],"instructions":"fixture","max_output_tokens":1,"max_tool_calls":1,"metadata":{"fixture":"fixture"},"model":"fixture","moderation":{"input":{"fixture":true},"output":{"fixture":true}},"object":"response","output":[{"fixture":true}],"parallel_tool_calls":true,"previous_response_id":"fixture","prompt":{"id":"fixture","variables":{"fixture":{"fixture":true}},"version":"fixture"},"prompt_cache_diagnostics":{"fixture":true},"prompt_cache_key":"fixture","prompt_cache_options":{"comparison_response_id":"fixture","mode":"implicit","ttl":"30m"},"prompt_cache_retention":"in_memory","reasoning":{"context":"auto","effort":"none","experimental":{"persistent":{"fixture":true}},"generate_summary":"auto","mode":"fixture","summary":"auto"},"safety_identifier":"fixture","service_tier":"auto","status":"completed","temperature":0.5,"text":{"format":{"fixture":true},"verbosity":"low"},"tool_choice":{"fixture":true},"tool_usage":{"image_gen":{"cached_tokens":1,"cached_tokens_details":{"fixture":true},"input_tokens":1,"input_tokens_details":{"fixture":true},"output_tokens":1,"output_tokens_details":{"fixture":true},"total_tokens":1},"web_search":{"num_requests":1}},"tools":[{"fixture":true}],"top_logprobs":1,"top_p":0.5,"truncation":"auto","usage":{"input_tokens":1,"input_tokens_details":{"cache_write_tokens":1,"cache_write_tokens_details":{"fixture":true},"cached_tokens":1},"output_tokens":1,"output_tokens_details":{"reasoning_tokens":1},"total_tokens":1},"user":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/responses/resp_677efb5139a88190b512bc3fef8e535d/cancel",
        serde_json::from_str(r#"[["beta","true"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""responses_multi_agent=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEB268AEF91A88E31() -> TestResult {
    let params: Admin::GenAdminOrganizationExternalKeysCreateRequest = serde_json::from_str(
        r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws","purpose":"ekm"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .Create(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws","purpose":"ekm"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .ExternalKeys()
        .PrepareCreate(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationExternalKey = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws","purpose":"ekm"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationExternalKey =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"api_project_ids":["fixture"],"audience":"fixture","created_at":1,"external_id":"fixture","id":"fixture","key_name":"fixture","key_ocid":"fixture","key_version":"fixture","key_version_ocid":"fixture","kms_arn":"fixture","kms_key_location":"fixture","kms_key_name":"fixture","kms_key_ring_name":"fixture","kms_key_version":"fixture","kms_project_id":"fixture","name":"fixture","object":"fixture","purpose":"ekm","region":"fixture","role_arn":"fixture","tenant_id":"fixture","type":"fixture","vault_ocid":"fixture","vault_uri":"fixture","workload_identity_pool_id":"fixture","workload_identity_project_number":"fixture","workload_identity_provider_id":"fixture","workspace_id":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/external_keys",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"external_id":"external_id","kms_arn":"kms_arn","name":"name","role_arn":"arn:aws:iam::123456789012:role/example-role","type":"aws","purpose":"ekm"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEC5E3D3A0004B150() -> TestResult {
    let params: Extra::GenBetaAgentsVaultsCredentialsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .List("vault_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Vaults()
        .Credentials()
        .PrepareList("vault_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Extra::GenBetaAgentsVaultsCredential, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Extra::GenBetaAgentsVaultsCredential, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"auth":{"fixture":true},"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture","object":"vault.credential","updated_at":1,"vault_id":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/vaults/vault_id/credentials",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEF2E6EC69D776461() -> TestResult {
    let params: Extra::GenRealtimeCallsReferRequest =
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?;
    let response = if true { "" } else { r#"null"# };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    client.Realtime().Calls().Refer("call_id", &params).await?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client.Realtime().Calls().PrepareRefer("call_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    raw.Parse::<()>()?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    serde_json::from_slice::<()>(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(serde_json::to_value(())?, serde_json::from_str(r#"null"#)?)?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/realtime/calls/call_id/refer",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?,
        serde_json::from_str(r#"null"#)?,
        ("*/*", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryEFBDB05563FFDE17() -> TestResult {
    let params: Admin::GenAdminOrganizationProjectsCertificatesListRequest =
        serde_json::from_str(r#"{"after":"after","limit":0,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .List("project_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/certificates",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Projects()
        .Certificates()
        .PrepareList("project_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsCertificateListResponse, true> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/certificates",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationProjectsCertificateListResponse, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"active":true,"certificate_details":{"expires_at":1,"valid_at":1},"created_at":1,"id":"fixture","name":"fixture","object":"organization.project.certificate"}],"has_more":false,"last_id":"fixture-cursor","object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/projects/project_id/certificates",
        serde_json::from_str(r#"[["after","after"],["limit","0"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF1EE73AB12090C3E() -> TestResult {
    let params: Admin::GenAdminOrganizationUsersUpdateRequest = serde_json::from_str(
        r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Users()
        .Update("user_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Users()
        .PrepareUpdate("user_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationUser = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationUser =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"added_at":1,"api_key_last_used_at":1,"created":1,"developer_persona":"fixture","email":"fixture","id":"fixture","is_default":true,"is_scale_tier_authorized_purchaser":true,"is_scim_managed":true,"is_service_account":true,"name":"fixture","object":"organization.user","projects":{"data":[{"fixture":true}],"object":"list"},"role":"fixture","technical_level":"fixture","user":{"banned":true,"banned_at":1,"email":"fixture","enabled":true,"id":"fixture","name":"fixture","object":"user","picture":"fixture"}}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/users/user_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"developer_persona":"developer_persona","role":"role","role_id":"role_id","technical_level":"technical_level"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF57ED5783D2E717C() -> TestResult {
    let params: Admin::GenAdminOrganizationWebhooksListRequest =
        serde_json::from_str(r#"{"after":"whe_123","limit":1,"order":"asc"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Webhooks()
        .List(&params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[["after","whe_123"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Webhooks()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationWebhookEndpoint, false> =
        raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[["after","whe_123"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Admin::GenAdminOrganizationOrganizationWebhookEndpoint, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"event_types":["fixture"],"id":"fixture","name":"fixture","object":"webhook_endpoint","signing_secret_hint":"fixture","updated_at":1,"url":"fixture"}],"has_more":false,"object":"list"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/organization/webhook_endpoints",
        serde_json::from_str(r#"[["after","whe_123"],["limit","1"],["order","asc"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryF9E0DD8C2DB496D8() -> TestResult {
    let params: Extra::GenBetaAgentsHistoryStoresListRequest =
        serde_json::from_str(r#"{"limit":1,"page":"page"}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client.Beta().Agents().HistoryStores().List(&params).await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .HistoryStores()
        .PrepareList(&params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsHistoryStore, true> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedNextPage<Extra::GenBetaAgentsHistoryStore, true> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"data":[{"created_at":1,"id":"fixture","metadata":{"fixture":"fixture"},"name":"fixture"}],"has_more":false,"next":"fixture-token"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "GET",
        "/v1/agents/history_stores",
        serde_json::from_str(r#"[["limit","1"],["page","page"]]"#)?,
        serde_json::from_str(r#"null"#)?,
        serde_json::from_str(r#""agents=v1""#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFBA475B781366043() -> TestResult {
    let params: Admin::GenAdminOrganizationRolesUpdateRequest = serde_json::from_str(
        r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .Roles()
        .Update("role_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .Roles()
        .PrepareUpdate("role_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationRole = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationRole =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"description":"fixture","id":"fixture","name":"fixture","object":"role","permissions":["fixture"],"predefined_role":true,"resource_type":"fixture"}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/roles/role_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"description":"description","permissions":["string"],"role_name":"role_name"}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
#[tokio::test]
async fn PinnedOrdinaryFD3ABDA0DB74EC63() -> TestResult {
    let params: Extra::GenBetaAgentsSessionsItemsListRequest = serde_json::from_str(r#"{}"#)?;
    let response = if false {
        ""
    } else {
        r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let value = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .List("session_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let plan = client
        .Beta()
        .Agents()
        .Sessions()
        .Items()
        .PrepareList("session_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: IndexedPage<Value, false> = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
    let client = mock.ClientWith(openai::Config::New("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: IndexedPage<Value, false> =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(r#"{"data":[{"fixture":true}],"has_more":false,"object":"list"}"#)?,
    )?;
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
async fn PinnedOrdinaryFF127654643F7C37() -> TestResult {
    let params: Admin::GenAdminOrganizationSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
    )?;
    let response = if false {
        ""
    } else {
        r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#
    };
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let value = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .Update("alert_id", &params)
        .await?;
    CheckDecoded(
        serde_json::to_value(value)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let plan = client
        .Admin()
        .Organization()
        .SpendAlerts()
        .PrepareUpdate("alert_id", &params)?;
    let raw = plan.SendRaw(&client).await?;
    assert_eq!(raw.Body(), response.as_bytes());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendAlert = raw.Parse()?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    let mock = Mock::New(response)?;
    let client = mock.ClientWith(openai::Config::AdminOnly("fixture")?)?;
    let mut body = plan.OpenRaw(&client).await?;
    assert!(!body.IsClosed());
    let mut bytes = vec![];
    while let Some(part) = body.Next().await? {
        bytes.extend(part);
    }
    assert_eq!(bytes, response.as_bytes());
    assert!(body.IsClosed());
    let decoded: Admin::GenAdminOrganizationOrganizationSpendAlert =
        serde_json::from_slice(if bytes.is_empty() { b"null" } else { &bytes })?;
    CheckDecoded(
        serde_json::to_value(decoded)?,
        serde_json::from_str(
            r#"{"currency":"USD","id":"fixture","interval":"month","notification_channel":{"recipients":["fixture"],"subject_prefix":"fixture","type":"email"},"object":"organization.spend_alert","threshold_amount":1}"#,
        )?,
    )?;
    CheckPinnedWire(
        mock.Finish()?,
        "POST",
        "/v1/organization/spend_alerts/alert_id",
        serde_json::from_str(r#"[]"#)?,
        serde_json::from_str(
            r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email","subject_prefix":"subject_prefix"},"threshold_amount":0}"#,
        )?,
        serde_json::from_str(r#"null"#)?,
        ("application/json", serde_json::from_str(r#"null"#)?),
    )?;
    Ok(())
}
