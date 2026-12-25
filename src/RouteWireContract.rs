use super::{
    Catalog, EmptyFailure, UnsupportedWireRule, UpstreamPin, WireFailure, WireFailureKind,
    WireRoot, WireRule, WireValidation, WireValidationLimits,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::OnceLock,
};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum RouteWireLocation {
    Body,
    StreamingBody,
    Query,
    Result,
    Event,
}

#[derive(Debug)]
pub struct RouteWireShape {
    pub location: RouteWireLocation,
    pub mode: String,
    pub unsupportedRuleCount: usize,
    pub unmappedFieldCount: usize,
    rule: Option<usize>,
}
impl RouteWireShape {
    pub fn HasJsonRule(&self) -> bool {
        self.rule.is_some()
    }
}

#[derive(Debug)]
pub struct RouteWireInfo {
    pub operation: String,
    pub method: String,
    pub path: String,
    pub source: String,
    pub fixedQuery: Vec<(String, String)>,
    pub multipart: bool,
    pub shapes: Vec<RouteWireShape>,
}

#[derive(Deserialize)]
struct SourceLocation {
    mode: String,
    rule: Option<usize>,
    #[serde(default)]
    variants: Vec<SourceLocation>,
    #[serde(default)]
    reachableUnsupportedRules: Vec<usize>,
    #[serde(default)]
    unmapped: Vec<String>,
}
#[derive(Deserialize)]
struct SourceOperation {
    upstream: String,
    method: String,
    path: String,
    source: String,
    fixedQuery: Vec<(String, String)>,
    multipart: bool,
    body: SourceLocation,
    query: SourceLocation,
    result: SourceLocation,
    events: Option<SourceLocation>,
}
#[derive(Deserialize)]
struct SourceCatalog {
    pin: String,
    operations: Vec<SourceOperation>,
    nodes: Vec<WireRule>,
}

struct RouteCatalog {
    contracts: Catalog,
    operations: BTreeMap<String, RouteWireInfo>,
}
static RouteCatalogValue: OnceLock<Option<RouteCatalog>> = OnceLock::new();

impl SourceLocation {
    fn Convert(
        self,
        location: RouteWireLocation,
        nodes: &[WireRule],
    ) -> Option<Vec<RouteWireShape>> {
        let variants = if self.variants.is_empty() {
            vec![self]
        } else {
            self.variants
        };
        let mut shapes = Vec::new();
        for variant in variants {
            if !variant.variants.is_empty()
                || variant.rule.is_some_and(|rule| rule >= nodes.len())
                || !variant
                    .reachableUnsupportedRules
                    .iter()
                    .all(|&rule| matches!(nodes.get(rule), Some(WireRule::Unsupported { .. })))
            {
                return None;
            }
            let mode = if variant.mode == "stream" {
                if location != RouteWireLocation::Body {
                    return None;
                }
                RouteWireLocation::StreamingBody
            } else {
                location
            };
            shapes.push(RouteWireShape {
                location: mode,
                mode: variant.mode,
                unsupportedRuleCount: variant.reachableUnsupportedRules.len(),
                unmappedFieldCount: variant.unmapped.len(),
                rule: variant.rule,
            });
        }
        Some(shapes)
    }
}

impl RouteCatalog {
    fn Load() -> Option<Self> {
        let source: SourceCatalog =
            serde_json::from_str(include_str!("RouteWireCatalog.json")).ok()?;
        if source.pin != UpstreamPin || source.operations.len() != 429 {
            return None;
        }
        let mut roots = Vec::new();
        let mut operations = BTreeMap::new();
        for op in source.operations {
            if !op.upstream.starts_with("client.")
                || !op.path.starts_with('/')
                || !op.source.starts_with("src/openai/resources/")
            {
                return None;
            }
            let mut shapes = op.body.Convert(RouteWireLocation::Body, &source.nodes)?;
            shapes.extend(op.query.Convert(RouteWireLocation::Query, &source.nodes)?);
            shapes.extend(
                op.result
                    .Convert(RouteWireLocation::Result, &source.nodes)?,
            );
            if let Some(events) = op.events {
                shapes.extend(events.Convert(RouteWireLocation::Event, &source.nodes)?);
            }
            let mut unique = BTreeSet::new();
            for shape in &shapes {
                if !unique.insert(shape.location) {
                    return None;
                }
                if let Some(rule) = shape.rule {
                    roots.push(WireRoot {
                        reference: format!("{}::{:?}", op.upstream, shape.location),
                        canonical: Some(op.source.clone()),
                        rule,
                    });
                }
            }
            let info = RouteWireInfo {
                operation: op.upstream.clone(),
                method: op.method,
                path: op.path,
                source: op.source,
                fixedQuery: op.fixedQuery,
                multipart: op.multipart,
                shapes,
            };
            if operations.insert(op.upstream, info).is_some() {
                return None;
            }
        }
        roots.sort_by(|a, b| a.reference.cmp(&b.reference));
        let contracts = Catalog {
            pin: source.pin,
            roots,
            nodes: source.nodes,
        };
        if !contracts.Check() {
            return None;
        }
        Some(Self {
            contracts,
            operations,
        })
    }
}
fn GetCatalog() -> Result<&'static RouteCatalog, WireFailure> {
    RouteCatalogValue
        .get_or_init(RouteCatalog::Load)
        .as_ref()
        .ok_or_else(|| EmptyFailure(WireFailureKind::CatalogUnavailable))
}

