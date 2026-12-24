#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::Error;
use openai::QueryString::{ArrayFormat, NestedFormat, QueryString, QueryValue};
use serde_json::{Value, json};
fn ToQuery(value: Value) -> QueryValue {
    match value {
        Value::Null => QueryValue::Null,
        Value::Bool(v) => v.into(),
        Value::Number(v) => QueryValue::Number(v),
        Value::String(v) => v.into(),
        Value::Array(v) => QueryValue::Array(v.into_iter().map(ToQuery).collect()),
        Value::Object(v) => {
            QueryValue::Object(v.into_iter().map(|(k, v)| (k, ToQuery(v))).collect())
        }
    }
}
fn Fields(value: Value) -> Vec<(String, QueryValue)> {
    match ToQuery(value) {
        QueryValue::Object(items) => items,
        _ => panic!("Fixture object"),
    }
}
fn Check(mode: QueryString, value: Value, want: &str) -> TestResult {
    assert_eq!(mode.Stringify(&Fields(value))?, want);
    Ok(())
}
#[test]
fn PinnedQueryEmpty() -> TestResult {
    for v in [json!({}), json!({"a":{}}), json!({"a":{"b":{"c":{}}}})] {
        Check(QueryString::default(), v, "")?;
    }
    Ok(())
}
#[test]
fn PinnedQueryBasic() -> TestResult {
    for (v, expected) in [
        (json!(1), "a=1"),
        (json!("b"), "a=b"),
        (json!(true), "a=true"),
        (json!(false), "a=false"),
        (json!(1.23456), "a=1.23456"),
        (Value::Null, ""),
    ] {
        Check(QueryString::default(), json!({"a":v}), expected)?;
    }
    Ok(())
}
#[test]
fn PinnedQueryNestedBothFormats() -> TestResult {
    for (nested, expected) in [
        (
            NestedFormat::Dots,
            ["a.b=c", "a.b=c&a.d=e&a.f=g", "a.b.c.d=e", "a.b=true"],
        ),
        (
            NestedFormat::Brackets,
            [
                "a%5Bb%5D=c",
                "a%5Bb%5D=c&a%5Bd%5D=e&a%5Bf%5D=g",
                "a%5Bb%5D%5Bc%5D%5Bd%5D=e",
                "a%5Bb%5D=true",
            ],
        ),
    ] {
        let mode = QueryString {
            nestedFormat: nested,
            ..QueryString::default()
        };
        for (v, want) in [
            json!({"a":{"b":"c"}}),
            json!({"a":{"b":"c","d":"e","f":"g"}}),
            json!({"a":{"b":{"c":{"d":"e"}}}}),
            json!({"a":{"b":true}}),
        ]
        .into_iter()
        .zip(expected)
        {
            Check(mode, v, want)?;
        }
    }
    Ok(())
}
#[test]
fn PinnedQueryArrayFormats() -> TestResult {
    for (array, expected) in [
        (
            ArrayFormat::Comma,
            [
                "in=foo%2Cbar",
                "a%5Bb%5D=true%2Cfalse",
                "a%5Bb%5D=true%2Cfalse%2Ctrue",
            ],
        ),
        (
            ArrayFormat::Repeat,
            [
                "in=foo&in=bar",
                "a%5Bb%5D=true&a%5Bb%5D=false",
                "a%5Bb%5D=true&a%5Bb%5D=false&a%5Bb%5D=true",
            ],
        ),
        (
            ArrayFormat::Brackets,
            [
                "in%5B%5D=foo&in%5B%5D=bar",
                "a%5Bb%5D%5B%5D=true&a%5Bb%5D%5B%5D=false",
                "a%5Bb%5D%5B%5D=true&a%5Bb%5D%5B%5D=false&a%5Bb%5D%5B%5D=true",
            ],
        ),
    ] {
        let mode = QueryString {
            arrayFormat: array,
            ..QueryString::default()
        };
        for (v, want) in [
            json!({"in":["foo","bar"]}),
            json!({"a":{"b":[true,false]}}),
            json!({"a":{"b":[true,false,null,true]}}),
        ]
        .into_iter()
        .zip(expected)
        {
            Check(mode, v, want)?;
        }
    }
    Check(
        QueryString::default(),
        json!({"in":["foo",{"b":{"c":["d","e"]}}]}),
        "in=foo&in%5Bb%5D%5Bc%5D=d&in%5Bb%5D%5Bc%5D=e",
    )?;
    Check(
        QueryString {
            arrayFormat: ArrayFormat::Indices,
            ..QueryString::default()
        },
        json!({"a":[null,"x",true]}),
        "a%5B1%5D=x&a%5B2%5D=true",
    )?;
    Ok(())
}
#[test]
fn PinnedQueryEmptyMetadataAndNullDistinct() -> TestResult {
    for (nested, want) in [
        (NestedFormat::Brackets, "metadata%5Bstate%5D="),
        (NestedFormat::Dots, "metadata.state="),
    ] {
        Check(
            QueryString {
                nestedFormat: nested,
                ..QueryString::default()
            },
            json!({"metadata":{"state":""}}),
            want,
        )?;
    }
    Check(
        QueryString::default(),
        json!({"empty":"","absent":null}),
        "empty=",
    )?;
    Check(
        QueryString::default(),
        json!({"metadata":{"state":"","absent":null}}),
        "metadata%5Bstate%5D=",
    )?;
    Ok(())
}
#[test]
fn QueryStringRejectsUnknownFormatAndProtectsBounds() -> TestResult {
    assert!(
        matches!(ArrayFormat::try_from("foo"),Err(Error::InvalidRequest(message)) if message.contains("Unknown array_format")&&message.contains("choose from comma, repeat"))
    );
    let mode = QueryString::default();
    let many = QueryValue::Array(vec![QueryValue::Null; 10001]);
    assert!(mode.Items(&[("a".into(), many)]).is_err());
    let mut deep = QueryValue::Text("x".into());
    for _ in 0..65 {
        deep = QueryValue::Array(vec![deep]);
    }
    assert!(mode.Items(&[("a".into(), deep)]).is_err());
    assert!(
        mode.Stringify(&[("a".into(), QueryValue::Text("x".repeat(1_048_577)))])
            .is_err()
    );
    assert_eq!(
        mode.Stringify(&[
            ("z".into(), "a b~* /✓".into()),
            ("a".into(), "second".into())
        ])?,
        "z=a+b~%2A+%2F%E2%9C%93&a=second"
    );
    Ok(())
}
#[tokio::test]
async fn QueryStringItemsThroughRealNativeRequest() -> TestResult {
    let items = QueryString::default().Items(&Fields(
        json!({"metadata":{"state":"","absent":null},"include":["first","second"]}),
    ))?;
    let pairs = items
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect::<Vec<_>>();
    let mock = Mock::New("{}")?;
    let client = mock.Client()?;
    let _: Value = client
        .Request(reqwest::Method::GET, "models", &pairs, None)
        .await?;
    let record = mock.Finish()?;
    let url = reqwest::Url::parse(&format!("http://localhost{}", record.target))?;
    assert_eq!(url.query_pairs().into_owned().collect::<Vec<_>>(), items);
    Ok(())
}
