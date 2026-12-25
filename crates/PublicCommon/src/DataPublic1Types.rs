// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAwsExternalStorageProviderTypeLiteral {
    #[serde(rename = "aws")]
    Aws,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationAzureExternalStorageProviderTypeLiteral {
    #[serde(rename = "azure")]
    Azure,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationCustomEndpointProviderTypeLiteral {
    #[serde(rename = "custom_endpoint")]
    CustomEndpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationGcpExternalStorageProviderTypeLiteral {
    #[serde(rename = "gcp")]
    Gcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenAdminOrganizationOciExternalStorageProviderTypeLiteral {
    #[serde(rename = "oci")]
    Oci,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenChatChatCompletionFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReferenceTypeLiteral {
    #[serde(rename = "item_reference")]
    ItemReference,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplateTypeLiteral {
    #[serde(rename = "template")]
    Template,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceSamplingParamsReasoningEffortValueLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "minimal")]
    Minimal,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "xhigh")]
    Xhigh,
    #[serde(rename = "max")]
    Max,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContentTypeLiteral {
    #[serde(rename = "file_content")]
    FileContent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceSourceFileIDTypeLiteral {
    #[serde(rename = "file_id")]
    FileId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletionsTypeLiteral {
    #[serde(rename = "stored_completions")]
    StoredCompletions,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceTypeLiteral {
    #[serde(rename = "completions")]
    Completions,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalJSONLRunDataSourceTypeLiteral {
    #[serde(rename = "jsonl")]
    Jsonl,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalJsonlRunDataSourceSourceFileContentTypeLiteral {
    #[serde(rename = "file_content")]
    FileContent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenEvalsCreateEvalJsonlRunDataSourceSourceFileIDTypeLiteral {
    #[serde(rename = "file_id")]
    FileId,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionListResponseObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral {
    #[serde(rename = "checkpoint.permission")]
    CheckpointPermission,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningDpoHyperparametersBatchSizeArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningDpoHyperparametersBetaArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningDpoHyperparametersLearningRateMultiplierArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningDpoHyperparametersNEpochsArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobEventLevelLiteral {
    #[serde(rename = "info")]
    Info,
    #[serde(rename = "warn")]
    Warn,
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobEventObjectLiteral {
    #[serde(rename = "fine_tuning.job.event")]
    FineTuningJobEvent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobEventTypeLiteral {
    #[serde(rename = "message")]
    Message,
    #[serde(rename = "metrics")]
    Metrics,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal {
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobMethodTypeLiteral {
    #[serde(rename = "supervised")]
    Supervised,
    #[serde(rename = "dpo")]
    Dpo,
    #[serde(rename = "reinforcement")]
    Reinforcement,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobObjectLiteral {
    #[serde(rename = "fine_tuning.job")]
    FineTuningJob,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobStatusLiteral {
    #[serde(rename = "validating_files")]
    ValidatingFiles,
    #[serde(rename = "queued")]
    Queued,
    #[serde(rename = "running")]
    Running,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral {
    #[serde(rename = "wandb")]
    Wandb,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningJobsFineTuningJobCheckpointObjectLiteral {
    #[serde(rename = "fine_tuning.job.checkpoint")]
    FineTuningJobCheckpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenFineTuningReinforcementHyperparametersReasoningEffortLiteral {
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersLabelModelGraderInputRoleLiteral {
    #[serde(rename = "user")]
    User,
    #[serde(rename = "assistant")]
    Assistant,
    #[serde(rename = "system")]
    System,
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersLabelModelGraderInputTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersLabelModelGraderTypeLiteral {
    #[serde(rename = "label_model")]
    LabelModel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersMultiGraderTypeLiteral {
    #[serde(rename = "multi")]
    Multi,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersPythonGraderTypeLiteral {
    #[serde(rename = "python")]
    Python,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersScoreModelGraderTypeLiteral {
    #[serde(rename = "score_model")]
    ScoreModel,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersStringCheckGraderOperationLiteral {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "like")]
    Like,
    #[serde(rename = "ilike")]
    Ilike,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersStringCheckGraderTypeLiteral {
    #[serde(rename = "string_check")]
    StringCheck,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersTextSimilarityGraderEvaluationMetricLiteral {
    #[serde(rename = "cosine")]
    Cosine,
    #[serde(rename = "fuzzy_match")]
    FuzzyMatch,
    #[serde(rename = "bleu")]
    Bleu,
    #[serde(rename = "gleu")]
    Gleu,
    #[serde(rename = "meteor")]
    Meteor,
    #[serde(rename = "rouge_1")]
    Rouge1,
    #[serde(rename = "rouge_2")]
    Rouge2,
    #[serde(rename = "rouge_3")]
    Rouge3,
    #[serde(rename = "rouge_4")]
    Rouge4,
    #[serde(rename = "rouge_5")]
    Rouge5,
    #[serde(rename = "rouge_l")]
    RougeL,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenGradersTextSimilarityGraderTypeLiteral {
    #[serde(rename = "text_similarity")]
    TextSimilarity,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenOtherFileChunkingStrategyObjectTypeLiteral {
    #[serde(rename = "other")]
    Other,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenStaticFileChunkingStrategyObjectTypeLiteral {
    #[serde(rename = "static")]
    Static,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileBatchObjectLiteral {
    #[serde(rename = "vector_store.files_batch")]
    VectorStoreFilesBatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileBatchStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileDeletedObjectLiteral {
    #[serde(rename = "vector_store.file.deleted")]
    VectorStoreFileDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileLastErrorCodeLiteral {
    #[serde(rename = "server_error")]
    ServerError,
    #[serde(rename = "unsupported_file")]
    UnsupportedFile,
    #[serde(rename = "invalid_file")]
    InvalidFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileObjectLiteral {
    #[serde(rename = "vector_store.file")]
    VectorStoreFile,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenVectorStoresVectorStoreFileStatusLiteral {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "cancelled")]
    Cancelled,
    #[serde(rename = "failed")]
    Failed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksWebhookEndpointListObjectLiteral {
    #[serde(rename = "list")]
    List,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenWebhooksWebhookEndpointObjectLiteral {
    #[serde(rename = "webhook_endpoint")]
    WebhookEndpoint,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicAdminOrganizationProjectResidencyLiteral {
    #[serde(rename = "GLOBAL")]
    GLOBAL,
    #[serde(rename = "US_STORAGE_PROCESSING")]
    USSTORAGEPROCESSING,
    #[serde(rename = "EU_STORAGE_PROCESSING")]
    EUSTORAGEPROCESSING,
    #[serde(rename = "JP_STORAGE")]
    JPSTORAGE,
    #[serde(rename = "JP_STORAGE_PROCESSING")]
    JPSTORAGEPROCESSING,
    #[serde(rename = "KR_STORAGE")]
    KRSTORAGE,
    #[serde(rename = "CA_STORAGE")]
    CASTORAGE,
    #[serde(rename = "SG_STORAGE")]
    SGSTORAGE,
    #[serde(rename = "IN_STORAGE")]
    INSTORAGE,
    #[serde(rename = "IN_STORAGE_PROCESSING")]
    INSTORAGEPROCESSING,
    #[serde(rename = "AU_STORAGE")]
    AUSTORAGE,
    #[serde(rename = "AU_STORAGE_PROCESSING")]
    AUSTORAGEPROCESSING,
    #[serde(rename = "GB_STORAGE")]
    GBSTORAGE,
    #[serde(rename = "AE_STORAGE")]
    AESTORAGE,
    #[serde(rename = "AE_STORAGE_PROCESSING")]
    AESTORAGEPROCESSING,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicAdminOrganizationProjectsProjectOptionalServiceTierLiteral {
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "fast")]
    Fast,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

fn PreservesUnionInput(actual: &Value, expected: &Value) -> bool {
    if actual == expected {
        return true;
    }
    match (actual, expected) {
        (Value::Object(a), Value::Object(e)) => e
            .iter()
            .all(|(k, v)| a.get(k).is_some_and(|item| PreservesUnionInput(item, v))),
        (Value::Array(a), Value::Array(e)) => {
            a.len() == e.len() && a.iter().zip(e).all(|(a, e)| PreservesUnionInput(a, e))
        }
        (Value::Number(a), Value::Number(b)) => {
            let (integer, float) = if a.is_f64() && !b.is_f64() {
                (b, a)
            } else if b.is_f64() && !a.is_f64() {
                (a, b)
            } else {
                return false;
            };
            let exact = integer
                .as_i64()
                .map(i128::from)
                .or_else(|| integer.as_u64().map(i128::from));
            exact.is_some_and(|n| {
                n.unsigned_abs() <= 9_007_199_254_740_992 && float.as_f64() == Some(n as f64)
            })
        }
        _ => false,
    }
}
fn TryUnionInput<T: serde::de::DeserializeOwned + Serialize>(value: &Value) -> Option<T> {
    let typed = serde_json::from_value::<T>(value.clone()).ok()?;
    let wire = serde_json::to_value(&typed).ok()?;
    PreservesUnionInput(&wire, value).then_some(typed)
}
#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesUnion {
    Alternative1(Box<GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplate>),
    Alternative2(Box<GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReference>),
}

impl<'de> Deserialize<'de> for GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplate>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReference>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenEvalsCreateEvalCompletionsRunDataSourceSourceUnion {
    Alternative1(Box<GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContent>),
    Alternative2(Box<GenEvalsCreateEvalCompletionsRunDataSourceSourceFileID>),
    Alternative3(Box<GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletions>),
}

impl<'de> Deserialize<'de> for GenEvalsCreateEvalCompletionsRunDataSourceSourceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            Box<GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContent>,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenEvalsCreateEvalCompletionsRunDataSourceSourceFileID>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletions>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenEvalsCreateEvalJSONLRunDataSourceSourceUnion {
    Alternative1(Box<GenEvalsCreateEvalJsonlRunDataSourceSourceFileContent>),
    Alternative2(Box<GenEvalsCreateEvalJsonlRunDataSourceSourceFileID>),
}

impl<'de> Deserialize<'de> for GenEvalsCreateEvalJSONLRunDataSourceSourceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<Box<GenEvalsCreateEvalJsonlRunDataSourceSourceFileContent>>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenEvalsCreateEvalJsonlRunDataSourceSourceFileID>>(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningAlphaGraderValidateResponseGraderUnion {
    Alternative1(Box<GenGradersStringCheckGrader>),
    Alternative2(Box<GenGradersTextSimilarityGrader>),
    Alternative3(Box<GenGradersPythonGrader>),
    Alternative4(Box<GenGradersScoreModelGrader>),
    Alternative5(Box<GenGradersMultiGrader>),
}

impl<'de> Deserialize<'de> for GenFineTuningAlphaGraderValidateResponseGraderUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenGradersStringCheckGrader>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenGradersTextSimilarityGrader>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenGradersPythonGrader>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenGradersScoreModelGrader>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenGradersMultiGrader>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningDpoHyperparametersBatchSizeUnion {
    Alternative1(GenFineTuningDpoHyperparametersBatchSizeArm0Literal),
    Alternative2(i64),
}

impl<'de> Deserialize<'de> for GenFineTuningDpoHyperparametersBatchSizeUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenFineTuningDpoHyperparametersBatchSizeArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningDpoHyperparametersBetaUnion {
    Alternative1(GenFineTuningDpoHyperparametersBetaArm0Literal),
    Alternative2(f64),
}

impl<'de> Deserialize<'de> for GenFineTuningDpoHyperparametersBetaUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<GenFineTuningDpoHyperparametersBetaArm0Literal>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningDpoHyperparametersLearningRateMultiplierUnion {
    Alternative1(GenFineTuningDpoHyperparametersLearningRateMultiplierArm0Literal),
    Alternative2(f64),
}

impl<'de> Deserialize<'de> for GenFineTuningDpoHyperparametersLearningRateMultiplierUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            GenFineTuningDpoHyperparametersLearningRateMultiplierArm0Literal,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningDpoHyperparametersNEpochsUnion {
    Alternative1(GenFineTuningDpoHyperparametersNEpochsArm0Literal),
    Alternative2(i64),
}

impl<'de> Deserialize<'de> for GenFineTuningDpoHyperparametersNEpochsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<GenFineTuningDpoHyperparametersNEpochsArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningFineTuningJobHyperparametersBatchSizeUnion {
    Alternative1(GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal),
    Alternative2(i64),
}

impl<'de> Deserialize<'de> for GenFineTuningFineTuningJobHyperparametersBatchSizeUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion {
    Alternative1(GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal),
    Alternative2(f64),
}

impl<'de> Deserialize<'de>
    for GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion
{
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<
            GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal,
        >(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenFineTuningFineTuningJobHyperparametersNEpochsUnion {
    Alternative1(GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal),
    Alternative2(i64),
}

impl<'de> Deserialize<'de> for GenFineTuningFineTuningJobHyperparametersNEpochsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<i64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenVectorStoresVectorStoreFileAttributesEntryUnion {
    Alternative1(String),
    Alternative2(f64),
    Alternative3(bool),
}

impl<'de> Deserialize<'de> for GenVectorStoresVectorStoreFileAttributesEntryUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<f64>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<bool>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenVectorStoresVectorStoreFileChunkingStrategyUnion {
    Alternative1(Box<GenStaticFileChunkingStrategyObject>),
    Alternative2(Box<GenOtherFileChunkingStrategyObject>),
}

impl<'de> Deserialize<'de> for GenVectorStoresVectorStoreFileChunkingStrategyUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenStaticFileChunkingStrategyObject>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenOtherFileChunkingStrategyObject>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAwsExternalStorageProvider {
    #[serde(rename = "account_id")]
    pub accountId: String,
    pub bucket: String,
    #[serde(rename = "external_id")]
    pub externalId: String,
    pub region: String,
    #[serde(rename = "role_arn")]
    pub roleArn: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationAwsExternalStorageProviderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationAzureExternalStorageProvider {
    #[serde(rename = "account_name")]
    pub accountName: String,
    pub container: String,
    pub region: String,
    #[serde(rename = "resource_group")]
    pub resourceGroup: String,
    #[serde(rename = "subscription_id")]
    pub subscriptionId: String,
    #[serde(rename = "tenant_id")]
    pub tenantId: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationAzureExternalStorageProviderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationCustomEndpointProvider {
    #[serde(rename = "endpoint_url")]
    pub endpointUrl: String,
    #[serde(rename = "signing_secret_hint")]
    pub signingSecretHint: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationCustomEndpointProviderTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "signing_secret"
    )]
    pub signingSecret: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationGcpExternalStorageProvider {
    pub audience: String,
    pub bucket: String,
    pub region: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationGcpExternalStorageProviderTypeLiteral,
    #[serde(rename = "workload_identity_pool_id")]
    pub workloadIdentityPoolId: String,
    #[serde(rename = "workload_identity_project_number")]
    pub workloadIdentityProjectNumber: String,
    #[serde(rename = "workload_identity_provider_id")]
    pub workloadIdentityProviderId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenAdminOrganizationOciExternalStorageProvider {
    pub bucket: String,
    pub region: String,
    #[serde(rename = "tenancy_ocid")]
    pub tenancyOcid: String,
    #[serde(rename = "type")]
    pub wireType: GenAdminOrganizationOciExternalStorageProviderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenChatChatCompletionFunctionTool {
    pub function: Value,
    #[serde(rename = "type")]
    pub wireType: GenChatChatCompletionFunctionToolTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSource {
    pub source: GenEvalsCreateEvalCompletionsRunDataSourceSourceUnion,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalCompletionsRunDataSourceTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "input_messages"
    )]
    pub inputMessages: Optional<GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sampling_params"
    )]
    pub samplingParams: Optional<Box<GenEvalsCreateEvalCompletionsRunDataSourceSamplingParams>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReference {
    #[serde(rename = "item_reference")]
    pub itemReference: String,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReferenceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplate {
    pub template: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplateTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSourceSamplingParams {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_completion_tokens"
    )]
    pub maxCompletionTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort: Optional<
        Option<GenEvalsCreateEvalCompletionsRunDataSourceSamplingParamsReasoningEffortValueLiteral>,
    >,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_format"
    )]
    pub responseFormat: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub seed: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub temperature: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Box<GenChatChatCompletionFunctionTool>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "top_p")]
    pub topP: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContent {
    pub content: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSourceSourceFileID {
    pub id: String,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalCompletionsRunDataSourceSourceFileIDTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletions {
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletionsTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_after"
    )]
    pub createdAfter: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "created_before"
    )]
    pub createdBefore: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub limit: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalJSONLRunDataSource {
    pub source: GenEvalsCreateEvalJSONLRunDataSourceSourceUnion,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalJSONLRunDataSourceTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalJsonlRunDataSourceSourceFileContent {
    pub content: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalJsonlRunDataSourceSourceFileContentTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenEvalsCreateEvalJsonlRunDataSourceSourceFileID {
    pub id: String,
    #[serde(rename = "type")]
    pub wireType: GenEvalsCreateEvalJsonlRunDataSourceSourceFileIDTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderRunResponse {
    pub metadata: Box<GenFineTuningAlphaGraderRunResponseMetadata>,
    #[serde(rename = "model_grader_token_usage_per_model")]
    pub apiModelGraderTokenUsagePerModel: BTreeMap<String, Value>,
    pub reward: f64,
    #[serde(rename = "sub_rewards")]
    pub subRewards: BTreeMap<String, Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderRunResponseMetadata {
    pub errors: Box<GenFineTuningAlphaGraderRunResponseMetadataErrors>,
    #[serde(rename = "execution_time")]
    pub executionTime: f64,
    pub name: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sampled_model_name"
    )]
    pub sampledModelName: Optional<String>,
    pub scores: BTreeMap<String, Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "token_usage"
    )]
    pub tokenUsage: Optional<i64>,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderRunResponseMetadataErrors {
    #[serde(rename = "formula_parse_error")]
    pub formulaParseError: bool,
    #[serde(rename = "invalid_variable_error")]
    pub invalidVariableError: bool,
    #[serde(rename = "model_grader_parse_error")]
    pub apiModelGraderParseError: bool,
    #[serde(rename = "model_grader_refusal_error")]
    pub apiModelGraderRefusalError: bool,
    #[serde(rename = "model_grader_server_error")]
    pub apiModelGraderServerError: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "model_grader_server_error_details"
    )]
    pub apiModelGraderServerErrorDetails: Optional<String>,
    #[serde(rename = "other_error")]
    pub otherError: bool,
    #[serde(rename = "python_grader_runtime_error")]
    pub pythonGraderRuntimeError: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "python_grader_runtime_error_details"
    )]
    pub pythonGraderRuntimeErrorDetails: Optional<String>,
    #[serde(rename = "python_grader_server_error")]
    pub pythonGraderServerError: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "python_grader_server_error_type"
    )]
    pub pythonGraderServerErrorType: Optional<String>,
    #[serde(rename = "sample_parse_error")]
    pub sampleParseError: bool,
    #[serde(rename = "truncated_observation_error")]
    pub truncatedObservationError: bool,
    #[serde(rename = "unresponsive_reward_error")]
    pub unresponsiveRewardError: bool,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningAlphaGraderValidateResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub grader: Optional<GenFineTuningAlphaGraderValidateResponseGraderUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionCreateResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionDeleteResponse {
    pub id: String,
    pub deleted: bool,
    pub object: GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionListResponse {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenFineTuningCheckpointsPermissionListResponseObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionRetrieveResponse {
    pub data: Vec<Box<GenFineTuningCheckpointsPermissionRetrieveResponseData>>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    pub object: GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "first_id"
    )]
    pub firstId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_id"
    )]
    pub lastId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningCheckpointsPermissionRetrieveResponseData {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub object: GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral,
    #[serde(rename = "project_id")]
    pub projectId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningDpoHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<GenFineTuningDpoHyperparametersBatchSizeUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub beta: Optional<GenFineTuningDpoHyperparametersBetaUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier:
        Optional<GenFineTuningDpoHyperparametersLearningRateMultiplierUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<GenFineTuningDpoHyperparametersNEpochsUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningDpoMethod {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub hyperparameters: Optional<Box<GenFineTuningDpoHyperparameters>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJob {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub error: Optional<Box<GenFineTuningFineTuningJobError>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "fine_tuned_model"
    )]
    pub fineTunedModel: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "finished_at"
    )]
    pub finishedAt: Optional<i64>,
    pub hyperparameters: Box<GenFineTuningFineTuningJobHyperparameters>,
    pub model: String,
    pub object: GenFineTuningFineTuningJobObjectLiteral,
    #[serde(rename = "organization_id")]
    pub organizationId: String,
    #[serde(rename = "result_files")]
    pub resultFiles: Vec<String>,
    pub seed: i64,
    pub status: GenFineTuningFineTuningJobStatusLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "trained_tokens"
    )]
    pub trainedTokens: Optional<i64>,
    #[serde(rename = "training_file")]
    pub trainingFile: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "validation_file"
    )]
    pub validationFile: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "estimated_finish"
    )]
    pub estimatedFinish: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub integrations: Optional<Vec<Box<GenFineTuningFineTuningJobWandbIntegrationObject>>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<BTreeMap<String, String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub method: Optional<Box<GenFineTuningFineTuningJobMethod>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobError {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobEvent {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    pub level: GenFineTuningFineTuningJobEventLevelLiteral,
    pub message: String,
    pub object: GenFineTuningFineTuningJobEventObjectLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub data: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenFineTuningFineTuningJobEventTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<GenFineTuningFineTuningJobHyperparametersBatchSizeUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier:
        Optional<GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<GenFineTuningFineTuningJobHyperparametersNEpochsUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobMethod {
    #[serde(rename = "type")]
    pub wireType: GenFineTuningFineTuningJobMethodTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub dpo: Optional<Box<GenFineTuningDpoMethod>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reinforcement: Optional<Box<GenFineTuningReinforcementMethod>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub supervised: Optional<Box<GenFineTuningSupervisedMethod>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobWandbIntegration {
    pub project: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub entity: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tags: Optional<Vec<String>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningFineTuningJobWandbIntegrationObject {
    #[serde(rename = "type")]
    pub wireType: GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral,
    pub wandb: Box<GenFineTuningFineTuningJobWandbIntegration>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsFineTuningJobCheckpoint {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "fine_tuned_model_checkpoint")]
    pub fineTunedModelCheckpoint: String,
    #[serde(rename = "fine_tuning_job_id")]
    pub fineTuningJobId: String,
    pub metrics: Box<GenFineTuningJobsFineTuningJobCheckpointMetrics>,
    pub object: GenFineTuningJobsFineTuningJobCheckpointObjectLiteral,
    #[serde(rename = "step_number")]
    pub stepNumber: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningJobsFineTuningJobCheckpointMetrics {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "full_valid_loss"
    )]
    pub fullValidLoss: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "full_valid_mean_token_accuracy"
    )]
    pub fullValidMeanTokenAccuracy: Optional<f64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub step: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "train_loss"
    )]
    pub trainLoss: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "train_mean_token_accuracy"
    )]
    pub trainMeanTokenAccuracy: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_loss"
    )]
    pub validLoss: Optional<f64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "valid_mean_token_accuracy"
    )]
    pub validMeanTokenAccuracy: Optional<f64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningReinforcementHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "compute_multiplier"
    )]
    pub computeMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "eval_interval"
    )]
    pub evalInterval: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "eval_samples"
    )]
    pub evalSamples: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "reasoning_effort"
    )]
    pub reasoningEffort: Optional<GenFineTuningReinforcementHyperparametersReasoningEffortLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningReinforcementMethod {
    pub grader: Value,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub hyperparameters: Optional<Box<GenFineTuningReinforcementHyperparameters>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningSupervisedHyperparameters {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "batch_size"
    )]
    pub batchSize: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "learning_rate_multiplier"
    )]
    pub learningRateMultiplier: Optional<Value>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "n_epochs"
    )]
    pub nEpochs: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenFineTuningSupervisedMethod {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub hyperparameters: Optional<Box<GenFineTuningSupervisedHyperparameters>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersLabelModelGrader {
    pub input: Vec<Box<GenGradersLabelModelGraderInput>>,
    pub labels: Vec<String>,
    pub model: String,
    pub name: String,
    #[serde(rename = "passing_labels")]
    pub passingLabels: Vec<String>,
    #[serde(rename = "type")]
    pub wireType: GenGradersLabelModelGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersLabelModelGraderInput {
    pub content: Value,
    pub role: GenGradersLabelModelGraderInputRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenGradersLabelModelGraderInputTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersMultiGrader {
    #[serde(rename = "calculate_output")]
    pub calculateOutput: String,
    pub graders: Value,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersMultiGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersPythonGrader {
    pub name: String,
    pub source: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersPythonGraderTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "image_tag"
    )]
    pub imageTag: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersScoreModelGrader {
    pub input: Vec<Value>,
    pub model: String,
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersScoreModelGraderTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub range: Optional<Vec<f64>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "sampling_params"
    )]
    pub samplingParams: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersStringCheckGrader {
    pub input: String,
    pub name: String,
    pub operation: GenGradersStringCheckGraderOperationLiteral,
    pub reference: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersStringCheckGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenGradersTextSimilarityGrader {
    #[serde(rename = "evaluation_metric")]
    pub evaluationMetric: GenGradersTextSimilarityGraderEvaluationMetricLiteral,
    pub input: String,
    pub name: String,
    pub reference: String,
    #[serde(rename = "type")]
    pub wireType: GenGradersTextSimilarityGraderTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenOtherFileChunkingStrategyObject {
    #[serde(rename = "type")]
    pub wireType: GenOtherFileChunkingStrategyObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenStaticFileChunkingStrategyObject {
    #[serde(rename = "static")]
    pub wireStatic: Value,
    #[serde(rename = "type")]
    pub wireType: GenStaticFileChunkingStrategyObjectTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresFileContentResponse {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFile {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_error"
    )]
    pub lastError: Optional<Box<GenVectorStoresVectorStoreFileLastError>>,
    pub object: GenVectorStoresVectorStoreFileObjectLiteral,
    pub status: GenVectorStoresVectorStoreFileStatusLiteral,
    #[serde(rename = "usage_bytes")]
    pub usageBytes: i64,
    #[serde(rename = "vector_store_id")]
    pub vectorStoreId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<BTreeMap<String, GenVectorStoresVectorStoreFileAttributesEntryUnion>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "chunking_strategy"
    )]
    pub chunkingStrategy: Optional<GenVectorStoresVectorStoreFileChunkingStrategyUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileBatch {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "file_counts")]
    pub fileCounts: Box<GenVectorStoresVectorStoreFileBatchFileCounts>,
    pub object: GenVectorStoresVectorStoreFileBatchObjectLiteral,
    pub status: GenVectorStoresVectorStoreFileBatchStatusLiteral,
    #[serde(rename = "vector_store_id")]
    pub vectorStoreId: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileBatchFileCounts {
    pub cancelled: i64,
    pub completed: i64,
    pub failed: i64,
    #[serde(rename = "in_progress")]
    pub inProgress: i64,
    pub total: i64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: GenVectorStoresVectorStoreFileDeletedObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenVectorStoresVectorStoreFileLastError {
    pub code: GenVectorStoresVectorStoreFileLastErrorCodeLiteral,
    pub message: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksWebhookEndpoint {
    pub id: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "event_types")]
    pub eventTypes: Vec<String>,
    pub name: String,
    pub object: GenWebhooksWebhookEndpointObjectLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "signing_secret_hint"
    )]
    pub signingSecretHint: Optional<String>,
    pub url: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "updated_at"
    )]
    pub updatedAt: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenWebhooksWebhookEndpointList {
    pub data: Vec<Box<GenWebhooksWebhookEndpoint>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "first_id"
    )]
    pub firstId: Optional<String>,
    #[serde(rename = "has_more")]
    pub hasMore: bool,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "last_id"
    )]
    pub lastId: Optional<String>,
    pub object: GenWebhooksWebhookEndpointListObjectLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicAdminOrganizationCostQuantityUnit = String;
