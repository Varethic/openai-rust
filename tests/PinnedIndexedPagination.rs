#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{ReadRequest, Recorded, TestResult};
use openai::{
    AdminResources::{
        GenAdminOrganizationHealthAlertRulesListRequest,
        GenAdminOrganizationProjectsHealthAlertRulesListRequest,
    },
    Client, Config, Error,
    ExtraResources::{
        GenBetaAgentsEnvironmentsFilesListRequest, GenBetaAgentsSessionsTurnsItemsListRequest,
    },
    IndexedNextPage,
    IndexedResources::GenConversationsItemsListRequest,
    RequestOptions,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::Write,
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
struct Scenario {
    base: String,
    count: Arc<AtomicUsize>,
    worker: thread::JoinHandle<Result<Vec<Recorded>, String>>,
}
impl Scenario {
    fn New(responses: Vec<Value>) -> Result<Self, Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        listener.set_nonblocking(true)?;
        let base = format!("http://{}/v1", listener.local_addr()?);
        let count = Arc::new(AtomicUsize::new(0));
        let seen = count.clone();
        let worker = thread::spawn(move || {
            let mut captured = Vec::new();
            for response in responses {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut tcp = loop {
                    match listener.accept() {
                        Ok((tcp, _)) => break tcp,
                        Err(e)
                            if e.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(3))
                        }
                        Err(e) => return Err(e.to_string()),
                    }
                };
                captured.push(ReadRequest(&mut tcp)?);
                seen.fetch_add(1, Ordering::SeqCst);
                let body = response.to_string();
                tcp.set_write_timeout(Some(Duration::from_secs(3)))
                    .map_err(|e| e.to_string())?;
                write!(tcp,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).map_err(|e|e.to_string())?;
            }
            Ok(captured)
        });
        Ok(Self {
            base,
            count,
            worker,
        })
    }
    fn Client(&self, admin: bool) -> Result<Client, Error> {
        let config = if admin {
            Config::AdminOnly("synthetic-admin")?
        } else {
            Config::New("synthetic")?
        };
        Client::New(config.WithBaseUrl(&self.base)?.WithMaxRetries(0)?)
    }
    fn Count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }
    fn Finish(self) -> Result<Vec<Recorded>, Box<dyn std::error::Error>> {
        Ok(self.worker.join().map_err(|_| "worker panicked")??)
    }
}
fn Pairs(target: &str) -> Result<BTreeMap<String, String>, Box<dyn std::error::Error>> {
    let url = reqwest::Url::parse(&format!("http://127.0.0.1{target}"))?;
    Ok(url.query_pairs().into_owned().collect())
}
#[derive(Deserialize)]
struct AlertId {
    id: String,
}
#[tokio::test]
async fn PinnedHealthTokenPagesContinueAcrossEmptyPagesBothScopes() -> TestResult {
    for project in [false, true] {
        let scenario = Scenario::New(vec![
            json!({"data":[],"has_more":true,"next":"cursor/+"}),
            json!({"data":[{"id":"first"}],"has_more":true,"next":"empty"}),
            json!({"data":[],"has_more":true,"next":"last"}),
            json!({"data":[{"id":"second"}],"has_more":false,"next":null}),
        ])?;
        let client = scenario.Client(true)?;
        let plan = if project {
            client
                .Admin()
                .Organization()
                .Projects()
                .Health()
                .AlertRules()
                .PrepareList(
                    "proj_owner",
                    &serde_json::from_value::<
                        GenAdminOrganizationProjectsHealthAlertRulesListRequest,
                    >(json!({"enabled":true}))?,
                )?
                .DecodeAs::<IndexedNextPage<AlertId, true>>()
        } else {
            client
                .Admin()
                .Organization()
                .Health()
                .AlertRules()
                .PrepareList(&serde_json::from_value::<
                    GenAdminOrganizationHealthAlertRulesListRequest,
                >(json!({"enabled":true}))?)?
                .DecodeAs::<IndexedNextPage<AlertId, true>>()
        };
        let mut items = plan.Items(&client, 4)?;
        assert_eq!(scenario.Count(), 0);
        let mut ids = vec![];
        while let Some(item) = items.Next().await? {
            ids.push(item.id);
        }
        assert_eq!(ids, ["first", "second"]);
        assert_eq!(items.PagesRead(), 4);
        assert!(items.IsFinished());
        assert_eq!(scenario.Count(), 4);
        let recorded = scenario.Finish()?;
        assert_eq!(recorded.len(), 4);
        for (r, cursor) in
            recorded
                .iter()
                .zip([None, Some("cursor/+"), Some("empty"), Some("last")])
        {
            assert_eq!(r.method, "GET");
            assert!(r.target.starts_with(if project {
                "/v1/organization/projects/proj_owner/health/alert_rules?"
            } else {
                "/v1/organization/health/alert_rules?"
            }));
            let pairs = Pairs(&r.target)?;
            assert_eq!(pairs.get("enabled").map(String::as_str), Some("true"));
            assert_eq!(pairs.get("page").map(String::as_str), cursor);
            assert_eq!(pairs.len(), if cursor.is_some() { 2 } else { 1 });
            assert_eq!(
                r.headers.get("authorization").map(String::as_str),
                Some("Bearer synthetic-admin")
            );
        }
    }
    Ok(())
}
#[tokio::test]
async fn PinnedAgentTurnItemsFollowOpaqueResponseCursorEvenUnknownAndNullIds() -> TestResult {
    for kind in ["message", "future_item_type"] {
        let scenario = Scenario::New(vec![
            json!({"object":"list","data":[{"id":null,"type":kind,"turn_id":"turn_test","role":"user","status":"completed","content":[]}],"last_id":"response:cursor/+first","has_more":true}),
            json!({"object":"list","data":[{"id":"terminal_item","type":"message","turn_id":"turn_test","role":"user","status":"completed","content":[]}],"last_id":"valid_but_terminal_cursor","has_more":false}),
        ])?;
        let client = scenario.Client(false)?;
        let params: GenBetaAgentsSessionsTurnsItemsListRequest =
            serde_json::from_value(json!({"order":"asc","limit":1}))?;
        let plan = client
            .Beta()
            .Agents()
            .Sessions()
            .Turns()
            .Items()
            .PrepareList("session_test", "turn_test", &params)?;
        let mut items = plan.Items(&client, 4)?;
        let mut result = vec![];
        while let Some(item) = items.Next().await? {
            result.push(item);
        }
        assert_eq!(result.len(), 2);
        assert_eq!(result[0]["id"], Value::Null);
        assert_eq!(result[0]["type"], kind);
        assert_eq!(result[1]["id"], "terminal_item");
        assert_eq!(items.PagesRead(), 2);
        assert!(items.IsFinished());
        assert_eq!(scenario.Count(), 2);
        let recorded = scenario.Finish()?;
        assert_eq!(recorded.len(), 2);
        for (r, cursor) in recorded.iter().zip([None, Some("response:cursor/+first")]) {
            assert!(
                r.target
                    .starts_with("/v1/agents/sessions/session_test/turns/turn_test/items?")
            );
            let pairs = Pairs(&r.target)?;
            assert_eq!(pairs.get("order").map(String::as_str), Some("asc"));
            assert_eq!(pairs.get("limit").map(String::as_str), Some("1"));
            assert_eq!(pairs.get("after").map(String::as_str), cursor);
            assert_eq!(pairs.len(), if cursor.is_some() { 3 } else { 2 });
            assert_eq!(
                r.headers.get("openai-beta").map(String::as_str),
                Some("agents=v1")
            );
        }
    }
    Ok(())
}
#[tokio::test]
async fn PinnedEnvironmentTokenPagesPreserveExactFiltersHeadersAndTerminal() -> TestResult {
    let token = "synthetic:token/+=";
    let scenario = Scenario::New(vec![
        json!({"object":"page","data":[{"object":"agent.environment.file","environment_id":"env_test","path":"/workspace/test/0.txt","size_bytes":1}],"next":token,"has_more":true}),
        json!({"object":"page","data":[{"object":"agent.environment.file","environment_id":"env_test","path":"/workspace/test/1.txt","size_bytes":1}],"next":null,"has_more":false}),
    ])?;
    let client = scenario.Client(false)?;
    let params: GenBetaAgentsEnvironmentsFilesListRequest =
        serde_json::from_value(json!({"path":"/workspace/test","order":"asc","limit":1}))?;
    let plan = client
        .Beta()
        .Agents()
        .Environments()
        .Files()
        .PrepareList("env_test", &params)?
        .WithOptions(RequestOptions::New().WithHeader("x-pagination-test", "preserved")?);
    let mut items = plan.Items(&client, 4)?;
    let mut paths = vec![];
    while let Some(file) = items.Next().await? {
        paths.push(file.path);
    }
    assert_eq!(paths, ["/workspace/test/0.txt", "/workspace/test/1.txt"]);
    assert_eq!(items.PagesRead(), 2);
    assert!(items.IsFinished());
    assert_eq!(scenario.Count(), 2);
    let recorded = scenario.Finish()?;
    assert_eq!(recorded.len(), 2);
    for (r, cursor) in recorded.iter().zip([None, Some(token)]) {
        assert!(
            r.target
                .starts_with("/v1/agents/environments/env_test/files?")
        );
        let pairs = Pairs(&r.target)?;
        assert_eq!(
            pairs.get("path").map(String::as_str),
            Some("/workspace/test")
        );
        assert_eq!(pairs.get("order").map(String::as_str), Some("asc"));
        assert_eq!(pairs.get("limit").map(String::as_str), Some("1"));
        assert_eq!(pairs.get("page").map(String::as_str), cursor);
        assert_eq!(pairs.len(), if cursor.is_some() { 4 } else { 3 });
        assert_eq!(
            r.headers.get("x-pagination-test").map(String::as_str),
            Some("preserved")
        );
        assert_eq!(
            r.headers.get("openai-beta").map(String::as_str),
            Some("agents=v1")
        );
    }
    Ok(())
}
#[tokio::test]
async fn PaginationLimitAndRepeatedCursorDeliverFetchedItemsBeforeTypedStop() -> TestResult {
    for (pages, responses, reason) in [
        (
            1,
            vec![json!({"data":[{"id":"first"}],"has_more":true,"next":"again"})],
            "Page limit reached",
        ),
        (
            3,
            vec![
                json!({"data":[{"id":"first"}],"has_more":true,"next":"again"}),
                json!({"data":[{"id":"second"}],"has_more":true,"next":"again"}),
            ],
            "Repeated continuation cursor",
        ),
    ] {
        let expected = responses.len();
        let scenario = Scenario::New(responses)?;
        let client = scenario.Client(true)?;
        let params: GenAdminOrganizationHealthAlertRulesListRequest =
            serde_json::from_value(json!({"enabled":true}))?;
        let plan = client
            .Admin()
            .Organization()
            .Health()
            .AlertRules()
            .PrepareList(&params)?
            .DecodeAs::<IndexedNextPage<AlertId, true>>();
        let mut items = plan.Items(&client, pages)?;
        let mut ids = vec![];
        for _ in 0..expected {
            ids.push(items.Next().await?.ok_or("missing delivered item")?.id);
        }
        assert_eq!(ids[0], "first");
        assert!(matches!(items.Next().await,Err(Error::Pagination(actual))if actual==reason));
        assert!(items.Next().await?.is_none());
        assert!(items.IsFinished());
        assert_eq!(scenario.Count(), expected);
        assert_eq!(scenario.Finish()?.len(), expected);
    }
    Ok(())
}
#[tokio::test]
async fn ConversationItemsUseOpaqueLastIdWithoutPrefetchAndStopDespiteTerminalCursor() -> TestResult
{
    let item = |id: &str| json!({"id":id,"type":"message","content":[],"role":"user","status":"completed"});
    let scenario = Scenario::New(vec![
        json!({"object":"list","data":[item("item-a"),item("item-b")],"last_id":"cursor-c","has_more":true}),
        json!({"object":"list","data":[item("item-d")],"last_id":"terminal-cursor","has_more":false}),
    ])?;
    let client = scenario.Client(false)?;
    let params: GenConversationsItemsListRequest =
        serde_json::from_value(json!({"limit":2,"order":"asc"}))?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareListCanonical("conv_test", &params)?;
    let mut items = plan.Items(&client, 3)?;
    assert_eq!(scenario.Count(), 0);
    assert_eq!(
        serde_json::to_value(items.Next().await?.ok_or("missing first item")?)?["id"],
        "item-a"
    );
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(scenario.Count(), 1);
    assert_eq!(items.PagesRead(), 1);
    assert_eq!(
        serde_json::to_value(items.Next().await?.ok_or("missing second item")?)?["id"],
        "item-b"
    );
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert_eq!(scenario.Count(), 1);
    assert_eq!(
        serde_json::to_value(items.Next().await?.ok_or("missing terminal item")?)?["id"],
        "item-d"
    );
    assert_eq!(scenario.Count(), 2);
    assert_eq!(items.PagesRead(), 2);
    assert!(items.Next().await?.is_none());
    assert!(items.Next().await?.is_none());
    assert_eq!(scenario.Count(), 2);
    assert!(items.IsFinished());
    let calls = scenario.Finish()?;
    assert_eq!(calls.len(), 2);
    for (r, after) in calls.iter().zip([None, Some("cursor-c")]) {
        assert_eq!(r.method, "GET");
        assert!(r.target.starts_with("/v1/conversations/conv_test/items?"));
        let pairs = Pairs(&r.target)?;
        assert_eq!(pairs.get("limit").map(String::as_str), Some("2"));
        assert_eq!(pairs.get("order").map(String::as_str), Some("asc"));
        assert_eq!(pairs.get("after").map(String::as_str), after);
        assert_eq!(pairs.len(), if after.is_some() { 3 } else { 2 });
    }
    Ok(())
}

