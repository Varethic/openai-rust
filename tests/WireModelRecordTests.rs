use openai::{Models::Optional, WireContract::WireValidationLimits, WireModels::*};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
fn Plan(pointer: &str, accept: bool, fields: &[(&str, &str)]) -> WireAliasRecord {
    WireAliasRecord {
        pointer: pointer.into(),
        acceptAttributeName: accept,
        fields: fields
            .iter()
            .map(|(attribute, wire)| WireFieldAlias {
                attribute: (*attribute).into(),
                wire: (*wire).into(),
            })
            .collect(),
    }
}
fn Build(records: Vec<WireAliasRecord>) -> WireAliasPlan {
    WireAliasPlan::New(records).unwrap()
}
fn Limits() -> WireValidationLimits {
    WireValidationLimits::default()
}
#[derive(Deserialize, Serialize, Debug)]
struct Count {
    #[serde(rename = "count")]
    tokenCount: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    missing: Optional<String>,
}
#[test]
fn PinnedLooseConcreteRecordRetainsAliasWrongTypeAndMissingExtra() {
    let bytes = br#"{"count":"3","extra":true}"#;
    let record =
        WireModelRecord::<Count>::FromBytes(bytes, &WireAliasPlan::default(), Limits()).unwrap();
    assert!(record.Typed().is_err());
    assert_eq!(record.OriginalBytes(), Some(bytes.as_slice()));
    assert_eq!(record.Presence("/count").AsValue(), Some(&json!("3")));
    assert!(matches!(record.Presence("/missing"), WirePresence::Missing));
    assert_eq!(
        record.Extras("", &["count", "missing"]).unwrap()["extra"],
        true
    );
    assert!(matches!(
        record.TypedWire(),
        Err(WireModelError::ProjectionUnavailable)
    ));
}
#[derive(Deserialize, Serialize, Debug)]
struct Basic {
    foo: String,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
#[test]
fn PinnedUnknownFieldsAndStrictTypedProjectionKeepExactWire() {
    for input in [
        json!({"foo":"foo","unknown":1}),
        json!({"foo":"foo","unknown":{"foo_bar":true}}),
        json!({"foo":"hello!","user":"Robert"}),
    ] {
        let record =
            WireModelRecord::<Basic>::FromValue(input.clone(), &WireAliasPlan::default(), Limits())
                .unwrap();
        let typed = record.Typed().unwrap();
        assert_eq!(typed.foo, input["foo"].as_str().unwrap());
        assert_eq!(serde_json::to_value(typed).unwrap(), input);
        assert_eq!(record.TypedWire().unwrap(), input);
        assert_eq!(record.Raw(), &input);
        assert_eq!(record.Extras("", &["foo"]).unwrap().len(), 1);
    }
}
#[derive(Deserialize, Serialize, Debug)]
struct Aliased {
    #[serde(rename = "myField")]
    myField: i64,
}
#[test]
fn PinnedAliasWireWinsConfiguredAttributeAndPreservesInvalidRaw() {
    let plan = Build(vec![Plan("", true, &[("my_field", "myField")])]);
    for (input, expected) in [
        (json!({"myField":1}), 1),
        (json!({"my_field":1}), 1),
        (json!({"my_field":1,"myField":2}), 2),
    ] {
        let record = WireModelRecord::<Aliased>::FromValue(input.clone(), &plan, Limits()).unwrap();
        assert_eq!(record.Typed().unwrap().myField, expected);
        assert_eq!(record.TypedWire().unwrap(), json!({"myField":expected}));
        assert_eq!(record.Raw(), &input);
    }
    let input = json!({"myField":{"hello":false}});
    let record = WireModelRecord::<Aliased>::FromValue(input.clone(), &plan, Limits()).unwrap();
    assert!(record.Typed().is_err());
    assert_eq!(
        record.Presence("/myField").AsValue(),
        Some(&json!({"hello":false}))
    );
    assert_eq!(record.Raw(), &input);
}
#[derive(Deserialize, Serialize, Debug)]
struct Enabled {
    #[serde(rename = "enabled")]
    enabled: bool,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
#[derive(Deserialize, Serialize, Debug)]
struct Colliding {
    #[serde(rename = "wire_name")]
    name: bool,
    #[serde(rename = "name")]
    other: String,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
#[derive(Deserialize, Serialize, Debug)]
struct Schema {
    #[serde(rename = "schema")]
    schema: BTreeMap<String, Value>,
    #[serde(flatten)]
    extra: BTreeMap<String, Value>,
}
#[derive(Deserialize, Serialize, Debug)]
struct Envelope<T> {
    data: T,
}
#[test]
fn PinnedValidatedAliasesPreserveWireKeysExtrasAndUnchangedOriginal() {
    let input = json!({"enabled":true,"enabled_":"future spelling","future":{"nested":[1,2]}});
    let plan = Build(vec![Plan("", false, &[("enabled_", "enabled")])]);
    let record = WireModelRecord::<Enabled>::FromValue(input.clone(), &plan, Limits()).unwrap();
    assert!(record.Typed().unwrap().enabled);
    assert_eq!(
        record.Typed().unwrap().extra["future"],
        json!({"nested":[1,2]})
    );
    assert_eq!(record.Raw(), &input);
    assert_eq!(
        record.TypedWire().unwrap(),
        json!({"enabled":true,"future":{"nested":[1,2]}})
    );
    let input = json!({"wire_name":true,"name":"second field","future":[3]});
    let plan = Build(vec![Plan(
        "",
        false,
        &[("name", "wire_name"), ("other", "name")],
    )]);
    let record = WireModelRecord::<Colliding>::FromValue(input.clone(), &plan, Limits()).unwrap();
    assert!(record.Typed().unwrap().name);
    assert_eq!(record.Typed().unwrap().other, "second field");
    assert_eq!(record.TypedWire().unwrap(), input);
    assert_eq!(record.Raw(), &input);
    let input =
        json!({"data":{"schema":{"type":"object"},"schema_":"future","later":{"nested":[4]}}});
    let plan = Build(vec![Plan("/data", false, &[("schema_", "schema")])]);
    let record =
        WireModelRecord::<Envelope<Schema>>::FromValue(input.clone(), &plan, Limits()).unwrap();
    assert_eq!(record.Typed().unwrap().data.schema["type"], "object");
    assert_eq!(
        record.TypedWire().unwrap()["data"],
        json!({"schema":{"type":"object"},"later":{"nested":[4]}})
    );
    assert_eq!(record.Raw(), &input);
}
#[derive(Deserialize, Serialize, Debug)]
struct Missing {
    #[serde(
        rename = "resource_id",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    resourceId: Optional<String>,
}
#[test]
fn PinnedOmittedFieldsDistinguishMissingNullAndPresent() {
    for (input, expected) in [
        (json!({}), Optional::Missing),
        (json!({"resource_id":null}), Optional::Null),
        (json!({"resource_id":"foo"}), Optional::Value("foo".into())),
    ] {
        let record = WireModelRecord::<Missing>::FromValue(
            input.clone(),
            &WireAliasPlan::default(),
            Limits(),
        )
        .unwrap();
        assert_eq!(record.Typed().unwrap().resourceId, expected);
        match expected {
            Optional::Missing => assert!(matches!(
                record.Presence("/resource_id"),
                WirePresence::Missing
            )),
            Optional::Null => assert!(matches!(
                record.Presence("/resource_id"),
                WirePresence::Null
            )),
            Optional::Value(v) => {
                assert_eq!(record.Presence("/resource_id").AsValue(), Some(&json!(v)))
            }
        }
        assert_eq!(record.TypedWire().unwrap(), input);
    }
}
fn DefaultItems() -> Vec<i64> {
    vec![1]
}
#[derive(Deserialize, Debug)]
struct WithDefault {
    #[serde(default = "DefaultItems")]
    items: Vec<i64>,
}
#[derive(Deserialize, Serialize, Debug)]
struct ExtraItem {
    prop: i64,
}
#[derive(Deserialize, Serialize, Debug)]
struct TypedExtras {
    other: String,
    #[serde(flatten)]
    extra: BTreeMap<String, ExtraItem>,
}
#[test]
fn PinnedMutableDefaultsIndependentAndTypedExtraProperties() {
    let mut first =
        WireModelRecord::<WithDefault>::FromValue(json!({}), &WireAliasPlan::default(), Limits())
            .unwrap()
            .IntoTyped()
            .unwrap();
    first.items.push(2);
    assert_eq!(first.items, vec![1, 2]);
    let second =
        WireModelRecord::<WithDefault>::FromValue(json!({}), &WireAliasPlan::default(), Limits())
            .unwrap();
    assert_eq!(second.Typed().unwrap().items, vec![1]);
    assert!(matches!(second.Presence("/items"), WirePresence::Missing));
    let input = json!({"a":{"prop":1},"other":"foo"});
    let record = WireModelRecord::<TypedExtras>::FromValue(
        input.clone(),
        &WireAliasPlan::default(),
        Limits(),
    )
    .unwrap();
    assert_eq!(record.Typed().unwrap().other, "foo");
    assert_eq!(record.Typed().unwrap().extra["a"].prop, 1);
    assert_eq!(record.TypedWire().unwrap(), input);
}
#[derive(Deserialize, Debug)]
struct Integer {
    bar: i64,
}
#[derive(Deserialize, Debug)]
#[serde(tag = "type")]
enum Tagged {
    #[serde(rename = "a")]
    A { data: String },
    #[serde(rename = "b")]
    B { data: i64 },
}
#[test]
fn PinnedLooseInvalidIntegerAndUnknownUnionAreRetainedNotFabricated() {
    for value in [json!(1), json!(10.9), json!("19"), json!(false)] {
        let original = json!({"bar":value});
        let record = WireModelRecord::<Integer>::FromValue(
            original.clone(),
            &WireAliasPlan::default(),
            Limits(),
        )
        .unwrap();
        assert_eq!(record.Presence("/bar").AsValue(), Some(&original["bar"]));
        if value == json!(1) {
            assert_eq!(record.Typed().unwrap().bar, 1);
        } else {
            assert!(record.Typed().is_err());
        }
    }
    for (input, expected) in [
        (json!({"type":"a","data":"text"}), "a"),
        (json!({"type":"b","data":3}), "b"),
    ] {
        let r = WireModelRecord::<Tagged>::FromValue(input, &WireAliasPlan::default(), Limits())
            .unwrap();
        match (r.Typed().unwrap(), expected) {
            (Tagged::A { data }, "a") => assert_eq!(data, "text"),
            (Tagged::B { data }, "b") => assert_eq!(*data, 3),
            _ => panic!("wrong union branch"),
        }
    }
    let input = json!({"type":"c","data":null,"new_thing":"bar"});
    let r =
        WireModelRecord::<Tagged>::FromValue(input.clone(), &WireAliasPlan::default(), Limits())
            .unwrap();
    assert!(r.Typed().is_err());
    assert_eq!(r.Raw(), &input);
    assert!(matches!(r.Presence("/data"), WirePresence::Null));
}
#[test]
fn PinnedExplicitTransformTopAndRecursiveAliases() {
    let plan = Build(vec![Plan("", true, &[("foo_bar", "fooBar")])]);
    assert_eq!(
        plan.Apply(&json!({"foo_bar":"hello"}), Limits()).unwrap(),
        json!({"fooBar":"hello"})
    );
    let plan = Build(vec![
        Plan("/bar/Baz", true, &[("my_baz", "myBaz")]),
        Plan(
            "/bar",
            true,
            &[("this_thing", "this__thing"), ("baz", "Baz")],
        ),
    ]);
    for (input, expected) in [
        (
            json!({"bar":{"this_thing":1}}),
            json!({"bar":{"this__thing":1}}),
        ),
        (
            json!({"bar":{"baz":{"my_baz":"foo"}}}),
            json!({"bar":{"Baz":{"myBaz":"foo"}}}),
        ),
    ] {
        assert_eq!(plan.Apply(&input, Limits()).unwrap(), expected);
    }
}
#[test]
fn PinnedExplicitTransformListsAndDictionaryItemsKeepUnknownFields() {
    let plan = Build(vec![
        Plan("/things/0", true, &[("my_field", "myField")]),
        Plan("/things/1", true, &[("my_field", "myField")]),
    ]);
    assert_eq!(
        plan.Apply(
            &json!({"things":[{"my_field":"foo"},{"my_field":"foo2"}]}),
            Limits()
        )
        .unwrap(),
        json!({"things":[{"myField":"foo"},{"myField":"foo2"}]})
    );
    let plan = Build(vec![Plan("", true, &[("bar", "Bar")])]);
    assert_eq!(
        plan.Apply(&json!({"bar":"bar","baz_":{"FOO":1}}), Limits())
            .unwrap(),
        json!({"Bar":"bar","baz_":{"FOO":1}})
    );
    let plan = Build(vec![Plan("/foo", true, &[("foo_baz", "fooBaz")])]);
    assert_eq!(
        plan.Apply(&json!({"foo":{"foo_baz":"bar"}}), Limits())
            .unwrap(),
        json!({"foo":{"fooBaz":"bar"}})
    );
}
#[derive(Serialize)]
struct Omitted {
    #[serde(rename = "fooBar", skip_serializing_if = "Optional::IsMissing")]
    fooBar: Optional<String>,
}
#[test]
fn PinnedTransformNativeOmissionAndExplicitNullAreSeparate() {
    assert_eq!(
        serde_json::to_value(Omitted {
            fooBar: Optional::Missing
        })
        .unwrap(),
        json!({})
    );
    assert_eq!(
        serde_json::to_value(Omitted {
            fooBar: Optional::Value("bar".into())
        })
        .unwrap(),
        json!({"fooBar":"bar"})
    );
    assert_eq!(
        serde_json::to_value(Omitted {
            fooBar: Optional::Null
        })
        .unwrap(),
        json!({"fooBar":null})
    );
}
#[test]
fn WireRecordRejectsDuplicateJsonAndMalformedAliasPlansWithBoundedInput() {
    assert!(
        WireModelRecord::<Value>::FromBytes(
            br#"{"field":1,"field":2}"#,
            &WireAliasPlan::default(),
            Limits()
        )
        .is_err()
    );
    assert!(WireAliasPlan::New(vec![Plan("/bad~2", true, &[("field", "wire")])]).is_err());
    assert!(
        WireAliasPlan::New(vec![Plan(
            "",
            true,
            &[("field", "wire"), ("other", "wire")]
        )])
        .is_err()
    );
    let plan = Build(vec![Plan("/target", true, &[("a", "b")])]);
    assert!(matches!(
        plan.Apply(&json!({"target":3}), Limits()),
        Err(WireModelError::AliasTargetNotObject)
    ));
    let limits = WireValidationLimits {
        maxBytes: 8,
        ..Limits()
    };
    assert!(
        WireModelRecord::<Value>::FromValue(
            json!({"field":"too long"}),
            &WireAliasPlan::default(),
            limits
        )
        .is_err()
    );
    assert!(
        WireModelRecord::<Value>::FromBytes(
            br#"{"field":"too long"}"#,
            &WireAliasPlan::default(),
            limits
        )
        .is_err()
    );
}