// Metadata is pinned source data, not live service discovery or credential-bearing request data.
pub fn GetRouteWireInfo(operation: &str) -> Result<&'static RouteWireInfo, WireFailure> {
    GetCatalog()?
        .operations
        .get(operation)
        .ok_or_else(|| EmptyFailure(WireFailureKind::UnknownReference))
}

// Validates a logical pre-serialization JSON location. Bytes, multipart extraction,
// format selection, request defaults and SDK extra parameters are separate contracts.
pub fn ValidateRouteWire(
    operation: &str,
    location: RouteWireLocation,
    value: &Value,
    limits: WireValidationLimits,
) -> Result<WireValidation, WireFailure> {
    let catalog = GetCatalog()?;
    let info = catalog
        .operations
        .get(operation)
        .ok_or_else(|| EmptyFailure(WireFailureKind::UnknownReference))?;
    let shape = info
        .shapes
        .iter()
        .find(|shape| shape.location == location)
        .ok_or_else(|| EmptyFailure(WireFailureKind::UnmodeledRouteLocation))?;
    let rule = shape
        .rule
        .ok_or_else(|| EmptyFailure(WireFailureKind::UnmodeledRouteLocation))?;
    let validated = catalog.contracts.Validate(rule, value, limits)?;
    if shape.unmappedFieldCount == 0 {
        return Ok(validated);
    }
    let mut unsupported = match validated {
        WireValidation::Complete => Vec::new(),
        WireValidation::Incomplete(items) => items,
    };
    unsupported.push(UnsupportedWireRule {
        source: info.source.clone(),
        annotation: shape.mode.clone(),
        reason: "Source location contains unmapped fields".into(),
    });
    Ok(WireValidation::Incomplete(unsupported))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanBodyValidation {
    Absent,
    Json(WireValidation),
}

fn PathTemplate(path: &str) -> &str {
    path.split_once('?').map_or(path, |(template, _)| template)
}
fn MatchPlanPath(template: &str, actual: &str) -> bool {
    let expected = template.trim_start_matches('/').split('/');
    let actual = actual.trim_start_matches('/').split('/');
    expected.clone().count() == actual.clone().count()
        && expected.zip(actual).all(|(segment, value)| {
            if segment.starts_with('{') && segment.ends_with('}') {
                !value.is_empty()
            } else {
                segment == value
            }
        })
}

// This checks the actual typed IndexedRequest's credential-free body and route
// before RequestOptions/extras are applied. It does not assert final wire parity.
pub fn ValidateIndexedPlanBody<T>(
    operation: &str,
    plan: &crate::IndexedRequest<T>,
    limits: WireValidationLimits,
) -> Result<PlanBodyValidation, WireFailure> {
    let catalog = GetCatalog()?;
    let info = catalog
        .operations
        .get(operation)
        .ok_or_else(|| EmptyFailure(WireFailureKind::UnknownReference))?;
    let template = PathTemplate(&info.path);
    if info.multipart
        || info.method != plan.Method().as_str()
        || !MatchPlanPath(template, plan.Path())
    {
        return Err(EmptyFailure(WireFailureKind::RoutePlanMismatch));
    }
    // Distinguish indexed operations that share a verb/path but use fixed query
    // flags (notably stable vs beta Responses). Exact repeated values matter.
    for other in catalog
        .operations
        .values()
        .filter(|other| other.method == info.method && PathTemplate(&other.path) == template)
    {
        for (key, _) in &other.fixedQuery {
            let expected = info
                .fixedQuery
                .iter()
                .filter(|(name, _)| name == key)
                .map(|(_, value)| value);
            let actual = plan
                .Query()
                .iter()
                .filter(|(name, _)| name == key)
                .map(|(_, value)| value);
            if !expected.eq(actual) {
                return Err(EmptyFailure(WireFailureKind::RoutePlanMismatch));
            }
        }
    }
    let effective = plan
        .EffectiveBody()
        .map_err(|_| EmptyFailure(WireFailureKind::RoutePlanMismatch))?;
    let streaming = effective
        .as_ref()
        .and_then(|body| body.get("stream"))
        .and_then(Value::as_bool)
        == Some(true);
    let location = if streaming
        && info
            .shapes
            .iter()
            .any(|s| s.location == RouteWireLocation::StreamingBody)
    {
        RouteWireLocation::StreamingBody
    } else {
        RouteWireLocation::Body
    };
    let shape = info
        .shapes
        .iter()
        .find(|s| s.location == location)
        .ok_or_else(|| EmptyFailure(WireFailureKind::UnmodeledRouteLocation))?;
    match (shape.rule, effective.as_ref()) {
        (None, None) if shape.mode == "none" => Ok(PlanBodyValidation::Absent),
        (Some(_), Some(body)) => Ok(PlanBodyValidation::Json(ValidateRouteWire(
            operation, location, body, limits,
        )?)),
        (Some(_), None) => Err(EmptyFailure(WireFailureKind::MissingRouteBody)),
        _ => Err(EmptyFailure(WireFailureKind::UnmodeledRouteLocation)),
    }
}
#[cfg(test)]
mod Tests {
    use super::*;
    use serde_json::json;

    #[derive(Deserialize)]
    struct Fixture {
        operation: String,
        location: RouteWireLocation,
        minimum: Value,
        rich: Value,
    }
    #[derive(Deserialize)]
    struct Fixtures {
        rows: Vec<Fixture>,
    }
    fn Limits() -> WireValidationLimits {
        WireValidationLimits {
            maxDepth: 128,
            maxNodes: 100000,
            maxBytes: 16 * 1024 * 1024,
            maxRuleSteps: 2000000,
        }
    }

    #[test]
    fn AllCompletePinnedRouteLocationsValidateSourceDerivedExamples() {
        let fixture: Fixtures =
            serde_json::from_str(include_str!("../tests/fixtures/RouteWireFixtures.json")).unwrap();
        assert_eq!(fixture.rows.len(), 678);
        let catalog = GetCatalog().unwrap();
        assert_eq!(catalog.operations.len(), 429);
        let mut count = BTreeMap::new();
        for row in fixture.rows {
            let info = GetRouteWireInfo(&row.operation).unwrap();
            let shape = info
                .shapes
                .iter()
                .find(|shape| shape.location == row.location)
                .unwrap();
            assert!(shape.HasJsonRule());
            assert_eq!(shape.unsupportedRuleCount, 0);
            assert_eq!(shape.unmappedFieldCount, 0);
            for value in [&row.minimum, &row.rich] {
                assert_eq!(
                    ValidateRouteWire(&row.operation, row.location, value, Limits())
                        .unwrap_or_else(|error| panic!(
                            "{} {:?}: {error}",
                            row.operation, row.location
                        )),
                    WireValidation::Complete
                );
            }
            *count.entry(row.location).or_insert(0) += 1;
        }
        assert_eq!(
            count,
            BTreeMap::from([
                (RouteWireLocation::Body, 141),
                (RouteWireLocation::StreamingBody, 9),
                (RouteWireLocation::Query, 109),
                (RouteWireLocation::Result, 406),
                (RouteWireLocation::Event, 13)
            ])
        );
    }

    #[test]
    fn ExactProjectionKeepsPathParametersOutOfJsonAndQuery() {
        let op = "client.admin.organization.projects.api_keys.update";
        let info = GetRouteWireInfo(op).unwrap();
        assert_eq!(
            info.path,
            "/organization/projects/{project_id}/api_keys/{api_key_id}"
        );
        assert_eq!(info.method, "POST");
        assert_eq!(
            ValidateRouteWire(op, RouteWireLocation::Body, &json!({}), Limits()).unwrap(),
            WireValidation::Complete
        );
        assert_eq!(
            ValidateRouteWire(
                op,
                RouteWireLocation::Body,
                &json!({"project_id":"fixture"}),
                Limits()
            )
            .unwrap_err()
            .kind,
            WireFailureKind::UnknownRequestField
        );
        let op = "client.conversations.items.create";
        assert_eq!(
            ValidateRouteWire(op, RouteWireLocation::Query, &json!({}), Limits()).unwrap(),
            WireValidation::Complete
        );
        assert_eq!(
            ValidateRouteWire(op, RouteWireLocation::Body, &json!({}), Limits())
                .unwrap_err()
                .kind,
            WireFailureKind::MissingRequiredField
        );
        assert_eq!(
            ValidateRouteWire(op, RouteWireLocation::Body, &json!({"items":[]}), Limits()).unwrap(),
            WireValidation::Complete
        );
        assert_eq!(
            ValidateRouteWire(op, RouteWireLocation::Query, &json!({"items":[]}), Limits())
                .unwrap_err()
                .kind,
            WireFailureKind::UnknownRequestField
        );
    }

    #[test]
    fn StreamingBranchesAndOpaquePinnedBetaQueryRemainDistinct() {
        let op = "client.responses.create";
        assert!(
            ValidateRouteWire(
                op,
                RouteWireLocation::Body,
                &json!({"stream":true}),
                Limits()
            )
            .is_err()
        );
        assert!(
            ValidateRouteWire(
                op,
                RouteWireLocation::StreamingBody,
                &json!({"stream":false}),
                Limits()
            )
            .is_err()
        );
        assert_eq!(
            ValidateRouteWire(
                op,
                RouteWireLocation::StreamingBody,
                &json!({"stream":true}),
                Limits()
            )
            .unwrap(),
            WireValidation::Complete
        );
        let stable = GetRouteWireInfo("client.responses.input_items.list").unwrap();
        let beta = GetRouteWireInfo("client.beta.responses.input_items.list").unwrap();
        assert!(stable.fixedQuery.is_empty());
        assert_eq!(
            beta.fixedQuery,
            vec![("beta".to_owned(), "true".to_owned())]
        );
        assert_ne!(stable.path, beta.path);
    }

    #[test]
    fn ActualTypedPlansValidateBeforeOptionsAndDistinguishBeta() {
        let client = crate::Client::New(crate::Config::New("synthetic-fixture").unwrap()).unwrap();
        let valid: crate::IndexedResources::GenConversationsItemsCreateRequest =
            serde_json::from_value(json!({"items":[]})).unwrap();
        let plan = client
            .Conversations()
            .Items()
            .PrepareCreate("conversation/fixture", &valid)
            .unwrap();
        assert_eq!(
            ValidateIndexedPlanBody("client.conversations.items.create", &plan, Limits()).unwrap(),
            PlanBodyValidation::Json(WireValidation::Complete)
        );
        let invalid: crate::IndexedResources::GenConversationsItemsCreateRequest =
            serde_json::from_value(json!({"items":[{"type":"not-a-source-item"}]})).unwrap();
        let plan = client
            .Conversations()
            .Items()
            .PrepareCreate("conversation", &invalid)
            .unwrap();
        assert!(
            ValidateIndexedPlanBody("client.conversations.items.create", &plan, Limits()).is_err()
        );
        let query: crate::StrictStableResources::GenResponsesInputItemsListRequest =
            serde_json::from_value(json!({})).unwrap();
        let stable = client
            .StrictStable()
            .Responses()
            .InputItems()
            .PrepareList("response", &query)
            .unwrap();
        assert_eq!(
            ValidateIndexedPlanBody("client.responses.input_items.list", &stable, Limits())
                .unwrap(),
            PlanBodyValidation::Absent
        );
        assert_eq!(
            ValidateIndexedPlanBody("client.beta.responses.input_items.list", &stable, Limits())
                .unwrap_err()
                .kind,
            WireFailureKind::RoutePlanMismatch
        );
        let query: crate::IndexedResources::GenBetaResponsesInputItemsListRequest =
            serde_json::from_value(json!({})).unwrap();
        let beta = client
            .Beta()
            .Responses()
            .InputItems()
            .PrepareList("response", &query)
            .unwrap();
        assert_eq!(
            ValidateIndexedPlanBody("client.beta.responses.input_items.list", &beta, Limits())
                .unwrap(),
            PlanBodyValidation::Absent
        );
        assert_eq!(
            ValidateIndexedPlanBody("client.responses.input_items.list", &beta, Limits())
                .unwrap_err()
                .kind,
            WireFailureKind::RoutePlanMismatch
        );
    }
    #[test]
    fn BinaryAndAttachmentLocationsAreNotClaimedAsCompleteJson() {
        let content = "client.files.content";
        assert_eq!(
            ValidateRouteWire(content, RouteWireLocation::Result, &json!(null), Limits())
                .unwrap_err()
                .kind,
            WireFailureKind::UnmodeledRouteLocation
        );
        let op = "client.files.create";
        let info = GetRouteWireInfo(op).unwrap();
        assert!(info.multipart);
        assert_eq!(
            info.shapes
                .iter()
                .find(|shape| shape.location == RouteWireLocation::Body)
                .unwrap()
                .unsupportedRuleCount,
            1
        );
        assert!(matches!(
            ValidateRouteWire(
                op,
                RouteWireLocation::Body,
                &json!({"file":"synthetic-attachment","purpose":"assistants"}),
                Limits()
            )
            .unwrap(),
            WireValidation::Incomplete(_)
        ));
        assert_eq!(
            GetRouteWireInfo("client.unknown.operation")
                .unwrap_err()
                .kind,
            WireFailureKind::UnknownReference
        );
    }
}