#[tokio::test]
async fn IndexedPaginationInitialDuplicateAndCloseNeverDispatch() -> TestResult {
    use openai::DefaultUpdate;
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let base = format!("http://{}/v1", listener.local_addr()?);
    let config = Config::AdminOnly("synthetic-admin")?
        .WithBaseUrl(&base)?
        .WithMaxRetries(0)?
        .WithDefaults(
            DefaultUpdate::Keep,
            DefaultUpdate::Replace(&[("page", "first"), ("page", "second")]),
        )?;
    let client = Client::New(config)?;
    let params: GenAdminOrganizationHealthAlertRulesListRequest =
        serde_json::from_value(json!({"enabled":true}))?;
    let plan = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareList(&params)?
        .DecodeAs::<IndexedNextPage<AlertId, true>>();
    assert!(matches!(
        plan.clone().Items(&client, 3),
        Err(Error::InvalidRequest(_))
    ));
    assert!(plan.clone().Pages(&client, 0).is_err());
    assert!(plan.Pages(&client, 4097).is_err());
    let explicit: GenAdminOrganizationHealthAlertRulesListRequest =
        serde_json::from_value(json!({"enabled":true,"page":"explicit"}))?;
    let plan = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareList(&explicit)?
        .DecodeAs::<IndexedNextPage<AlertId, true>>();
    assert!(matches!(
        plan.clone()
            .WithOptions(RequestOptions::New().WithExtraQuery(&[("page", "a"), ("page", "b")])?)
            .Items(&client, 3),
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        plan.clone()
            .WithOptions(RequestOptions::New().WithExtraJson(json!({"bad":true}))?)
            .Pages(&client, 3),
        Err(Error::InvalidRequest(_))
    ));
    let mut items = plan.Items(&client, 3)?;
    items.Close();
    assert!(items.Next().await?.is_none());
    assert!(items.IsFinished());
    assert_eq!(items.PagesRead(), 0);
    assert!(matches!(listener.accept(),Err(error)if error.kind()==std::io::ErrorKind::WouldBlock));
    Ok(())
}

