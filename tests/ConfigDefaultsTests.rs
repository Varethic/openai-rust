#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::{Mock, TestResult};
use openai::{Config, DefaultUpdate, RequestOptions};
use reqwest::{Method, Url};
use serde_json::Value;

#[tokio::test]
async fn PinnedDefaultCopyMergeReplaceAndOriginalWire() -> TestResult {
    use DefaultUpdate::{Keep, Merge, Replace};
    let config = Config::New("fixture")?
        .WithDefaults(Merge(&[("X-Foo", "bar")]), Merge(&[("foo", "bar")]))?;
    for (headers, query, h1, h2, q) in [
        (Keep, Keep, Some("bar"), None, vec![("foo", "bar")]),
        (
            Merge(&[("X-Bar", "openai")]),
            Merge(&[("bar", "openai")]),
            Some("bar"),
            Some("openai"),
            vec![("foo", "bar"), ("bar", "openai")],
        ),
        (
            Merge(&[("x-foo", "openai")]),
            Merge(&[("foo", "openai")]),
            Some("openai"),
            None,
            vec![("foo", "openai")],
        ),
        (Replace(&[]), Replace(&[]), None, None, vec![]),
        (
            Replace(&[("X-Bar", "Robert")]),
            Replace(&[("bar", "Robert")]),
            None,
            Some("Robert"),
            vec![("bar", "Robert")],
        ),
        (Keep, Keep, Some("bar"), None, vec![("foo", "bar")]),
    ] {
        let mock = Mock::New("{}")?;
        let original = mock.ClientWith(config.clone())?;
        let copied = original.WithDefaults(headers, query)?;
        let _: Value = copied.Request(Method::GET, "foo", &[], None).await?;
        let record = mock.Finish()?;
        assert_eq!(record.headers.get("x-foo").map(String::as_str), h1);
        assert_eq!(record.headers.get("x-bar").map(String::as_str), h2);
        assert_eq!(
            record.headers.get("authorization").map(String::as_str),
            Some("Bearer fixture")
        );
        let url = Url::parse(&format!("http://fixture{}", record.target))?;
        assert_eq!(
            url.query_pairs().into_owned().collect::<Vec<_>>(),
            q.into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect::<Vec<_>>()
        );
    }
    Ok(())
}

#[tokio::test]
async fn PinnedDefaultQueryActualRequestOverrideAndRepeatedPairOrder() -> TestResult {
    use DefaultUpdate::{Keep, Merge};
    for (query, expected) in [
        (vec![], vec![("query_param", "bar")]),
        (
            vec![("foo", "baz"), ("query_param", "overridden")],
            vec![("foo", "baz"), ("query_param", "overridden")],
        ),
        (
            vec![("query_param", "one"), ("query_param", "two")],
            vec![("query_param", "one"), ("query_param", "two")],
        ),
    ] {
        let mock = Mock::New("{}")?;
        let client = mock.ClientWith(
            Config::New("fixture")?.WithDefaults(Keep, Merge(&[("query_param", "bar")]))?,
        )?;
        let _: Value = client.Request(Method::GET, "foo", &query, None).await?;
        let record = mock.Finish()?;
        let url = Url::parse(&format!("http://fixture{}", record.target))?;
        assert_eq!(
            url.query_pairs().into_owned().collect::<Vec<_>>(),
            expected
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect::<Vec<_>>()
        );
    }
    Ok(())
}

#[tokio::test]
async fn PinnedDefaultHeadersAllowCustomOverrideButProtectTransportIdentity() -> TestResult {
    use DefaultUpdate::{Keep, Merge};
    let config = Config::New("fixture")?.WithDefaults(Merge(&[("X-Foo", "bar")]), Keep)?;
    assert!(
        config
            .clone()
            .WithDefaults(Merge(&[("X-Stainless-Lang", "my-overriding-header")]), Keep)
            .is_err()
    );
    for protected in [
        "Authorization",
        "API-Key",
        "Host",
        "Content-Type",
        "Idempotency-Key",
        "X-Amz-Security-Token",
    ] {
        assert!(
            config
                .clone()
                .WithDefaults(Merge(&[(protected, "synthetic")]), Keep)
                .is_err()
        );
    }
    for perCall in [false, true] {
        let mock = Mock::New("{}")?;
        let client = mock.ClientWith(config.clone())?;
        let options = if perCall {
            RequestOptions::New().WithHeader("x-foo", "openai")?
        } else {
            RequestOptions::New()
        };
        let _: Value = client
            .RequestWithOptions(Method::GET, "foo", &[], None, &options)
            .await?;
        let record = mock.Finish()?;
        assert_eq!(
            record.headers.get("x-foo").map(String::as_str),
            Some(if perCall { "openai" } else { "bar" })
        );
        assert_eq!(
            record.headers.get("x-stainless-lang").map(String::as_str),
            Some("rust")
        );
        assert_eq!(
            record.headers.get("authorization").map(String::as_str),
            Some("Bearer fixture")
        );
    }
    Ok(())
}

#[test]
fn DefaultsDebugRedactionAndBoundsAreExplicit() -> TestResult {
    use DefaultUpdate::{Keep, Merge};
    let config = Config::New("fixture")?.WithDefaults(
        Merge(&[("x-secret", "private-header-fixture")]),
        Merge(&[("query", "private-query-fixture")]),
    )?;
    let printed = format!("{config:?}");
    assert!(!printed.contains("private-header-fixture"));
    assert!(!printed.contains("private-query-fixture"));
    assert!(
        config
            .clone()
            .WithDefaults(Keep, Merge(&[("", "value")]))
            .is_err()
    );
    assert!(
        config
            .clone()
            .WithDefaults(
                Keep,
                Merge(&[(
                    "name", "a
b"
                )])
            )
            .is_err()
    );
    assert!(
        config
            .clone()
            .WithDefaults(
                Merge(&[(
                    "x-header", "a
b"
                )]),
                Keep
            )
            .is_err()
    );
    Ok(())
}
