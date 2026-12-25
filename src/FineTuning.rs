use crate::Models::{BorrowPairs, CursorPage, Identified, Metadata, Optional};
use crate::VectorStores::NonCursorPage;
use crate::{Client, EncodeSegment, Error};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AutoSelection {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AutoValue<T> {
    Auto(AutoSelection),
    Value(T),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FineTuningHyperparameters {
    #[serde(rename = "batch_size", skip_serializing_if = "Option::is_none")]
    pub batchSize: Option<AutoValue<u64>>,
    #[serde(
        rename = "learning_rate_multiplier",
        skip_serializing_if = "Option::is_none"
    )]
    pub learningRateMultiplier: Option<AutoValue<Number>>,
    #[serde(rename = "n_epochs", skip_serializing_if = "Option::is_none")]
    pub nEpochs: Option<AutoValue<u64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beta: Option<AutoValue<Number>>,
    #[serde(rename = "compute_multiplier", skip_serializing_if = "Option::is_none")]
    pub computeMultiplier: Option<AutoValue<Number>>,
    #[serde(rename = "eval_interval", skip_serializing_if = "Option::is_none")]
    pub evalInterval: Option<AutoValue<u64>>,
    #[serde(rename = "eval_samples", skip_serializing_if = "Option::is_none")]
    pub evalSamples: Option<AutoValue<u64>>,
    #[serde(rename = "reasoning_effort", skip_serializing_if = "Option::is_none")]
    pub reasoningEffort: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StringCheckGrader {
    #[serde(rename = "type")]
    kind: StringCheckKind,
    pub name: String,
    pub input: String,
    pub reference: String,
    pub operation: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum StringCheckKind {
    #[serde(rename = "string_check")]
    StringCheck,
}

impl StringCheckGrader {
    pub fn New(
        name: impl Into<String>,
        input: impl Into<String>,
        reference: impl Into<String>,
        operation: impl Into<String>,
    ) -> Self {
        Self {
            kind: StringCheckKind::StringCheck,
            name: name.into(),
            input: input.into(),
            reference: reference.into(),
            operation: operation.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GraderConfig {
    StringCheck(StringCheckGrader),
    Raw(Value),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FineTuningMethodKind {
    Supervised,
    Dpo,
    Reinforcement,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct FineTuningMethodBlock {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<FineTuningHyperparameters>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReinforcementMethod {
    pub grader: GraderConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<FineTuningHyperparameters>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FineTuningMethod {
    #[serde(rename = "type")]
    pub kind: FineTuningMethodKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supervised: Option<FineTuningMethodBlock>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dpo: Option<FineTuningMethodBlock>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reinforcement: Option<ReinforcementMethod>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WandbConfig {
    pub project: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub entity: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum FineTuningIntegration {
    #[serde(rename = "wandb")]
    Wandb { wandb: WandbConfig },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FineTuningJobCreateRequest {
    pub model: String,
    #[serde(rename = "training_file")]
    pub trainingFile: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperparameters: Option<FineTuningHyperparameters>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub integrations: Optional<Vec<FineTuningIntegration>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<FineTuningMethod>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub seed: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub suffix: Optional<String>,
    #[serde(
        rename = "validation_file",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub validationFile: Optional<String>,
}

impl FineTuningJobCreateRequest {
    pub fn New(model: impl Into<String>, trainingFile: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            trainingFile: trainingFile.into(),
            hyperparameters: None,
            integrations: Optional::Missing,
            metadata: Optional::Missing,
            method: None,
            seed: Optional::Missing,
            suffix: Optional::Missing,
            validationFile: Optional::Missing,
        }
    }

    fn Body(&self) -> Result<Value, Error> {
        if self.model.trim().is_empty() || self.trainingFile.trim().is_empty() {
            return Err(Error::InvalidRequest(
                "Model and training file must not be empty".into(),
            ));
        }
        Ok(serde_json::to_value(self)?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FineTuningJobError {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub param: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FineTuningJob {
    pub id: String,
    pub object: String,
    pub model: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default)]
    pub error: Option<FineTuningJobError>,
    #[serde(rename = "fine_tuned_model", default)]
    pub fineTunedModel: Option<String>,
    #[serde(rename = "finished_at", default)]
    pub finishedAt: Option<i64>,
    pub hyperparameters: FineTuningHyperparameters,
    #[serde(rename = "organization_id")]
    pub organizationId: String,
    #[serde(rename = "result_files")]
    pub resultFiles: Vec<String>,
    pub seed: i64,
    pub status: String,
    #[serde(rename = "trained_tokens", default)]
    pub trainedTokens: Option<u64>,
    #[serde(rename = "training_file")]
    pub trainingFile: String,
    #[serde(rename = "validation_file", default)]
    pub validationFile: Option<String>,
    #[serde(rename = "estimated_finish", default)]
    pub estimatedFinish: Option<i64>,
    #[serde(default)]
    pub integrations: Option<Vec<FineTuningIntegration>>,
    #[serde(default)]
    pub metadata: Option<Metadata>,
    #[serde(default)]
    pub method: Option<FineTuningMethod>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for FineTuningJob {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct JobPageQuery {
    pub after: Option<String>,
    pub limit: Option<u32>,
}

impl JobPageQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(after) = &self.after {
            pairs.push(("after".into(), after.clone()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".into(), limit.to_string()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct FineTuningJobListQuery {
    pub page: JobPageQuery,
    pub metadata: Option<Metadata>,
}

impl FineTuningJobListQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = self.page.Pairs();
        if let Some(metadata) = &self.metadata {
            pairs.extend(
                metadata
                    .iter()
                    .map(|(key, value)| (format!("metadata[{key}]"), value.clone())),
            );
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FineTuningJobEvent {
    pub id: String,
    pub object: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub level: String,
    pub message: String,
    #[serde(default)]
    pub data: Option<Value>,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
impl Identified for FineTuningJobEvent {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CheckpointMetrics {
    #[serde(rename = "full_valid_loss", default)]
    pub fullValidLoss: Option<f64>,
    #[serde(rename = "full_valid_mean_token_accuracy", default)]
    pub fullValidMeanTokenAccuracy: Option<f64>,
    #[serde(default)]
    pub step: Option<f64>,
    #[serde(rename = "train_loss", default)]
    pub trainLoss: Option<f64>,
    #[serde(rename = "train_mean_token_accuracy", default)]
    pub trainMeanTokenAccuracy: Option<f64>,
    #[serde(rename = "valid_loss", default)]
    pub validLoss: Option<f64>,
    #[serde(rename = "valid_mean_token_accuracy", default)]
    pub validMeanTokenAccuracy: Option<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FineTuningJobCheckpoint {
    pub id: String,
    pub object: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "fine_tuned_model_checkpoint")]
    pub fineTunedModelCheckpoint: String,
    #[serde(rename = "fine_tuning_job_id")]
    pub fineTuningJobId: String,
    pub metrics: CheckpointMetrics,
    #[serde(rename = "step_number")]
    pub stepNumber: u64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}
impl Identified for FineTuningJobCheckpoint {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointPermission {
    pub id: String,
    pub object: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "project_id")]
    pub projectId: String,
}
impl Identified for CheckpointPermission {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointPermissionDeleted {
    pub id: String,
    pub object: String,
    pub deleted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PermissionRetrieveResponse {
    pub data: Vec<CheckpointPermission>,
    pub object: String,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(rename = "first_id", default)]
    pub firstId: Option<String>,
    #[serde(rename = "last_id", default)]
    pub lastId: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PermissionCursorPage {
    pub data: Vec<CheckpointPermission>,
    #[serde(default)]
    pub object: Option<String>,
    #[serde(rename = "has_more", default)]
    pub hasMore: Option<bool>,
    #[serde(rename = "first_id", default)]
    pub firstId: Option<String>,
    #[serde(rename = "last_id", default)]
    pub lastId: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl PermissionCursorPage {
    pub fn NextAfter(&self) -> Result<Option<&str>, Error> {
        if self.hasMore == Some(false) {
            return Ok(None);
        }
        let cursor = self.lastId.as_deref().filter(|id| !id.is_empty());
        if self.hasMore == Some(true) && (self.data.is_empty() || cursor.is_none()) {
            return Err(Error::Pagination(
                "Permission page has_more without data or last_id",
            ));
        }
        if self.data.is_empty() {
            return Ok(None);
        }
        Ok(cursor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermissionOrder {
    Ascending,
    Descending,
}
impl PermissionOrder {
    fn AsStr(self) -> &'static str {
        match self {
            Self::Ascending => "ascending",
            Self::Descending => "descending",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct PermissionQuery {
    pub page: JobPageQuery,
    pub order: Option<PermissionOrder>,
    pub projectId: Option<String>,
}
impl PermissionQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = self.page.Pairs();
        if let Some(order) = self.order {
            pairs.push(("order".into(), order.AsStr().into()));
        }
        if let Some(projectId) = &self.projectId {
            pairs.push(("project_id".into(), projectId.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraderRunRequest {
    pub grader: GraderConfig,
    #[serde(rename = "model_sample")]
    pub modelSample: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraderRunMetadata {
    pub errors: BTreeMap<String, Value>,
    #[serde(rename = "execution_time")]
    pub executionTime: f64,
    pub name: String,
    #[serde(rename = "sampled_model_name", default)]
    pub sampledModelName: Option<String>,
    pub scores: BTreeMap<String, Value>,
    #[serde(rename = "token_usage", default)]
    pub tokenUsage: Option<u64>,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraderRunResponse {
    pub metadata: GraderRunMetadata,
    #[serde(
        rename = "model_grader_token_usage_per_model",
        alias = "api_model_grader_token_usage_per_model"
    )]
    pub modelGraderTokenUsagePerModel: BTreeMap<String, Value>,
    pub reward: f64,
    #[serde(rename = "sub_rewards")]
    pub subRewards: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraderValidateResponse {
    #[serde(default)]
    pub grader: Option<GraderConfig>,
}

fn JobPath(jobId: &str) -> Result<String, Error> {
    Ok(format!("fine_tuning/jobs/{}", EncodeSegment(jobId)?))
}
fn PermissionPath(checkpointId: &str) -> Result<String, Error> {
    Ok(format!(
        "fine_tuning/checkpoints/{}/permissions",
        EncodeSegment(checkpointId)?
    ))
}

pub struct FineTuningResource<'a> {
    client: &'a Client,
}
impl Client {
    pub fn FineTuning(&self) -> FineTuningResource<'_> {
        FineTuningResource { client: self }
    }
}
impl FineTuningResource<'_> {
    pub fn Jobs(&self) -> FineTuningJobsResource<'_> {
        FineTuningJobsResource {
            client: self.client,
        }
    }
    pub fn CheckpointPermissions(&self) -> CheckpointPermissionsResource<'_> {
        CheckpointPermissionsResource {
            client: self.client,
        }
    }
    pub fn AlphaGraders(&self) -> AlphaGradersResource<'_> {
        AlphaGradersResource {
            client: self.client,
        }
    }
}

pub struct FineTuningJobsResource<'a> {
    client: &'a Client,
}
impl FineTuningJobsResource<'_> {
    pub fn Checkpoints(&self) -> FineTuningCheckpointsResource<'_> {
        FineTuningCheckpointsResource {
            client: self.client,
        }
    }

    pub async fn Create(
        &self,
        request: &FineTuningJobCreateRequest,
    ) -> Result<FineTuningJob, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.create");
        let body = request.Body()?;
        self.client
            .Request(Method::POST, "fine_tuning/jobs", &[], Some(&body))
            .await
    }
    pub async fn Retrieve(&self, jobId: &str) -> Result<FineTuningJob, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.retrieve");
        self.client
            .Request(Method::GET, &JobPath(jobId)?, &[], None)
            .await
    }
    pub async fn List(
        &self,
        query: &FineTuningJobListQuery,
    ) -> Result<CursorPage<FineTuningJob>, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.list");
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, "fine_tuning/jobs", &BorrowPairs(&pairs), None)
            .await
    }
    pub async fn Cancel(&self, jobId: &str) -> Result<FineTuningJob, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.cancel");
        let path = format!("{}/cancel", JobPath(jobId)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }
    pub async fn ListEvents(
        &self,
        jobId: &str,
        query: &JobPageQuery,
    ) -> Result<CursorPage<FineTuningJobEvent>, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.list_events");
        let pairs = query.Pairs();
        let path = format!("{}/events", JobPath(jobId)?);
        self.client
            .Request(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }
    pub async fn Pause(&self, jobId: &str) -> Result<FineTuningJob, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.pause");
        let path = format!("{}/pause", JobPath(jobId)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }
    pub async fn Resume(&self, jobId: &str) -> Result<FineTuningJob, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.resume");
        let path = format!("{}/resume", JobPath(jobId)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }
}

pub struct FineTuningCheckpointsResource<'a> {
    client: &'a Client,
}
impl FineTuningCheckpointsResource<'_> {
    pub async fn List(
        &self,
        jobId: &str,
        query: &JobPageQuery,
    ) -> Result<CursorPage<FineTuningJobCheckpoint>, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.jobs.checkpoints.list");
        let pairs = query.Pairs();
        let path = format!("{}/checkpoints", JobPath(jobId)?);
        self.client
            .Request(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }
}

pub struct CheckpointPermissionsResource<'a> {
    client: &'a Client,
}
impl CheckpointPermissionsResource<'_> {
    pub async fn Create(
        &self,
        checkpointId: &str,
        projectIds: &[String],
    ) -> Result<NonCursorPage<CheckpointPermission>, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.checkpoints.permissions.create");
        let body = json!({"project_ids":projectIds});
        self.client
            .Request(
                Method::POST,
                &PermissionPath(checkpointId)?,
                &[],
                Some(&body),
            )
            .await
    }
    pub async fn Retrieve(
        &self,
        checkpointId: &str,
        query: &PermissionQuery,
    ) -> Result<PermissionRetrieveResponse, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.checkpoints.permissions.retrieve");
        let pairs = query.Pairs();
        self.client
            .Request(
                Method::GET,
                &PermissionPath(checkpointId)?,
                &BorrowPairs(&pairs),
                None,
            )
            .await
    }
    pub async fn List(
        &self,
        checkpointId: &str,
        query: &PermissionQuery,
    ) -> Result<PermissionCursorPage, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.checkpoints.permissions.list");
        let pairs = query.Pairs();
        self.client
            .Request(
                Method::GET,
                &PermissionPath(checkpointId)?,
                &BorrowPairs(&pairs),
                None,
            )
            .await
    }
    pub async fn Delete(
        &self,
        checkpointId: &str,
        permissionId: &str,
    ) -> Result<CheckpointPermissionDeleted, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.checkpoints.permissions.delete");
        let path = format!(
            "{}/{}",
            PermissionPath(checkpointId)?,
            EncodeSegment(permissionId)?
        );
        self.client.Request(Method::DELETE, &path, &[], None).await
    }
}

pub struct AlphaGradersResource<'a> {
    client: &'a Client,
}
impl AlphaGradersResource<'_> {
    #[deprecated(note = "The pinned fine_tuning/alpha/graders endpoint is deprecated")]
    pub async fn Run(&self, request: &GraderRunRequest) -> Result<GraderRunResponse, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.alpha.graders.run");
        let body = serde_json::to_value(request)?;
        self.client
            .Request(
                Method::POST,
                "fine_tuning/alpha/graders/run",
                &[],
                Some(&body),
            )
            .await
    }
    #[deprecated(note = "The pinned fine_tuning/alpha/graders endpoint is deprecated")]
    pub async fn Validate(&self, grader: &GraderConfig) -> Result<GraderValidateResponse, Error> {
        self.client
            .ReportDeprecation("client.fine_tuning.alpha.graders.validate");
        let body = json!({"grader":grader});
        self.client
            .Request(
                Method::POST,
                "fine_tuning/alpha/graders/validate",
                &[],
                Some(&body),
            )
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;

    #[test]
    fn FineTuningAutoAndNullWireAliases() -> Result<(), Error> {
        let request = FineTuningJobCreateRequest {
            hyperparameters: Some(FineTuningHyperparameters {
                batchSize: Some(AutoValue::Auto(AutoSelection::Auto)),
                nEpochs: Some(AutoValue::Value(3)),
                ..FineTuningHyperparameters::default()
            }),
            validationFile: Optional::Null,
            metadata: Optional::Null,
            seed: Optional::Value(0),
            ..FineTuningJobCreateRequest::New("fixture", "file_fixture")
        };
        assert_eq!(
            request.Body()?,
            json!({"model":"fixture","training_file":"file_fixture",
            "hyperparameters":{"batch_size":"auto","n_epochs":3},"validation_file":null,"metadata":null,"seed":0})
        );
        Ok(())
    }

    #[test]
    fn PermissionPaginationUsesOpaqueLastId() -> Result<(), Error> {
        let mut page: PermissionCursorPage =
            serde_json::from_value(json!({"has_more":true,"last_id":"opaque","data":[
                {"id":"perm","object":"checkpoint.permission","created_at":1,"project_id":"project"}
            ]}))?;
        assert_eq!(page.NextAfter()?, Some("opaque"));
        page.hasMore = Some(false);
        assert_eq!(page.NextAfter()?, None);
        page.hasMore = Some(true);
        page.lastId = None;
        assert!(page.NextAfter().is_err());
        Ok(())
    }

    #[test]
    fn GraderTokenUsageUsesPinnedWireAlias() -> Result<(), serde_json::Error> {
        let response: GraderRunResponse = serde_json::from_value(json!({
            "metadata":{"errors":{},"execution_time":1.0,"name":"fixture","scores":{},"type":"string_check"},
            "model_grader_token_usage_per_model":{"fixture":{"total_tokens":2}},"reward":1.0,"sub_rewards":{}
        }))?;
        assert_eq!(
            response.modelGraderTokenUsagePerModel["fixture"]["total_tokens"],
            2
        );
        let wire = serde_json::to_value(response)?;
        assert!(wire.get("model_grader_token_usage_per_model").is_some());
        assert!(wire.get("api_model_grader_token_usage_per_model").is_none());
        Ok(())
    }
}