pub type PublicAdminOrganizationProjectResidency = PublicAdminOrganizationProjectResidencyLiteral;
pub type PublicAdminOrganizationProjectsProjectOptionalServiceTier =
    PublicAdminOrganizationProjectsProjectOptionalServiceTierLiteral;
pub type PublicFineTuningFineTuningJobIntegration =
    Box<GenFineTuningFineTuningJobWandbIntegrationObject>;
pub type PublicGradersGraderInputs = Vec<Value>;
impl std::fmt::Debug for GenAdminOrganizationAwsExternalStorageProvider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAwsExternalStorageProvider { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAwsExternalStorageProviderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAwsExternalStorageProviderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAzureExternalStorageProvider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAzureExternalStorageProvider { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationAzureExternalStorageProviderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationAzureExternalStorageProviderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCustomEndpointProvider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCustomEndpointProvider { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationCustomEndpointProviderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationCustomEndpointProviderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGcpExternalStorageProvider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGcpExternalStorageProvider { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationGcpExternalStorageProviderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationGcpExternalStorageProviderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOciExternalStorageProvider {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOciExternalStorageProvider { .. }")
    }
}
impl std::fmt::Debug for GenAdminOrganizationOciExternalStorageProviderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenAdminOrganizationOciExternalStorageProviderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenChatChatCompletionFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenChatChatCompletionFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSource { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReference {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReference { .. }")
    }
}
impl std::fmt::Debug
    for GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReferenceTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesItemReferenceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplate { .. }")
    }
}
impl std::fmt::Debug
    for GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplateTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesTemplateTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceInputMessagesUnion { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSamplingParams {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSamplingParams { .. }")
    }
}
impl std::fmt::Debug
    for GenEvalsCreateEvalCompletionsRunDataSourceSamplingParamsReasoningEffortValueLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSamplingParamsReasoningEffortValueLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContent { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenEvalsCreateEvalCompletionsRunDataSourceSourceFileContentTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSourceFileID {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSourceFileID { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSourceFileIDTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSourceFileIDTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletions { .. }")
    }
}
impl std::fmt::Debug
    for GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletionsTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenEvalsCreateEvalCompletionsRunDataSourceSourceStoredCompletionsTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceSourceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceSourceUnion { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalCompletionsRunDataSourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalCompletionsRunDataSourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJSONLRunDataSource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJSONLRunDataSource { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJSONLRunDataSourceSourceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJSONLRunDataSourceSourceUnion { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJSONLRunDataSourceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJSONLRunDataSourceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJsonlRunDataSourceSourceFileContent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJsonlRunDataSourceSourceFileContent { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJsonlRunDataSourceSourceFileContentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJsonlRunDataSourceSourceFileContentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJsonlRunDataSourceSourceFileID {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJsonlRunDataSourceSourceFileID { .. }")
    }
}
impl std::fmt::Debug for GenEvalsCreateEvalJsonlRunDataSourceSourceFileIDTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenEvalsCreateEvalJsonlRunDataSourceSourceFileIDTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderRunResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderRunResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderRunResponseMetadata {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderRunResponseMetadata { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderRunResponseMetadataErrors {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderRunResponseMetadataErrors { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderValidateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderValidateResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningAlphaGraderValidateResponseGraderUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningAlphaGraderValidateResponseGraderUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionCreateResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionCreateResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionCreateResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionDeleteResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionDeleteResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionDeleteResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionListResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionListResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionListResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionListResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponse { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponseData {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponseData { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponseDataObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningCheckpointsPermissionRetrieveResponseObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersBatchSizeArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersBatchSizeArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersBatchSizeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersBatchSizeUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersBetaArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersBetaArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersBetaUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersBetaUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersLearningRateMultiplierArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersLearningRateMultiplierArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersLearningRateMultiplierUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersLearningRateMultiplierUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersNEpochsArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersNEpochsArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoHyperparametersNEpochsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoHyperparametersNEpochsUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningDpoMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningDpoMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJob {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJob { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobError { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEvent { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEventLevelLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEventLevelLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEventObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEventObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersBatchSizeArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersBatchSizeUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersBatchSizeUnion { .. }")
    }
}
impl std::fmt::Debug
    for GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierArm0Literal { .. }",
        )
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersLearningRateMultiplierUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersNEpochsArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobHyperparametersNEpochsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobHyperparametersNEpochsUnion { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobMethodTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobMethodTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobWandbIntegration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobWandbIntegration { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobWandbIntegrationObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobWandbIntegrationObject { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningFineTuningJobWandbIntegrationObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsFineTuningJobCheckpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsFineTuningJobCheckpoint { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsFineTuningJobCheckpointMetrics {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsFineTuningJobCheckpointMetrics { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningJobsFineTuningJobCheckpointObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningJobsFineTuningJobCheckpointObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementHyperparametersReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementHyperparametersReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningReinforcementMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningReinforcementMethod { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningSupervisedHyperparameters {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningSupervisedHyperparameters { .. }")
    }
}
impl std::fmt::Debug for GenFineTuningSupervisedMethod {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenFineTuningSupervisedMethod { .. }")
    }
}
impl std::fmt::Debug for GenGradersLabelModelGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersLabelModelGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersLabelModelGraderInput {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersLabelModelGraderInput { .. }")
    }
}
impl std::fmt::Debug for GenGradersLabelModelGraderInputRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersLabelModelGraderInputRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersLabelModelGraderInputTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersLabelModelGraderInputTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersLabelModelGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersLabelModelGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersMultiGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersMultiGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersMultiGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersMultiGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersPythonGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersPythonGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersPythonGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersPythonGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersScoreModelGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersScoreModelGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersScoreModelGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersScoreModelGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderOperationLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderOperationLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersStringCheckGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersStringCheckGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGrader {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGrader { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderEvaluationMetricLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderEvaluationMetricLiteral { .. }")
    }
}
impl std::fmt::Debug for GenGradersTextSimilarityGraderTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenGradersTextSimilarityGraderTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenOtherFileChunkingStrategyObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenOtherFileChunkingStrategyObject { .. }")
    }
}
impl std::fmt::Debug for GenOtherFileChunkingStrategyObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenOtherFileChunkingStrategyObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyObject {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyObject { .. }")
    }
}
impl std::fmt::Debug for GenStaticFileChunkingStrategyObjectTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenStaticFileChunkingStrategyObjectTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresFileContentResponse {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresFileContentResponse { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFile {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFile { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileAttributesEntryUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileAttributesEntryUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatch { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatchFileCounts {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatchFileCounts { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatchObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatchObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileBatchStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileBatchStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileChunkingStrategyUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileChunkingStrategyUnion { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileDeleted {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileDeleted { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileDeletedObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileDeletedObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileLastError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileLastError { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileLastErrorCodeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileLastErrorCodeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenVectorStoresVectorStoreFileStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenVectorStoresVectorStoreFileStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpoint {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpoint { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointList {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointList { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointListObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointListObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for GenWebhooksWebhookEndpointObjectLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenWebhooksWebhookEndpointObjectLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicAdminOrganizationProjectResidencyLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAdminOrganizationProjectResidencyLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicAdminOrganizationProjectsProjectOptionalServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicAdminOrganizationProjectsProjectOptionalServiceTierLiteral { .. }")
    }
}
