// Source-literal predispatch negative cases. No provider network.
use openai::AdminResources as Admin;
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::{Client, Config, Error};
type TestResult = Result<(), Box<dyn std::error::Error>>;
#[tokio::test]
async fn PinnedEmptyPath028C7F791F12D398() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareRetrieve("", "note_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Retrieve("", "note_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath028F7F3A480D1CAB() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareRetrieve("", "artifact_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().Retrieve("", "artifact_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath032E8AD69ED052F3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesCreateRequest =
        serde_json::from_str(
            r#"{"condition":{"threshold":0,"type":"error_rate","window_seconds":300},"name":"x"}"#,
        )?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath047C5C3187868631() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Safety().Cases().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `id` but received ''")
    );
    assert!(
        matches!(client.Safety().Cases().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath05835FB42C46A3BF() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().PrepareRetrieve("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Retrieve("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath05C919DA799A75BD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().PrepareRetrieve("automation_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `invocation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().Retrieve("automation_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `invocation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath064C3F62D4CCF628() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareCreate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Create("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath067B90EC3B6CDAFE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Items().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Items().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0781FAFA82267B92() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().PrepareRetrieve("session_id", "", "evaluation_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `outcome_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().Retrieve("session_id", "", "evaluation_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `outcome_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath08634C8EA50DDB14() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0B8CB8157D2F7ED6() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenWebhooksUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Webhooks().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Webhooks().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0BD05CD6CE421A70() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresNotesUpdateRequest =
        serde_json::from_str(r#"{"content":"content","expected_revision":0}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareUpdate("", "note_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Update("", "note_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0BDDD85D85C02E14() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareRetrieve("x", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_federation_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Retrieve("x", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_federation_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0C8173A33D56C64C() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Items().PrepareList("session_id", "subagent_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Items().List("session_id", "subagent_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0CC9B5FC09E992E7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0E59FA5EF3D30A32() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenLiveSessionsAcceptRequest =
        serde_json::from_str(r#"{"session":{"model":"gpt-live-1.2","type":"live"}}"#)?;
    assert!(
        matches!(client.Live().Sessions().PrepareAccept("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().Accept("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath0E961B55EFF8B2BF() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareRetrieve("", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Retrieve("", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath12F29F4C2D906051() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareUpdate("x", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Update("x", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1325DE462474E45C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath137811A5224542BC() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsTurnsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath16C96DB0D07FF601() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRolesCreateRequest =
        serde_json::from_str(r#"{"permissions":["string"],"role_name":"role_name"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath16EBCD1D9D79D09D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().PrepareRetrieve("session_id", "subagent_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Retrieve("session_id", "subagent_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath18ABB078D3C62BAC() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareUpdate("", "service_account_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Update("", "service_account_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath18FEB1326DA7406E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareDelete("", "user_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Delete("", "user_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1918FE9389B3A2FD() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().ExternalKeys().PrepareValidate(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().ExternalKeys().Validate("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1B636C1488E2FE77() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1C440C5979F75A42() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationCertificatesRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Certificates().PrepareRetrieve("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `certificate_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Certificates().Retrieve("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `certificate_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1D3F7C2676D8F056() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsApiKeysRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareRetrieve("", "api_key_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().Retrieve("", "api_key_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1E31868F43F8EB2D() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceTierSettings().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceTierSettings().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1E363E70D59672EC() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWebhooksRotateSecretRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Webhooks().PrepareRotateSecret("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Webhooks().RotateSecret("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath1F55C4AFD3AFC5D9() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().HostedToolPermissions().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().HostedToolPermissions().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath20411A85E19D1A91() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Safety().Alerts().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `id` but received ''")
    );
    assert!(
        matches!(client.Safety().Alerts().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath20E6A40FE840519B() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareUpdate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Update("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath23511933C0C7EF72() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().PrepareDelete("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Delete("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath236EE66F2E082EDC() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsCreateRequest =
        serde_json::from_str(r#"{"name":"name"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath23A837BD3F577ACD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsOutcomeEvaluationsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().PrepareList("session_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `outcome_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().List("session_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `outcome_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath24EA4B33ADFC15AA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ModelPermissions().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ModelPermissions().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath25299673FD1FF47B() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsCertificatesDeactivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Certificates().PrepareDeactivate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Certificates().Deactivate("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2795F94F3EAFC3FE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().PrepareRetrieve("session_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().Retrieve("session_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2986709B093AF2DE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Items().PrepareList("session_id", "", "turn_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Items().List("session_id", "", "turn_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath298F4B94FEB47E1D() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().ApiKeys().PrepareCreate("", "service_account_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().ApiKeys().Create("", "service_account_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2A3277E95F1DA319() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresNotesDeleteRequest =
        serde_json::from_str(r#"{"expected_revision":0}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareDelete("", "note_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Delete("", "note_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2A33F9C11346A251() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenRealtimeCallsAcceptRequest =
        serde_json::from_str(r#"{"type":"realtime"}"#)?;
    assert!(
        matches!(client.Realtime().Calls().PrepareAccept("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    assert!(
        matches!(client.Realtime().Calls().Accept("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2A589D168DAA4A73() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Webhooks().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Webhooks().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2BAB8AECF123A440() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Items().PrepareList("", "subagent_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Items().List("", "subagent_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2BFBC0C9076AEF75() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenConversationsItemsCreateRequest =
        serde_json::from_str(r#"{"items":[{"content":"string","role":"user","type":"message"}]}"#)?;
    assert!(
        matches!(client.Conversations().Items().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Items().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2E7DADF9E12419DA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsDataRetentionUpdateRequest =
        serde_json::from_str(r#"{"retention_type":"organization_default"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().DataRetention().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().DataRetention().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath2F68C87CE9AA57B1() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().SpendAlerts().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().SpendAlerts().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath31D77E7625899EAB() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWebhooksUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Webhooks().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Webhooks().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath32D85950D4CB9FDF() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Webhooks().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Webhooks().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath33CC38463F6B221A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    assert!(
        matches!(client.Admin().Organization().SpendAlerts().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().SpendAlerts().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath34F20CAF0A5E53A8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Conversations().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath3522E2E0953988FD() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareRetrieve("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Retrieve("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath3689414B8539E16C() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsEnvironmentsTemplatesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Environments().Templates().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_template_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Templates().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_template_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath36A38D014D3346A8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Chatkit().Threads().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Chatkit().Threads().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath3700BA6CD5C79B11() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRolesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareUpdate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Update("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath37D32413532DAA2A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Health().AlertRules().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Health().AlertRules().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath37FCC1C2A4C2A041() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendLimit().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendLimit().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath38660D7EA4A5DA72() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenSkillsVersionsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Skills().Versions().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath398145439918F10F() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().Alerts().PrepareRetrieve("x", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().Alerts().Retrieve("x", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath399FCC7C1018F4C9() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Users().PrepareRetrieve("group_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Users().Retrieve("group_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath39DC90FF82E1F97E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareDelete("x", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Delete("x", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath3EFAD579757CCA63() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsCreateRequest =
        serde_json::from_str(r#"{"group_id":"group_id","role":"role"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath413A9038DCC541BB() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationGroupsRolesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath419420FFA9786D99() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareRetrieve("", "user_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Retrieve("", "user_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath41B59B0FA020E538() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath42692FF04F2A7A07() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsVaultsCredentialsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath431C20461DB978E3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsModelPermissionsUpdateRequest =
        serde_json::from_str(r#"{"mode":"allow_list","model_ids":["string"]}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ModelPermissions().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ModelPermissions().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath443D13E1620A09DB() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationCertificatesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Certificates().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `certificate_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Certificates().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `certificate_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath447D57290E03AFE6() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().SpendAlerts().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().SpendAlerts().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath448F50779A2D45C0() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareRetrieve("project_id", "", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Retrieve("project_id", "", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath450B1689D61EA3B4() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareUpdate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Update("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath456759351F1DB483() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `agent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `agent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath46040BF61A26766A() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenSkillsUpdateRequest =
        serde_json::from_str(r#"{"default_version":"default_version"}"#)?;
    assert!(
        matches!(client.Skills().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath461D4B582A9C2CAF() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Environments().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath46715AD4A27220B1() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath46BF06428C3FAFA3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareDelete("", "alert_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Delete("", "alert_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath4765FFE6E1A42BBA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath4798725D0716A127() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().ExternalStorage().PrepareValidate(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_storage_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().ExternalStorage().Validate("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_storage_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath481A393AD7F741FA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareRetrieve("project_id", "group_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Retrieve("project_id", "group_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath49AD137F4C9C83D0() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsCreateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath4C40B726CCA002DD() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Health().Alerts().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Health().Alerts().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath4D1E35B8FB785F0A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().PrepareDelete("", "group_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Delete("", "group_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath4E746FD49DCEE7E2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Versions().PrepareDelete("", "version"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Delete("", "version").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath4F4CB77D7951F868() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareRetrieve("", "x"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Retrieve("", "x").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath503999AA8798F732() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsTextWatermarkingUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().TextWatermarking().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().TextWatermarking().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath50B45B419B987A6E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesCreateRequest =
        serde_json::from_str(
            r#"{"attribute_matchers":{"foo":"string"},"project_id":"x","service_account_id":"x"}"#,
        )?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5231F82A9AA62C9A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareDelete("project_id", "user_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Delete("project_id", "user_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath52572F457AC43F9C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRolesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareUpdate("", "role_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Update("", "role_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath53D70EAB87223F8D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Conversations().Items().PrepareDelete("conv_123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `item_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Items().Delete("conv_123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `item_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath545EC2D915A22212() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsApiKeysListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath568B0AB3D7003F0C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceAccountsApiKeysCreateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().ApiKeys().PrepareCreate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().ApiKeys().Create("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5857A46A3C3FD622() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationUsersUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Users().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath586354136BE563E8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath59305A032C10F478() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareDelete("x", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_federation_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Delete("x", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_federation_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath593FAD68DBB79D06() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareUpdate("x", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_federation_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Update("x", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_federation_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5A4DD85C442D3E63() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareRetrieve("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Retrieve("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5B1ED00FF74D315A() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsArtifactsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5B66B825306E661A() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareDelete("session_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().Delete("session_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5BDB8970814CAFE1() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().PrepareCreate(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().Create("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5E9498DAD6498A09() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5F1701125A7195C9() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5F55E44D2F2137BC() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().PrepareArchive(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Archive("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath5F635D4AB1B29D89() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().PrepareRetrieve("", "subagent_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Retrieve("", "subagent_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath60329FE7ABDC4F5F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Environments().Templates().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_template_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Templates().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_template_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath60C374676C834CBE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsVaultsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath60D51298BC1B6A90() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Users().Roles().PrepareRetrieve("user_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Roles().Retrieve("user_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath62A51D4B11C0B19E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath6427AA17728324A6() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().Alerts().PrepareRetrieve("", "alert_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().Alerts().Retrieve("", "alert_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath648A8C8F7385B4A0() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenBetaResponsesInputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Responses().InputItems().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Responses().InputItems().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath666B7CC7797F0E03() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareDelete("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Delete("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath675E695B1A19737C() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Conversations().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath67D3CCC0E78692E8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().PrepareRetrieve("", "subagent_id", "turn_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Retrieve("", "subagent_id", "turn_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath686D599B8F1A3536() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath68E3412A69FA897F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenBetaResponsesCancelRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Responses().PrepareCancel("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Responses().Cancel("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath6FFE161CDC5E3D2A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().RateLimits().PrepareUpdateRateLimit("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `rate_limit_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().RateLimits().UpdateRateLimit("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `rate_limit_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath708B876E4E3020D5() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().ExternalKeys().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().ExternalKeys().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath70A56B3E6DC6240E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `agent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `agent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath711BFD56FD53B0D0() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsCertificatesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Certificates().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Certificates().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7160C237A006E711() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareDelete("", "api_key_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().Delete("", "api_key_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7287B7C0E869E6F5() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Users().Roles().PrepareRetrieve("", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Roles().Retrieve("", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath72996017922EB46F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Conversations().Items().PrepareDelete("", "msg_abc"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Items().Delete("", "msg_abc").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath742AC93EB0AAA515() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenConversationsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
    assert!(
        matches!(client.Conversations().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath75A32CAAE95B6B77() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().TextWatermarking().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().TextWatermarking().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7677DF2ADBA9A9C5() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersCreateRequest =
        serde_json::from_str(r#"{"role":"role"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath773B318FA81DBB4B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().PrepareList("session_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().List("session_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath77B54B4169286CEC() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Versions().PrepareRetrieve("", "version"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Retrieve("", "version").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath77DFD14E63BF44A8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().PrepareRetrieve("session_id", "", "turn_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Retrieve("session_id", "", "turn_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7881711E3324D113() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsVaultsCredentialsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareUpdate("", "credential_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Update("", "credential_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7A6DF744ADBD124E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenRealtimeCallsReferRequest =
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?;
    assert!(
        matches!(client.Realtime().Calls().PrepareRefer("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    assert!(
        matches!(client.Realtime().Calls().Refer("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7B0A01E1FD97E636() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsEnvironmentsFilesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Environments().Files().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Files().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7B949E7CB3EBFAAF() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareRetrieve("", "user_id", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Retrieve("", "user_id", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7BAC339052A33A6C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7D4C1DE45AEB6C03() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareRetrieve("", "service_account_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Retrieve("", "service_account_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7E2ED8DDDC077128() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().ExternalStorage().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_storage_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().ExternalStorage().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_storage_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath7F9F23E2510B9E03() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().PreparePause(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Pause("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath824FA6FFA15F57B2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenLiveSessionsForkRequest =
        serde_json::from_str(r#"{"transport":{"sdp":"x","type":"webrtc"}}"#)?;
    assert!(
        matches!(client.Live().Sessions().PrepareFork("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().Fork("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath82CC52AEACFA1658() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath83120BFF95A6C00F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Environments().Templates().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_template_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Templates().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_template_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath83AF2939914C1B75() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Users().Roles().PrepareDelete("", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Roles().Delete("", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath83C8991DC974FBE5() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Roles().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Roles().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath863D44D81724D670() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareRetrieve("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Retrieve("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath868AC3B90E1C1C0A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationRolesUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Roles().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Roles().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8866F517EB88DEEF() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareDelete("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Delete("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath88B9E37C1BF31371() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"health.alert.triggered"}"#)?;
    assert!(
        matches!(client.Webhooks().PrepareTest("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Webhooks().Test("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8A7E4EE4672DA63E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Users().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8AF793BBF7D93CC2() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8C60F79877019AC5() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().PrepareRetrieve("", "outcome_id", "evaluation_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().Retrieve("", "outcome_id", "evaluation_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8C8BD3BA7C0BF253() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareRetrieve("session_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().Retrieve("session_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `artifact_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8CDDE2A90BC10DD4() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsApiKeysUpdateRequest =
        serde_json::from_str(r#"{"scopes":["api.all.read"]}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareUpdate("", "api_key_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().Update("", "api_key_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath8E224AA7FFB12CC7() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().ExternalStorage().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_storage_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().ExternalStorage().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_storage_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath91D6553EEFAB98C4() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenWebhooksRotateSecretRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Webhooks().PrepareRotateSecret("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Webhooks().RotateSecret("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath92ECD75A2420BCFD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath936A49EA451289AB() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Versions().PrepareRetrieve("skill_123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Retrieve("skill_123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath93E16B6963CB96AE() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareList("", "group_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().List("", "group_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9524722ED8B524DA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().PrepareRetrieve("", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().Retrieve("", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath95D39B3B5F9E0A6A() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresNotesUpdateRequest =
        serde_json::from_str(r#"{"content":"content","expected_revision":0}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareUpdate("store_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `note_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Update("store_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `note_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9617DBCB1535B8EA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Items().PrepareList("", "subagent_id", "turn_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().Items().List("", "subagent_id", "turn_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath976A77F225456006() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareDelete("project_id", "", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Delete("project_id", "", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath97A861213C09D4C6() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareDelete("project_id", "", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Delete("project_id", "", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath97D974F983326613() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().PrepareRetrieve("", "turn_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().Retrieve("", "turn_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath97E4DF75C04EAD39() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsTurnsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().PrepareList("", "subagent_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Turns().List("", "subagent_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath98D3D5D6EA007031() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().PrepareDelete("group_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().Delete("group_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath99B254F56AC7BB20() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9AE3F9718FD471B2() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareCreate("", "user_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Create("", "user_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9B2B9DCFB7F427CF() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().PrepareRetrieve("", "group_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Retrieve("", "group_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9B7E5F7AD8B13BAA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9D8C34FF8D8FA78C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Users().PrepareRetrieve("", "user_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Users().Retrieve("", "user_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9F82C4C3409B5DA7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    assert!(
        matches!(client.Skills().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `skill_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPath9FC2ED3C47F2640F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenLiveSessionsRejectRequest =
        serde_json::from_str(r#"{"status_code":486}"#)?;
    assert!(
        matches!(client.Live().Sessions().PrepareReject("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().Reject("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA138DA812041A2EE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsVaultsCredentialsCreateRequest = serde_json::from_str(
        r#"{"auth":{"access_token":"access_token","mcp_server_url":"mcp_server_url","type":"mcp_oauth"},"name":"x"}"#,
    )?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA139D99B822B85A3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareDelete("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Delete("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA3F81A510E69DB19() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().ExternalKeys().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().ExternalKeys().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `external_key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA459813462BDD9EA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().PrepareRetrieve("group_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().Retrieve("group_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA465D4F554A123F6() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().HistoryStores().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().HistoryStores().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA4ED89BE146CBA4E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsAutomationsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Automations().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA60FC1AD0E8253D0() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Chatkit().Threads().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Chatkit().Threads().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA72162B00B2642E8() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresNotesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathA94087E295EDC200() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Certificates().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `certificate_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Certificates().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `certificate_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAA4D96ABE82C6E1E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsOutcomeEvaluationsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().PrepareList("", "outcome_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().List("", "outcome_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAA9E2A66665126E0() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareDelete("", "x"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Delete("", "x").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAB833F79B7A7BC14() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaChatkitThreadsListItemsRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Chatkit().Threads().PrepareListItems("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Chatkit().Threads().ListItems("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAC5A7BF118479D14() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationGroupsUsersListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Users().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Users().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAC90C79F3701F027() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Webhooks().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Webhooks().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathACAEE76FD8CBBB7B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAD4A6AE263D21596() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareDelete("vault_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `credential_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Delete("vault_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `credential_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAD9AC346F876A420() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenConversationsItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Conversations().Items().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Items().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathAE815313D10883F2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsSubagentsItemsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Items().PrepareList("session_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Items().List("session_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB16BE96801968EEE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().PrepareRetrieve("session_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Subagents().Retrieve("session_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `subagent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB182CFB3A6B57498() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRateLimitsUpdateRateLimitRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().RateLimits().PrepareUpdateRateLimit("", "rate_limit_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().RateLimits().UpdateRateLimit("", "rate_limit_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB236542E666E4BC4() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWebhooksTestRequest =
        serde_json::from_str(r#"{"event_type":"safety.warning_issued"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Webhooks().PrepareTest("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Webhooks().Test("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB54A3D7C1B467DD3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB641463E39568A83() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsTurnsItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().Items().PrepareList("", "turn_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().Items().List("", "turn_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB64DBF35C110338E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenConversationsItemsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Conversations().Items().PrepareRetrieve("", "msg_abc", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Items().Retrieve("", "msg_abc", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `conversation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB6587ECBC57C845A() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareUpdate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Update("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB686AD09155987B8() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareDelete("", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Delete("", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB68E262198E5989B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsHistoryStoresUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().HistoryStores().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().HistoryStores().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB72CA40A11318225() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Users().Roles().PrepareDelete("user_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Roles().Delete("user_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB819C41B8659ADEF() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().Files().PrepareDelete("container_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Delete("container_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB886435F4A43B7ED() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationGroupsUpdateRequest =
        serde_json::from_str(r#"{"name":"x"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Groups().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB8C247621E45747D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareRetrieve("store_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `note_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Retrieve("store_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `note_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB8DF0EAC985A1260() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsRateLimitsListRateLimitsRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().RateLimits().PrepareListRateLimits("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().RateLimits().ListRateLimits("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB93108A0A6C37CBD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().Files().PrepareRetrieve("container_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Retrieve("container_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB9937AFAC5495A9C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ModelPermissions().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ModelPermissions().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathB9F59E1735A748F3() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().PrepareRetrieve("session_id", "outcome_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `evaluation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().OutcomeEvaluations().Retrieve("session_id", "outcome_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `evaluation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathBA03D6A52BDF3646() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenLiveSessionsReferRequest =
        serde_json::from_str(r#"{"target_uri":"tel:+14155550123"}"#)?;
    assert!(
        matches!(client.Live().Sessions().PrepareRefer("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().Refer("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathBA849DF0F408DBC8() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathBCE62B07817B4932() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsApiKeysUpdateRequest =
        serde_json::from_str(r#"{"scopes":["api.all.read"]}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareUpdate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `api_key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().Update("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `api_key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathBDA067A9F5650FC9() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareRetrieve("", "credential_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Retrieve("", "credential_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathBE90B45433A585DB() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `agent_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `agent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC0C29D353E68620F() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHostedToolPermissionsUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().HostedToolPermissions().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().HostedToolPermissions().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC0DB0408FAB50150() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareRetrieve("", "alert_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Retrieve("", "alert_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC1573F58FCE88BFD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsTracesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Traces().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Traces().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC18D693E2F0EFC7E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareDelete("project_id", "group_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Delete("project_id", "group_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC1D98E6E5AF71DBA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresNotesCreateRequest =
        serde_json::from_str(r#"{"content":"content","path":"path"}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC24CC1E34B60A4D5() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenBetaResponsesRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Responses().PrepareRetrieve("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Responses().Retrieve("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC25201CD20B67447() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().PrepareRetrieve("", "invocation_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().Retrieve("", "invocation_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC2552E8B359D9951() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().Files().PrepareRetrieve("", "file_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Retrieve("", "file_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC4403AAA5BA30C7F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().Files().PrepareDelete("", "file_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().Delete("", "file_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC4574540A74A1ABB() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsServiceTierSettingsUpdateRequest =
        serde_json::from_str(r#"{"default":"standard"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceTierSettings().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceTierSettings().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC5E9DF72C2191E60() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationWorkloadIdentityProvidersFederationRulesUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().PrepareUpdate("", "x", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().WorkloadIdentityProviders().FederationRules().Update("", "x", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `workload_identity_provider_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC6EAD11E3117ADB3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Invites().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `invite_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Invites().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `invite_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC911AA7F2AB899EA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().PrepareDelete("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Roles().Delete("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathC9F318C9124CE59D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Live().Sessions().PrepareHangup(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Live().Sessions().Hangup("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCA2A39CE89C7D06E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendLimit().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendLimit().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCB0FF288A3999F16() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenRealtimeCallsRejectRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Realtime().Calls().PrepareReject("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    assert!(
        matches!(client.Realtime().Calls().Reject("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCB7C06CCA103E14C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareCreate("", "group_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Create("", "group_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCD009635E6BCD562() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().PrepareDelete("", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Roles().Delete("", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCD35E7148F7497E3() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsEventsCreateRequest = serde_json::from_str(
        r#"{"events":[{"outcome":{"input":"string","max_iterations":0,"model":"model"},"type":"agent.session.input.set_outcome"}]}"#,
    )?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Events().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Events().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCDC1F94F61B18975() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Containers().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCEC347FCEF6C0FAD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().HistoryStores().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().HistoryStores().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCED4629D41FBBF35() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Users().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathCFF0EE526648AF26() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareRetrieve("", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Retrieve("", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD05BF8D794F144EC() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Realtime().Calls().PrepareHangup(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    assert!(
        matches!(client.Realtime().Calls().Hangup("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `call_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD25962392C29A162() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareDelete("", "service_account_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Delete("", "service_account_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD26F83F6622D48E7() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Users().PrepareDelete("", "user_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Users().Delete("", "user_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD46718F98D806948() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsSpendLimitUpdateRequest =
        serde_json::from_str(r#"{"currency":"USD","interval":"month","threshold_amount":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendLimit().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendLimit().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD518B016A9CDAB93() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Automations().PrepareResume(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Resume("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD5714006D4A9320A() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsEnvironmentsFilesCreateRequest =
        serde_json::from_str(r#"{"data":"data","path":"x","type":"inline"}"#)?;
    assert!(
        matches!(client.Beta().Agents().Environments().Files().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Files().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD831D473731524B6() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsEnvironmentsFilesCreateRequest =
        serde_json::from_str(r#"{"file_id":"x","path":"x","type":"file_id"}"#)?;
    assert!(
        matches!(client.Beta().Agents().Environments().Files().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Environments().Files().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `environment_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathD8A6670BE7A0D744() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsSpendAlertsUpdateRequest = serde_json::from_str(
        r#"{"currency":"USD","interval":"month","notification_channel":{"recipients":["string"],"type":"email"},"threshold_amount":0}"#,
    )?;
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().PrepareUpdate("", "alert_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().SpendAlerts().Update("", "alert_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDA2393F743F10743() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationGroupsUsersCreateRequest =
        serde_json::from_str(r#"{"user_id":"user_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Users().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Users().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDA75C929DFE9D83C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareRetrieve("project_id", "", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Retrieve("project_id", "", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDA7683317D71153E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDA9F4090CDECCD15() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareDelete("", "user_id", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Delete("", "user_id", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDD5AB839793763D7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Chatkit().Sessions().PrepareCancel(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Chatkit().Sessions().Cancel("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDD7C4E37B010B26B() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().DataRetention().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().DataRetention().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDDC8E16C9A05F389() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().AdminApiKeys().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().AdminApiKeys().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDDDC0FC57BFB8DF0() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenContainersFilesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Containers().Files().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    assert!(
        matches!(client.Containers().Files().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `container_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDDF4E0D7285FD1AA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareRetrieve("project_id", "user_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().Retrieve("project_id", "user_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathDFCD4CA3221E2031() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE12D59540892D253() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationHealthAlertRulesDeleteRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Health().AlertRules().PrepareDelete("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Health().AlertRules().Delete("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE30071D242A3DAA8() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsApiKeysRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareRetrieve("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `api_key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().Retrieve("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `api_key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE3A78D0B32F8ED1F() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE4175BB42467BCD3() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Invites().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `invite_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Invites().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `invite_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE42876A681A77B9D() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareList("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().List("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE4BE5D44A8B1D377() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsCertificatesActivateRequest =
        serde_json::from_str(r#"{"certificate_ids":["cert_abc"]}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Certificates().PrepareActivate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Certificates().Activate("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE4DA4C77790D5A91() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Webhooks().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Webhooks().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `webhook_endpoint_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE5CF7521BE140809() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE5DF9A98FD857CCA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenConversationsItemsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Conversations().Items().PrepareRetrieve("conv_123", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `item_id` but received ''")
    );
    assert!(
        matches!(client.Conversations().Items().Retrieve("conv_123", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `item_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE5F267AA1D4612DA() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesDeleteRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareDelete("", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Delete("", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE6EAAFE8C0F2E14C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE71506B62E7866B9() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Skills().Versions().PrepareDelete("skill_123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    assert!(
        matches!(client.Skills().Versions().Delete("skill_123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `version` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE74819A8606E4F87() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationHealthAlertRulesUpdateRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Health().AlertRules().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Health().AlertRules().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE7A9A6701571DFBC() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareDelete("", "credential_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Delete("", "credential_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vault_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathE932C2D264B108B0() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().Users().PrepareDelete("group_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Users().Delete("group_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathEA90889D3FDA50B4() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Roles().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Roles().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `role_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathEBFDAD9A4FDCCC52() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().AdminApiKeys().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().AdminApiKeys().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathEC14A8382D77F34F() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().PrepareRetrieve("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ServiceAccounts().Retrieve("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `service_account_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathEF481E74E4984D08() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersUpdateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().PrepareUpdate("", "user_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Update("", "user_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathEF571870D29C9A37() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareRetrieve("x", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Retrieve("x", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `alert_rule_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathF1B7396106513C6F() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().PrepareDelete("project_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `api_key_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().ApiKeys().Delete("project_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `api_key_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathF2E9F28773DFF684() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().PrepareDelete("", "artifact_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Artifacts().Delete("", "artifact_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `session_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathF42F2686BEA64FFC() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareList("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().List("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathF52F48BA6E513138() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsVaultsCredentialsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareUpdate("vault_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `credential_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Update("vault_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `credential_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathF62B761E2B936596() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsUsersRolesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().PrepareList("", "user_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Users().Roles().List("", "user_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathF786D91C8495ABB2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsMemoryStoresNotesDeleteRequest =
        serde_json::from_str(r#"{"expected_revision":0}"#)?;
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().PrepareDelete("store_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `note_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().MemoryStores().Notes().Delete("store_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `note_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFA871FAB1E0A129E() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Groups().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Groups().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFB56D3A3DC3D7B95() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareDelete("", "group_id", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Delete("", "group_id", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFB6F7D1A0B2C3674() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenBetaResponsesDeleteRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Responses().PrepareDelete("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Responses().Delete("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFBB852E474C687C6() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsHistoryStoresSessionsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().HistoryStores().Sessions().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().HistoryStores().Sessions().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFC518D99E80AA3B5() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationUsersRolesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Admin().Organization().Users().Roles().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Roles().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFDA1911B63BB0021() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsAutomationsInvocationsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Automations().Invocations().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `automation_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFE4AEFCB5AA48F53() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsHealthAlertRulesUpdateRequest =
        serde_json::from_str(r#"{"expected_version":1}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().PrepareUpdate("", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Health().AlertRules().Update("", "alertrule_ecc2efdd09bd231a9ad9bd2aada37aa7", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFE55642DBACD110C() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationUsersRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Users().Roles().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Users().Roles().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `user_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFE9E76A79329ADE0() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Admin::GenAdminOrganizationProjectsGroupsRolesCreateRequest =
        serde_json::from_str(r#"{"role_id":"role_id"}"#)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareCreate("project_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Create("project_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `group_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFF195747DA1FDD25() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().PrepareRetrieve("vault_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `credential_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Vaults().Credentials().Retrieve("vault_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `credential_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFF8E04653D395DE4() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAgentsSessionsTurnsItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().Items().PrepareList("session_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Agents().Sessions().Turns().Items().List("session_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `turn_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedEmptyPathFFE5172E52F6B988() -> TestResult {
    let client = Client::New(Config::AdminOnly("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().PrepareRetrieve("", "group_id", "role_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    assert!(
        matches!(client.Admin().Organization().Projects().Groups().Roles().Retrieve("", "group_id", "role_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `project_id` but received ''")
    );
    Ok(())
}
