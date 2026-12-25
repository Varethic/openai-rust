#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{
    Client, Config, DefaultUpdate, Error, RawResponse, RequestOptions,
    StrictStableResources::GenResponsesCreateRequest,
    WireContract::{
        PlanBodyValidation, ValidateIndexedPlanBody, WireFailureKind, WireValidationLimits,
    },
};
use reqwest::Method;
use serde_json::{Value, json};

#[tokio::test]
async fn PinnedApiErrorCodeNormalizesNumbersButRetainsOriginalResponse() -> TestResult {
    async fn Call(client: Client) -> Result<RawResponse, Error> {
        client.RequestRaw(Method::GET, "foo", &[], None).await
    }
    for task in [false, true] {
        for (fields, expected) in [
            (json!({"code":404}), Some("404")),
            (json!({"code":0}), Some("0")),
            (json!({"code":"invalid_request"}), Some("invalid_request")),
            (json!({"code":""}), Some("")),
            (json!({"code":null}), None),
            (json!({}), None),
        ] {
            let mut body =
                json!({"message":"Example error","type":"invalid_request_error","param":"model"});
            body.as_object_mut()
                .expect("error object")
                .extend(fields.as_object().expect("fields").clone());
            let envelope = json!({"error":body.clone()});
            let text = serde_json::to_string(&envelope)?;
            let mock = Mock::Status(&text, "400 Bad Request")?;
            let future = Call(mock.Client()?);
            let result = if task {
                tokio::spawn(future).await?
            } else {
                future.await
            };
            let Err(Error::Api(error)) = result else {
                panic!("expected typed API error")
            };
            assert_eq!(error.Code().as_deref(), expected);
            assert_eq!(error.status.as_u16(), 400);
            assert_eq!(error.requestId.as_deref(), Some("fixture"));
            assert_eq!(serde_json::from_slice::<Value>(error.Body())?, envelope);
            let details = error.details.as_ref().expect("details");
            assert_eq!(details.errorType.as_deref(), Some("invalid_request_error"));
            assert_eq!(details.param.as_ref(), Some(&json!("model")));
            assert_eq!(
                details.code.as_ref(),
                body.get("code").filter(|v| !v.is_null())
            );
            assert_eq!(mock.Finish()?.target, "/v1/foo");
        }
    }
    Ok(())
}
#[tokio::test]
async fn PinnedRawClientResponsesRetainStatusAndJsonAcrossMimeTypes() -> TestResult {
    async fn Call(client: Client) -> Result<RawResponse, Error> {
        client.RequestRaw(Method::POST, "foo", &[], None).await
    }
    for task in [false, true] {
        for mime in ["application/json", "application/binary"] {
            let mock = Mock::Reply(r#"{"foo":"bar"}"#, mime)?;
            let future = Call(mock.Client()?);
            let result = if task {
                tokio::spawn(future).await??
            } else {
                future.await?
            };
            assert_eq!(result.status.as_u16(), 200);
            assert_eq!(result.Parse::<Value>()?, json!({"foo":"bar"}));
            assert_eq!(
                result
                    .Headers()
                    .get("content-type")
                    .and_then(|v| v.to_str().ok()),
                Some(mime)
            );
            assert_eq!(result.Body(), br#"{"foo":"bar"}"#);
            assert_eq!(mock.Finish()?.target, "/v1/foo");
        }
    }
    Ok(())
}
#[tokio::test]
async fn PinnedExtraJsonMergesAbsentAndClashingKeys() -> TestResult {
    for (body, patch, expected) in [
        (
            Some(json!({"foo":"bar"})),
            json!({"baz":false}),
            json!({"foo":"bar","baz":false}),
        ),
        (None, json!({"baz":false}), json!({"baz":false})),
        (
            Some(json!({"foo":"bar","baz":true})),
            json!({"baz":null}),
            json!({"foo":"bar","baz":null}),
        ),
    ] {
        let mock = Mock::New("{}")?;
        let client = mock.Client()?;
        let options = RequestOptions::New().WithExtraJson(patch)?;
        let original = body.clone();
        client
            .RequestRawWithOptions(Method::POST, "foo", &[], body.as_ref(), &options)
            .await?;
        assert_eq!(body, original);
        let record = mock.Finish()?;
        assert_eq!(serde_json::from_slice::<Value>(&record.body)?, expected);
    }
    Ok(())
}
#[tokio::test]
async fn PinnedExtraHeadersOverrideDefaults() -> TestResult {
    let mock = Mock::New("{}")?;
    let client = mock.Client()?;
    client
        .RequestRawWithOptions(
            Method::POST,
            "foo",
            &[],
            None,
            &RequestOptions::New().WithHeader("X-Foo", "Foo")?,
        )
        .await?;
    assert_eq!(
        mock.Finish()?.headers.get("x-foo").map(String::as_str),
        Some("Foo")
    );
    let mock = Mock::New("{}")?;
    let client = mock.Client()?.WithDefaults(
        DefaultUpdate::Merge(&[("X-Bar", "true")]),
        DefaultUpdate::Keep,
    )?;
    client
        .RequestRawWithOptions(
            Method::POST,
            "foo",
            &[],
            None,
            &RequestOptions::New().WithHeader("X-Bar", "false")?,
        )
        .await?;
    assert_eq!(
        mock.Finish()?.headers.get("x-bar").map(String::as_str),
        Some("false")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedExtraQueryMergesAndOverridesRetainingRepeatedPairs() -> TestResult {
    for (query, patch, expected) in [
        (
            vec![],
            vec![("my_query_param", "Foo")],
            "/v1/foo?my_query_param=Foo",
        ),
        (
            vec![("bar", "1")],
            vec![("foo", "2")],
            "/v1/foo?bar=1&foo=2",
        ),
        (vec![("foo", "1")], vec![("foo", "2")], "/v1/foo?foo=2"),
        (
            vec![("foo", "1"), ("bar", "x"), ("foo", "old")],
            vec![("foo", "2"), ("foo", "3")],
            "/v1/foo?bar=x&foo=2&foo=3",
        ),
    ] {
        let mock = Mock::New("{}")?;
        let client = mock.Client()?;
        client
            .RequestRawWithOptions(
                Method::POST,
                "foo",
                &query,
                None,
                &RequestOptions::New().WithExtraQuery(&patch)?,
            )
            .await?;
        assert_eq!(mock.Finish()?.target, expected);
    }
    Ok(())
}
#[tokio::test]
async fn PinnedBaseUrlTrailingSlashKeepsCustomPath() -> TestResult {
    async fn Call(client: Client) -> Result<RawResponse, Error> {
        client
            .RequestRaw(Method::POST, "foo", &[], Some(&json!({"foo":"bar"})))
            .await
    }
    for task in [false, true] {
        for trailing in [false, true] {
            let mock = Mock::New("{}")?;
            let root = mock.BaseUrl().trim_end_matches("/v1");
            let base = format!("{root}/custom/path{}", if trailing { "/" } else { "" });
            let client = Client::New(Config::New("fixture")?.WithBaseUrl(&base)?)?;
            let future = Call(client);
            if task {
                tokio::spawn(future).await??;
            } else {
                future.await?;
            }
            assert_eq!(mock.Finish()?.target, "/custom/path/foo");
        }
    }
    Ok(())
}
#[tokio::test]
async fn ExtraOptionsWirePlanValidationSeesBodyAndCannotChangeBetaRoute() -> TestResult {
    let mock = Mock::New("{}")?;
    let client = mock.Client()?;
    let params: GenResponsesCreateRequest =
        serde_json::from_value(json!({"model":"fixture","input":"hello"}))?;
    let plan = client.StrictStable().Responses().PrepareCreate(&params)?;
    let limits = WireValidationLimits::default();
    assert!(matches!(
        ValidateIndexedPlanBody("client.responses.create", &plan, limits)?,
        PlanBodyValidation::Json(_)
    ));
    let patched = plan.clone().WithOptions(
        RequestOptions::New()
            .WithExtraJson(json!({"input":"updated"}))?
            .WithExtraQuery(&[("track", "yes")])?,
    );
    assert_eq!(plan.Body().expect("body")["input"], "hello");
    assert_eq!(
        patched.EffectiveBody()?.expect("effective body")["input"],
        "updated"
    );
    assert!(matches!(
        ValidateIndexedPlanBody("client.responses.create", &patched, limits)?,
        PlanBodyValidation::Json(_)
    ));
    let invalid =
        plan.WithOptions(RequestOptions::New().WithExtraJson(json!({"unknown_fixture":true}))?);
    assert!(
        matches!(ValidateIndexedPlanBody("client.responses.create",&invalid,limits),Err(error) if error.kind==WireFailureKind::UnknownRequestField)
    );
    assert!(
        RequestOptions::New()
            .WithExtraQuery(&[("beta", "false")])
            .is_err()
    );
    assert!(
        RequestOptions::New()
            .WithExtraQuery(&[("API-Version", "fake")])
            .is_err()
    );
    assert!(RequestOptions::New().WithExtraJson(json!([])).is_err());
    patched.SendRaw(&client).await?;
    let record = mock.Finish()?;
    assert_eq!(record.target, "/v1/responses?track=yes");
    assert_eq!(
        serde_json::from_slice::<Value>(&record.body)?["input"],
        "updated"
    );
    Ok(())
}

#[tokio::test]
async fn ExtraJsonRefusesScalarAndMultipartBeforeAnyRequest() -> TestResult {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    listener.set_nonblocking(true)?;
    let url = format!("http://{}/v1", listener.local_addr()?);
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl(&url)?
            .WithTimeout(std::time::Duration::from_millis(250))?,
    )?;
    let options = RequestOptions::New().WithExtraJson(json!({"x":true}))?;
    assert!(matches!(
        client
            .RequestRawWithOptions(Method::POST, "foo", &[], Some(&json!([])), &options)
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .RequestMultipartRawWithOptions(
                Method::POST,
                "foo",
                &[],
                &openai::MultipartBody::New(),
                &options
            )
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(listener.accept(),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock));
    Ok(())
}
#[tokio::test]
async fn ExtraJsonAndQueryUseSameMergedBodyInTypedAndOwnedModes() -> TestResult {
    let original = json!({"source":"original","patch":1});
    let options = RequestOptions::New()
        .WithExtraJson(json!({"patch":null}))?
        .WithExtraQuery(&[("q", "new"), ("q", "again")])?;
    for owned in [false, true] {
        let mock = Mock::New(r#"{"ok":true}"#)?;
        let client = mock.Client()?;
        let result: Value = if owned {
            let mut stream = client
                .OpenRawWithOptions(
                    Method::POST,
                    "foo",
                    &[("q", "old")],
                    Some(&original),
                    &options,
                )
                .await?;
            let result = stream.ReadJson(128).await?;
            assert!(stream.IsClosed());
            result
        } else {
            client
                .RequestWithOptions(
                    Method::POST,
                    "foo",
                    &[("q", "old")],
                    Some(&original),
                    &options,
                )
                .await?
        };
        assert_eq!(result, json!({"ok":true}));
        let record = mock.Finish()?;
        assert_eq!(record.target, "/v1/foo?q=new&q=again");
        assert_eq!(
            serde_json::from_slice::<Value>(&record.body)?,
            json!({"source":"original","patch":null})
        );
    }
    assert_eq!(original, json!({"source":"original","patch":1}));
    Ok(())
}
