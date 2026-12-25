use crate::Structured::{CheckTree, SchemaLimits};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeSet, fmt, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WireValidationLimits {
    pub maxDepth: usize,
    pub maxNodes: usize,
    pub maxBytes: usize,
    pub maxRuleSteps: usize,
}
impl Default for WireValidationLimits {
    fn default() -> Self {
        let shape = SchemaLimits::default();
        Self {
            maxDepth: shape.maxDepth,
            maxNodes: shape.maxNodes,
            maxBytes: shape.maxBytes,
            maxRuleSteps: 250_000,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WirePathSegment {
    Field(String),
    Index(usize),
    MapKey,
    MapValue,
    UnknownField,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireFailureKind {
    UnknownReference,
    UnmodeledRouteLocation,
    RoutePlanMismatch,
    MissingRouteBody,
    CatalogUnavailable,
    Limit,
    ExpectedNull,
    ExpectedBoolean,
    ExpectedInteger,
    ExpectedNumber,
    ExpectedString,
    ExpectedArray,
    ExpectedObject,
    LiteralMismatch,
    NoUnionMatch,
    MissingRequiredField,
    UnknownRequestField,
    TupleLength,
    Uninhabited,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireFailure {
    pub kind: WireFailureKind,
    pub path: Vec<WirePathSegment>,
}
impl fmt::Display for WireFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "Wire contract {:?} at {:?}", self.kind, self.path)
    }
}
impl std::error::Error for WireFailure {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnsupportedWireRule {
    pub source: String,
    pub annotation: String,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireValidation {
    Complete,
    Incomplete(Vec<UnsupportedWireRule>),
}

#[derive(Deserialize)]
struct WireRoot {
    reference: String,
    canonical: Option<String>,
    rule: usize,
}
#[derive(Deserialize)]
struct WireField {
    name: String,
    required: bool,
    rule: usize,
}
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum WireRule {
    #[serde(rename = "ref")]
    Reference {
        target: usize,
    },
    Open,
    Never,
    Null,
    Boolean,
    Integer,
    Number,
    String,
    Literal {
        values: Vec<Value>,
    },
    Union {
        arms: Vec<usize>,
    },
    Array {
        item: usize,
    },
    Map {
        key: usize,
        value: usize,
    },
    Tuple {
        items: Vec<usize>,
    },
    Record {
        fields: Vec<WireField>,
        extra: bool,
    },
    Unsupported {
        source: String,
        annotation: String,
        reason: String,
    },
}
#[derive(Deserialize)]
struct Catalog {
    pin: String,
    roots: Vec<WireRoot>,
    nodes: Vec<WireRule>,
}
const UpstreamPin: &str = "3e432ed070623e8b2ea7e131d06b297ca0d36b73";
static Embedded: OnceLock<Option<Catalog>> = OnceLock::new();

fn EmptyFailure(kind: WireFailureKind) -> WireFailure {
    WireFailure {
        kind,
        path: Vec::new(),
    }
}
impl Catalog {
    fn Check(&self) -> bool {
        if self.pin != UpstreamPin
            || self.nodes.is_empty()
            || self.nodes.len() > 200_000
            || self.roots.is_empty()
            || !self
                .roots
                .windows(2)
                .all(|pair| pair[0].reference < pair[1].reference)
        {
            return false;
        }
        let valid = |n: usize| n < self.nodes.len();
        self.roots.iter().all(|r| valid(r.rule))
            && self.nodes.iter().all(|n| match n {
                WireRule::Reference { target } => valid(*target),
                WireRule::Union { arms } => !arms.is_empty() && arms.iter().all(|&a| valid(a)),
                WireRule::Array { item } => valid(*item),
                WireRule::Map { key, value } => valid(*key) && valid(*value),
                WireRule::Tuple { items } => items.iter().all(|&a| valid(a)),
                WireRule::Record { fields, .. } => {
                    let mut names = BTreeSet::new();
                    fields
                        .iter()
                        .all(|f| valid(f.rule) && names.insert(f.name.as_str()))
                }
                WireRule::Literal { values } => !values.is_empty(),
                _ => true,
            })
    }
    fn Root(&self, name: &str) -> Result<&WireRoot, WireFailure> {
        self.roots
            .binary_search_by(|r| r.reference.as_str().cmp(name))
            .ok()
            .and_then(|idx| self.roots.get(idx))
            .ok_or_else(|| EmptyFailure(WireFailureKind::UnknownReference))
    }
    fn Validate(
        &self,
        rule: usize,
        value: &Value,
        limits: WireValidationLimits,
    ) -> Result<WireValidation, WireFailure> {
        if limits.maxRuleSteps == 0 || limits.maxRuleSteps > 2_000_000 {
            return Err(EmptyFailure(WireFailureKind::Limit));
        }
        CheckTree(
            value,
            SchemaLimits {
                maxDepth: limits.maxDepth,
                maxNodes: limits.maxNodes,
                maxBytes: limits.maxBytes,
                ..SchemaLimits::default()
            },
        )
        .map_err(|_| EmptyFailure(WireFailureKind::Limit))?;
        let mut visitor = Visitor {
            catalog: self,
            steps: limits.maxRuleSteps,
            path: Vec::new(),
        };
        let partial = visitor.Run(rule, value, 0)?;
        if partial.is_empty() {
            return Ok(WireValidation::Complete);
        }
        let mut unknown = Vec::new();
        for idx in partial {
            if let Some(WireRule::Unsupported {
                source,
                annotation,
                reason,
            }) = self.nodes.get(idx)
            {
                unknown.push(UnsupportedWireRule {
                    source: source.clone(),
                    annotation: annotation.clone(),
                    reason: reason.clone(),
                });
            } else {
                return Err(EmptyFailure(WireFailureKind::CatalogUnavailable));
            }
        }
        Ok(WireValidation::Incomplete(unknown))
    }
}
fn GetCatalog() -> Result<&'static Catalog, WireFailure> {
    Embedded
        .get_or_init(|| {
            let parsed: Catalog =
                serde_json::from_str(include_str!("PublicWireCatalog.json")).ok()?;
            parsed.Check().then_some(parsed)
        })
        .as_ref()
        .ok_or_else(|| EmptyFailure(WireFailureKind::CatalogUnavailable))
}

/// Validate exact pinned JSON annotation shape, with no Python coercion,
/// default generation, network or credential access. Unknown request keys
/// fail; source response models permit bounded extra fields.
pub fn ValidatePublicWire(
    reference: &str,
    value: &Value,
    limits: WireValidationLimits,
) -> Result<WireValidation, WireFailure> {
    let catalog = GetCatalog()?;
    let root = catalog.Root(reference)?;
    catalog.Validate(root.rule, value, limits)
}

/// Source-qualified canonical identity, if the pinned export resolves.
pub fn PublicWireCanonical(reference: &str) -> Result<Option<&'static str>, WireFailure> {
    Ok(GetCatalog()?.Root(reference)?.canonical.as_deref())
}

type Partial = BTreeSet<usize>;
struct Visitor<'a> {
    catalog: &'a Catalog,
    steps: usize,
    path: Vec<WirePathSegment>,
}
impl Visitor<'_> {
    fn Failure(&self, kind: WireFailureKind) -> WireFailure {
        WireFailure {
            kind,
            path: self.path.clone(),
        }
    }
    fn Tick(&mut self) -> Result<(), WireFailure> {
        self.steps = self
            .steps
            .checked_sub(1)
            .ok_or_else(|| self.Failure(WireFailureKind::Limit))?;
        Ok(())
    }
    fn Child(
        &mut self,
        segment: WirePathSegment,
        rule: usize,
        value: &Value,
        depth: usize,
    ) -> Result<Partial, WireFailure> {
        self.path.push(segment);
        let result = self.Run(rule, value, depth);
        self.path.pop();
        result
    }
    fn Require(&self, valid: bool, kind: WireFailureKind) -> Result<Partial, WireFailure> {
        if valid {
            Ok(Partial::new())
        } else {
            Err(self.Failure(kind))
        }
    }
    fn Run(&mut self, idx: usize, value: &Value, depth: usize) -> Result<Partial, WireFailure> {
        self.Tick()?;
        if depth > 256 {
            return Err(self.Failure(WireFailureKind::Limit));
        }
        let catalog = self.catalog;
        let rule = catalog
            .nodes
            .get(idx)
            .ok_or_else(|| self.Failure(WireFailureKind::CatalogUnavailable))?;
        let next = depth + 1;
        match rule {
            WireRule::Reference { target } => self.Run(*target, value, next),
            WireRule::Open => Ok(Partial::new()),
            WireRule::Never => Err(self.Failure(WireFailureKind::Uninhabited)),
            WireRule::Null => self.Require(value.is_null(), WireFailureKind::ExpectedNull),
            WireRule::Boolean => self.Require(value.is_boolean(), WireFailureKind::ExpectedBoolean),
            WireRule::Integer => self.Require(
                value.is_i64() || value.is_u64(),
                WireFailureKind::ExpectedInteger,
            ),
            WireRule::Number => self.Require(value.is_number(), WireFailureKind::ExpectedNumber),
            WireRule::String => self.Require(value.is_string(), WireFailureKind::ExpectedString),
            WireRule::Literal { values } => {
                for candidate in values {
                    self.Tick()?;
                    if candidate == value {
                        return Ok(Partial::new());
                    }
                }
                Err(self.Failure(WireFailureKind::LiteralMismatch))
            }
            WireRule::Union { arms } => {
                let mut possible = None;
                for arm in arms {
                    match self.Run(*arm, value, next) {
                        Ok(result) if result.is_empty() => return Ok(result),
                        Ok(result) => {
                            if possible
                                .as_ref()
                                .is_none_or(|old: &Partial| result.len() < old.len())
                            {
                                possible = Some(result)
                            }
                        }
                        Err(failure)
                            if matches!(
                                failure.kind,
                                WireFailureKind::Limit | WireFailureKind::CatalogUnavailable
                            ) =>
                        {
                            return Err(failure);
                        }
                        Err(_) => (),
                    }
                }
                possible.ok_or_else(|| self.Failure(WireFailureKind::NoUnionMatch))
            }
            WireRule::Array { item } => {
                let array = value
                    .as_array()
                    .ok_or_else(|| self.Failure(WireFailureKind::ExpectedArray))?;
                let mut partial = Partial::new();
                for (i, v) in array.iter().enumerate() {
                    partial.extend(self.Child(WirePathSegment::Index(i), *item, v, next)?);
                }
                Ok(partial)
            }
            WireRule::Tuple { items } => {
                let array = value
                    .as_array()
                    .ok_or_else(|| self.Failure(WireFailureKind::ExpectedArray))?;
                if array.len() != items.len() {
                    return Err(self.Failure(WireFailureKind::TupleLength));
                }
                let mut partial = Partial::new();
                for (i, (r, v)) in items.iter().zip(array).enumerate() {
                    partial.extend(self.Child(WirePathSegment::Index(i), *r, v, next)?);
                }
                Ok(partial)
            }
            WireRule::Map { key, value: child } => {
                let map = value
                    .as_object()
                    .ok_or_else(|| self.Failure(WireFailureKind::ExpectedObject))?;
                let mut partial = Partial::new();
                for (k, v) in map {
                    partial.extend(self.Child(
                        WirePathSegment::MapKey,
                        *key,
                        &Value::String(k.clone()),
                        next,
                    )?);
                    partial.extend(self.Child(WirePathSegment::MapValue, *child, v, next)?);
                }
                Ok(partial)
            }
            WireRule::Record { fields, extra } => {
                let object = value
                    .as_object()
                    .ok_or_else(|| self.Failure(WireFailureKind::ExpectedObject))?;
                let mut partial = Partial::new();
                for field in fields {
                    self.Tick()?;
                    if let Some(v) = object.get(&field.name) {
                        partial.extend(self.Child(
                            WirePathSegment::Field(field.name.clone()),
                            field.rule,
                            v,
                            next,
                        )?);
                    } else if field.required {
                        let mut failure = self.Failure(WireFailureKind::MissingRequiredField);
                        failure
                            .path
                            .push(WirePathSegment::Field(field.name.clone()));
                        return Err(failure);
                    }
                }
                if !*extra {
                    for key in object.keys() {
                        self.Tick()?;
                        if !fields.iter().any(|f| f.name == key.as_str()) {
                            let mut failure = self.Failure(WireFailureKind::UnknownRequestField);
                            failure.path.push(WirePathSegment::UnknownField);
                            return Err(failure);
                        }
                    }
                }
                Ok(partial)
            }
            WireRule::Unsupported { .. } => Ok(Partial::from([idx])),
        }
    }
}