#[tokio::test]
async fn IndexedPaginationExtraCursorAdvancesAndPreservesRepeatedFilters() -> TestResult {
    use openai::DefaultUpdate;
    let scenario = Scenario::New(vec![
        json!({"data":[{"id":"first"}],"has_more":true,"next":"opaque/+"}),
        json!({"data":[{"id":"second"}],"has_more":false,"next":"ignored"}),
    ])?;
    let client = Client::New(
        Config::AdminOnly("synthetic-admin")?
            .WithBaseUrl(&scenario.base)?
            .WithMaxRetries(0)?
            .WithDefaults(
                DefaultUpdate::Keep,
                DefaultUpdate::Replace(&[
                    ("page", "default"),
                    ("page", "duplicate default"),
                    ("shared", "keep"),
                ]),
            )?,
    )?;
    let params: GenAdminOrganizationHealthAlertRulesListRequest =
        serde_json::from_value(json!({"page":"prepared","enabled":true}))?;
    let original = client
        .Admin()
        .Organization()
        .Health()
        .AlertRules()
        .PrepareList(&params)?
        .DecodeAs::<IndexedNextPage<AlertId, true>>()
        .WithOptions(
            RequestOptions::New()
                .WithExtraQuery(&[
                    ("page", "overlay"),
                    ("label", "one"),
                    ("label", "two"),
                    ("enabled", "false"),
                ])?
                .WithHeader("x-pagination-test", "preserved")?,
        );
    let mut items = original.clone().Items(&client, 3)?;
    assert_eq!(scenario.Count(), 0);
    assert_eq!(items.Next().await?.ok_or("first missing")?.id, "first");
    assert_eq!(scenario.Count(), 1);
    assert_eq!(items.Next().await?.ok_or("second missing")?.id, "second");
    assert!(items.Next().await?.is_none());
    assert!(items.IsFinished());
    assert_eq!(items.PagesRead(), 2);
    assert_eq!(scenario.Count(), 2);
    assert!(
        original
            .Query()
            .iter()
            .any(|(key, value)| key == "page" && value == "prepared")
    );
    for (call, expected) in scenario.Finish()?.iter().zip(["overlay", "opaque/+"]) {
        let uri = reqwest::Url::parse(&format!("http://127.0.0.1{}", call.target))?;
        let all: Vec<_> = uri.query_pairs().into_owned().collect();
        let values = |name: &str| {
            all.iter()
                .filter(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(values("page"), [expected]);
        assert_eq!(values("label"), ["one", "two"]);
        assert_eq!(values("enabled"), ["false"]);
        assert_eq!(values("shared"), ["keep"]);
        assert_eq!(
            call.headers.get("x-pagination-test").map(String::as_str),
            Some("preserved")
        );
    }
    Ok(())
}