#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;
    #[derive(Deserialize)]
    struct RootFixture {
        reference: String,
        canonical: Option<String>,
        value: Value,
    }
    #[derive(Deserialize)]
    struct RecordFixture {
        rule: usize,
        canonical: String,
        minimum: Value,
        rich: Value,
        required: Vec<String>,
        nullable: Vec<String>,
        nonnull: Vec<String>,
        extra: bool,
    }
    #[derive(Deserialize)]
    struct Fixtures {
        roots: Vec<RootFixture>,
        records: Vec<RecordFixture>,
    }
    static FixturesValue: OnceLock<Fixtures> = OnceLock::new();
    fn Samples() -> &'static Fixtures {
        FixturesValue.get_or_init(|| {
            serde_json::from_str(include_str!("../tests/fixtures/PublicWireFixtures.json")).unwrap()
        })
    }
    fn Limits() -> WireValidationLimits {
        WireValidationLimits {
            maxDepth: 128,
            maxNodes: 100_000,
            maxBytes: 16 * 1024 * 1024,
            maxRuleSteps: 2_000_000,
        }
    }
    #[test]
    fn EveryPinnedPublicRootValidatesActualSourceShape() {
        let cases = Samples();
        assert_eq!(cases.roots.len(), 1252);
        for f in &cases.roots {
            assert_eq!(
                PublicWireCanonical(&f.reference).unwrap(),
                f.canonical.as_deref()
            );
            assert_eq!(
                ValidatePublicWire(&f.reference, &f.value, Limits())
                    .unwrap_or_else(|error| panic!("{}: {error}", f.reference)),
                WireValidation::Complete,
                "{}",
                f.reference
            );
        }
    }
    #[test]
    fn EveryPinnedRecordRequiredAndNullableFieldIsChecked() {
        let catalog = GetCatalog().unwrap();
        let cases = Samples();
        assert_eq!(cases.records.len(), 3802);
        let (mut required, mut nullable, mut nonnull) = (0, 0, 0);
        for f in &cases.records {
            for value in [&f.minimum, &f.rich] {
                assert_eq!(
                    catalog
                        .Validate(f.rule, value, Limits())
                        .unwrap_or_else(|error| panic!("{}: {error}", f.canonical)),
                    WireValidation::Complete
                );
            }
            for key in &f.required {
                let mut value = f.minimum.clone();
                assert!(value.as_object_mut().unwrap().remove(key).is_some());
                let error = catalog.Validate(f.rule, &value, Limits()).unwrap_err();
                assert_eq!(
                    error.kind,
                    WireFailureKind::MissingRequiredField,
                    "{}: {key}",
                    f.canonical
                );
                assert_eq!(error.path, vec![WirePathSegment::Field(key.clone())]);
                required += 1;
            }
            for key in &f.nullable {
                let mut value = f.minimum.clone();
                value[key] = Value::Null;
                assert_eq!(
                    catalog
                        .Validate(f.rule, &value, Limits())
                        .unwrap_or_else(|error| panic!("{}: {key}: {error}", f.canonical)),
                    WireValidation::Complete
                );
                nullable += 1;
            }
            for key in &f.nonnull {
                let mut value = f.minimum.clone();
                value[key] = Value::Null;
                assert!(
                    catalog.Validate(f.rule, &value, Limits()).is_err(),
                    "{}: {key}",
                    f.canonical
                );
                nonnull += 1;
            }
            let mut value = f.minimum.clone();
            value["__sdk_unknown_fixture_field__"] = json!({"nested":[1,"ok"]});
            if f.extra {
                assert_eq!(
                    catalog.Validate(f.rule, &value, Limits()).unwrap(),
                    WireValidation::Complete
                );
            } else {
                let error = catalog.Validate(f.rule, &value, Limits()).unwrap_err();
                assert_eq!(error.kind, WireFailureKind::UnknownRequestField);
                assert_eq!(error.path, vec![WirePathSegment::UnknownField]);
            }
        }
        assert_eq!((required, nullable, nonnull), (8871, 5081, 9410));
    }
    #[test]
    fn ValidationBudgetsAndUnknownReferencesAreExplicit() {
        let sample = &Samples().roots[0];
        let error =
            ValidatePublicWire("not.an.indexed.reference", &sample.value, Limits()).unwrap_err();
        assert_eq!(error.kind, WireFailureKind::UnknownReference);
        let error = ValidatePublicWire(
            &sample.reference,
            &sample.value,
            WireValidationLimits {
                maxRuleSteps: 0,
                ..Limits()
            },
        )
        .unwrap_err();
        assert_eq!(error.kind, WireFailureKind::Limit);
        let error = ValidatePublicWire(
            &sample.reference,
            &json!({"top":{"nested":{"value":[1]}}}),
            WireValidationLimits {
                maxDepth: 2,
                ..Limits()
            },
        )
        .unwrap_err();
        assert_eq!(error.kind, WireFailureKind::Limit);
    }
    #[test]
    fn EveryPinnedLiteralValueAndWrongShapeIsChecked() {
        let catalog = GetCatalog().unwrap();
        let mut nodes = 0;
        let mut valuesChecked = 0;
        for (i, rule) in catalog.nodes.iter().enumerate() {
            if let WireRule::Literal { values } = rule {
                for v in values {
                    assert_eq!(
                        catalog.Validate(i, v, Limits()).unwrap(),
                        WireValidation::Complete
                    );
                    valuesChecked += 1;
                }
                assert_eq!(
                    catalog
                        .Validate(i, &json!({"invalid":"literal"}), Limits())
                        .unwrap_err()
                        .kind,
                    WireFailureKind::LiteralMismatch
                );
                nodes += 1;
            }
        }
        assert_eq!(nodes, 3456);
        assert!(valuesChecked > 3456);
    }
    #[test]
    fn UnsupportedIsExplicitAndMapErrorsDoNotEchoDynamicKeys() {
        let catalog = Catalog {
            pin: UpstreamPin.into(),
            roots: vec![],
            nodes: vec![
                WireRule::Unsupported {
                    source: "pinned.py".into(),
                    annotation: "future".into(),
                    reason: "unresolved".into(),
                },
                WireRule::String,
                WireRule::Integer,
                WireRule::Map { key: 1, value: 2 },
                WireRule::Union { arms: vec![0, 1] },
            ],
        };
        let incomplete = catalog.Validate(0, &json!(1), Limits()).unwrap();
        assert!(matches!(incomplete,WireValidation::Incomplete(ref missing) if missing.len()==1));
        assert_eq!(
            catalog.Validate(4, &json!("known"), Limits()).unwrap(),
            WireValidation::Complete
        );
        assert!(matches!(
            catalog.Validate(4, &json!(1), Limits()).unwrap(),
            WireValidation::Incomplete(_)
        ));
        let error = catalog
            .Validate(3, &json!({"private-fixture-key":"invalid"}), Limits())
            .unwrap_err();
        assert_eq!(error.kind, WireFailureKind::ExpectedInteger);
        assert_eq!(error.path, vec![WirePathSegment::MapValue]);
        assert!(!format!("{error:?}").contains("private-fixture-key"));
    }
    #[test]
    fn FunctionalTypedDictInheritedAsyncContractIsNotOpen() {
        let catalog = GetCatalog().unwrap();
        let cases = Samples();
        for reference in [
            "src/openai/types/responses/function_tool_param.py:FunctionToolParam",
            "src/openai/types/beta/beta_function_tool_param.py:BetaFunctionToolParam",
        ] {
            let fixture = cases
                .records
                .iter()
                .find(|f| f.canonical == reference)
                .unwrap();
            let mut value = fixture.minimum.clone();
            value["async"] = json!(true);
            assert_eq!(
                catalog.Validate(fixture.rule, &value, Limits()).unwrap(),
                WireValidation::Complete
            );
            value["async"] = json!("true");
            assert!(catalog.Validate(fixture.rule, &value, Limits()).is_err());
            value["async"] = Value::Null;
            assert!(catalog.Validate(fixture.rule, &value, Limits()).is_err());
            value.as_object_mut().unwrap().remove("async");
            assert_eq!(
                catalog.Validate(fixture.rule, &value, Limits()).unwrap(),
                WireValidation::Complete
            );
        }
    }
}

#[path = "RouteWireContract.rs"]
mod RouteWireContract;
pub use RouteWireContract::{
    GetRouteWireInfo, PlanBodyValidation, RouteWireInfo, RouteWireLocation, RouteWireShape,
    ValidateIndexedPlanBody, ValidateRouteWire,
};

#[path = "WireRaw.rs"]
mod WireRaw;
pub use WireRaw::{
    ParseBoundedWireJson, ValidateRawRouteResponse, WireRawError, WireRawJsonFailure,
    WireTypedResponse,
};
