use crate::Models::{BorrowPairs, CursorPage, CursorQuery, Identified, Metadata, Optional};
use crate::{Client, EncodeSegment, Error};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NonCursorPage<T> {
    pub data: Vec<T>,
    pub object: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AttributeValue {
    Text(String),
    Number(Number),
    Boolean(bool),
}

pub type VectorAttributes = BTreeMap<String, AttributeValue>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VectorExpiryAnchor {
    #[serde(rename = "last_active_at")]
    LastActiveAt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorExpiry {
    pub anchor: VectorExpiryAnchor,
    pub days: u64,
}

impl VectorExpiry {
    pub fn LastActive(days: u64) -> Self {
        Self {
            anchor: VectorExpiryAnchor::LastActiveAt,
            days,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticChunking {
    #[serde(rename = "max_chunk_size_tokens")]
    pub maxChunkSizeTokens: u64,
    #[serde(rename = "chunk_overlap_tokens")]
    pub chunkOverlapTokens: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum ChunkingStrategy {
    Auto,
    Static {
        #[serde(rename = "static")]
        settings: StaticChunking,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChunkingStrategyResult {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(rename = "static", default)]
    pub settings: Option<StaticChunking>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorFileCounts {
    pub cancelled: u64,
    pub completed: u64,
    pub failed: u64,
    #[serde(rename = "in_progress")]
    pub inProgress: u64,
    pub total: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorStore {
    pub id: String,
    pub object: String,
    pub name: String,
    pub status: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "file_counts")]
    pub fileCounts: VectorFileCounts,
    #[serde(rename = "last_active_at", default)]
    pub lastActiveAt: Option<i64>,
    #[serde(rename = "usage_bytes")]
    pub usageBytes: u64,
    #[serde(default)]
    pub metadata: Option<Metadata>,
    #[serde(rename = "expires_after", default)]
    pub expiresAfter: Option<VectorExpiry>,
    #[serde(rename = "expires_at", default)]
    pub expiresAt: Option<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for VectorStore {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorStoreDeleted {
    pub id: String,
    pub deleted: bool,
    pub object: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct VectorStoreCreateRequest {
    #[serde(rename = "chunking_strategy", skip_serializing_if = "Option::is_none")]
    pub chunkingStrategy: Option<ChunkingStrategy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(rename = "expires_after", skip_serializing_if = "Option::is_none")]
    pub expiresAfter: Option<VectorExpiry>,
    #[serde(rename = "file_ids", skip_serializing_if = "Option::is_none")]
    pub fileIds: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Metadata>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct VectorStoreUpdateRequest {
    #[serde(
        rename = "expires_after",
        default,
        skip_serializing_if = "Optional::IsMissing"
    )]
    pub expiresAfter: Optional<VectorExpiry>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub metadata: Optional<Metadata>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct VectorListQuery {
    pub page: CursorQuery,
    pub before: Option<String>,
}

impl VectorListQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = self.page.Pairs();
        if let Some(before) = &self.before {
            pairs.push(("before".into(), before.clone()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum VectorSearchQuery {
    Text(String),
    Texts(Vec<String>),
}

impl From<&str> for VectorSearchQuery {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}
impl From<String> for VectorSearchQuery {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComparisonOperator {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    In,
    Nin,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FilterListValue {
    Text(String),
    Number(Number),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ComparisonValue {
    Scalar(AttributeValue),
    List(Vec<FilterListValue>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComparisonFilter {
    pub key: String,
    #[serde(rename = "type")]
    pub operator: ComparisonOperator,
    pub value: ComparisonValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CompoundOperator {
    And,
    Or,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompoundFilter {
    #[serde(rename = "type")]
    pub operator: CompoundOperator,
    pub filters: Vec<VectorFilter>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum VectorFilter {
    Comparison(ComparisonFilter),
    Compound(CompoundFilter),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SearchRanker {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default-2024-11-15")]
    Default20241115,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RankingOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ranker: Option<SearchRanker>,
    #[serde(rename = "score_threshold", skip_serializing_if = "Option::is_none")]
    pub scoreThreshold: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorStoreSearchRequest {
    pub query: VectorSearchQuery,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<VectorFilter>,
    #[serde(rename = "max_num_results", skip_serializing_if = "Option::is_none")]
    pub maxNumResults: Option<u64>,
    #[serde(rename = "ranking_options", skip_serializing_if = "Option::is_none")]
    pub rankingOptions: Option<RankingOptions>,
    #[serde(rename = "rewrite_query", skip_serializing_if = "Option::is_none")]
    pub rewriteQuery: Option<bool>,
}

impl VectorStoreSearchRequest {
    pub fn New(query: impl Into<VectorSearchQuery>) -> Self {
        Self {
            query: query.into(),
            filters: None,
            maxNumResults: None,
            rankingOptions: None,
            rewriteQuery: None,
        }
    }

    fn Body(&self) -> Result<Value, Error> {
        if self
            .rankingOptions
            .as_ref()
            .and_then(|options| options.scoreThreshold)
            .is_some_and(|score| !score.is_finite())
        {
            return Err(Error::InvalidRequest(
                "Vector ranking score must be finite".into(),
            ));
        }
        Ok(serde_json::to_value(self)?)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorSearchContent {
    #[serde(rename = "type")]
    pub kind: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorSearchResult {
    #[serde(rename = "file_id")]
    pub fileId: String,
    pub filename: String,
    pub score: f64,
    pub content: Vec<VectorSearchContent>,
    #[serde(default)]
    pub attributes: Option<VectorAttributes>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorFileCreateRequest {
    #[serde(rename = "file_id")]
    pub fileId: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<VectorAttributes>,
    #[serde(rename = "chunking_strategy", skip_serializing_if = "Option::is_none")]
    pub chunkingStrategy: Option<ChunkingStrategy>,
}

impl VectorFileCreateRequest {
    pub fn New(fileId: impl Into<String>) -> Self {
        Self {
            fileId: fileId.into(),
            attributes: Optional::Missing,
            chunkingStrategy: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorFileError {
    pub code: String,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorStoreFile {
    pub id: String,
    pub object: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "vector_store_id")]
    pub vectorStoreId: String,
    pub status: String,
    #[serde(rename = "usage_bytes")]
    pub usageBytes: u64,
    #[serde(rename = "last_error", default)]
    pub lastError: Option<VectorFileError>,
    #[serde(default)]
    pub attributes: Option<VectorAttributes>,
    #[serde(rename = "chunking_strategy", default)]
    pub chunkingStrategy: Option<ChunkingStrategyResult>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for VectorStoreFile {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorStoreFileDeleted {
    pub id: String,
    pub object: String,
    pub deleted: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorFileContent {
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VectorFileFilter {
    #[serde(rename = "in_progress")]
    InProgress,
    #[serde(rename = "completed")]
    Completed,
    #[serde(rename = "failed")]
    Failed,
    #[serde(rename = "cancelled")]
    Cancelled,
}

impl VectorFileFilter {
    fn AsStr(self) -> &'static str {
        match self {
            Self::InProgress => "in_progress",
            Self::Completed => "completed",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct VectorFileListQuery {
    pub list: VectorListQuery,
    pub filter: Option<VectorFileFilter>,
}

impl VectorFileListQuery {
    fn Pairs(&self) -> Vec<(String, String)> {
        let mut pairs = self.list.Pairs();
        if let Some(filter) = self.filter {
            pairs.push(("filter".into(), filter.AsStr().into()));
        }
        pairs
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct VectorFileBatchCreateRequest {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub attributes: Optional<VectorAttributes>,
    #[serde(rename = "chunking_strategy", skip_serializing_if = "Option::is_none")]
    pub chunkingStrategy: Option<ChunkingStrategy>,
    #[serde(rename = "file_ids", skip_serializing_if = "Option::is_none")]
    pub fileIds: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<VectorFileCreateRequest>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VectorStoreFileBatch {
    pub id: String,
    pub object: String,
    #[serde(rename = "created_at")]
    pub createdAt: i64,
    #[serde(rename = "vector_store_id")]
    pub vectorStoreId: String,
    pub status: String,
    #[serde(rename = "file_counts")]
    pub fileCounts: VectorFileCounts,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

impl Identified for VectorStoreFileBatch {
    fn Id(&self) -> Option<&str> {
        Some(&self.id)
    }
}

fn StorePath(storeId: &str) -> Result<String, Error> {
    Ok(format!("vector_stores/{}", EncodeSegment(storeId)?))
}
fn FilesPath(storeId: &str) -> Result<String, Error> {
    Ok(format!("{}/files", StorePath(storeId)?))
}
fn FilePath(storeId: &str, fileId: &str) -> Result<String, Error> {
    Ok(format!(
        "{}/{}",
        FilesPath(storeId)?,
        EncodeSegment(fileId)?
    ))
}
fn BatchesPath(storeId: &str) -> Result<String, Error> {
    Ok(format!("{}/file_batches", StorePath(storeId)?))
}
fn BatchPath(storeId: &str, batchId: &str) -> Result<String, Error> {
    Ok(format!(
        "{}/{}",
        BatchesPath(storeId)?,
        EncodeSegment(batchId)?
    ))
}

pub struct VectorStoresResource<'a> {
    client: &'a Client,
}
impl Client {
    pub fn VectorStores(&self) -> VectorStoresResource<'_> {
        VectorStoresResource { client: self }
    }
}

impl VectorStoresResource<'_> {
    pub fn Files(&self) -> VectorFilesResource<'_> {
        VectorFilesResource {
            client: self.client,
        }
    }
    pub fn FileBatches(&self) -> VectorFileBatchesResource<'_> {
        VectorFileBatchesResource {
            client: self.client,
        }
    }

    pub async fn Create(&self, request: &VectorStoreCreateRequest) -> Result<VectorStore, Error> {
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, "vector_stores", &[], Some(&body))
            .await
    }
    pub async fn Retrieve(&self, storeId: &str) -> Result<VectorStore, Error> {
        self.client
            .Request(Method::GET, &StorePath(storeId)?, &[], None)
            .await
    }
    pub async fn Update(
        &self,
        storeId: &str,
        request: &VectorStoreUpdateRequest,
    ) -> Result<VectorStore, Error> {
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, &StorePath(storeId)?, &[], Some(&body))
            .await
    }
    pub async fn List(&self, query: &VectorListQuery) -> Result<CursorPage<VectorStore>, Error> {
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, "vector_stores", &BorrowPairs(&pairs), None)
            .await
    }
    pub async fn Delete(&self, storeId: &str) -> Result<VectorStoreDeleted, Error> {
        self.client
            .Request(Method::DELETE, &StorePath(storeId)?, &[], None)
            .await
    }
    pub async fn Search(
        &self,
        storeId: &str,
        request: &VectorStoreSearchRequest,
    ) -> Result<NonCursorPage<VectorSearchResult>, Error> {
        let body = request.Body()?;
        let path = format!("{}/search", StorePath(storeId)?);
        self.client
            .Request(Method::POST, &path, &[], Some(&body))
            .await
    }
}

pub struct VectorFilesResource<'a> {
    pub(crate) client: &'a Client,
}
impl VectorFilesResource<'_> {
    pub async fn Create(
        &self,
        storeId: &str,
        request: &VectorFileCreateRequest,
    ) -> Result<VectorStoreFile, Error> {
        let path = FilesPath(storeId)?;
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, &path, &[], Some(&body))
            .await
    }
    pub async fn Retrieve(&self, storeId: &str, fileId: &str) -> Result<VectorStoreFile, Error> {
        self.client
            .Request(Method::GET, &FilePath(storeId, fileId)?, &[], None)
            .await
    }
    pub async fn Update(
        &self,
        storeId: &str,
        fileId: &str,
        attributes: Option<&VectorAttributes>,
    ) -> Result<VectorStoreFile, Error> {
        let body = json!({"attributes":attributes});
        self.client
            .Request(Method::POST, &FilePath(storeId, fileId)?, &[], Some(&body))
            .await
    }
    pub async fn List(
        &self,
        storeId: &str,
        query: &VectorFileListQuery,
    ) -> Result<CursorPage<VectorStoreFile>, Error> {
        let pairs = query.Pairs();
        self.client
            .Request(
                Method::GET,
                &FilesPath(storeId)?,
                &BorrowPairs(&pairs),
                None,
            )
            .await
    }
    pub async fn Delete(
        &self,
        storeId: &str,
        fileId: &str,
    ) -> Result<VectorStoreFileDeleted, Error> {
        self.client
            .Request(Method::DELETE, &FilePath(storeId, fileId)?, &[], None)
            .await
    }
    pub async fn Content(
        &self,
        storeId: &str,
        fileId: &str,
    ) -> Result<NonCursorPage<VectorFileContent>, Error> {
        let path = format!("{}/content", FilePath(storeId, fileId)?);
        self.client.Request(Method::GET, &path, &[], None).await
    }
}

pub struct VectorFileBatchesResource<'a> {
    pub(crate) client: &'a Client,
}
impl VectorFileBatchesResource<'_> {
    pub async fn Create(
        &self,
        storeId: &str,
        request: &VectorFileBatchCreateRequest,
    ) -> Result<VectorStoreFileBatch, Error> {
        let body = serde_json::to_value(request)?;
        self.client
            .Request(Method::POST, &BatchesPath(storeId)?, &[], Some(&body))
            .await
    }
    pub async fn Retrieve(
        &self,
        storeId: &str,
        batchId: &str,
    ) -> Result<VectorStoreFileBatch, Error> {
        self.client
            .Request(Method::GET, &BatchPath(storeId, batchId)?, &[], None)
            .await
    }
    pub async fn Cancel(
        &self,
        storeId: &str,
        batchId: &str,
    ) -> Result<VectorStoreFileBatch, Error> {
        let path = format!("{}/cancel", BatchPath(storeId, batchId)?);
        self.client.Request(Method::POST, &path, &[], None).await
    }
    pub async fn ListFiles(
        &self,
        storeId: &str,
        batchId: &str,
        query: &VectorFileListQuery,
    ) -> Result<CursorPage<VectorStoreFile>, Error> {
        let path = format!("{}/files", BatchPath(storeId, batchId)?);
        let pairs = query.Pairs();
        self.client
            .Request(Method::GET, &path, &BorrowPairs(&pairs), None)
            .await
    }
}

#[cfg(test)]
mod Tests {
    use super::*;

    #[test]
    fn VectorStoreOmissionNullAndChunking() -> Result<(), serde_json::Error> {
        let request = VectorStoreCreateRequest {
            chunkingStrategy: Some(ChunkingStrategy::Static {
                settings: StaticChunking {
                    maxChunkSizeTokens: 800,
                    chunkOverlapTokens: 100,
                },
            }),
            expiresAfter: Some(VectorExpiry::LastActive(7)),
            metadata: Optional::Null,
            ..VectorStoreCreateRequest::default()
        };
        assert_eq!(
            serde_json::to_value(request)?,
            json!({"chunking_strategy":{"type":"static","static":{"max_chunk_size_tokens":800,"chunk_overlap_tokens":100}},
            "expires_after":{"anchor":"last_active_at","days":7},"metadata":null})
        );
        assert_eq!(
            serde_json::to_value(VectorStoreUpdateRequest {
                expiresAfter: Optional::Null,
                name: Optional::Value(String::new()),
                metadata: Optional::Missing
            })?,
            json!({"expires_after":null,"name":""})
        );
        Ok(())
    }

    #[test]
    fn VectorRecursiveFiltersAndNumberPreservation() -> Result<(), Error> {
        let filter = VectorFilter::Compound(CompoundFilter {
            operator: CompoundOperator::And,
            filters: vec![
                VectorFilter::Comparison(ComparisonFilter {
                    key: "number".into(),
                    operator: ComparisonOperator::Gte,
                    value: ComparisonValue::Scalar(AttributeValue::Number(Number::from(
                        9007199254740993u64,
                    ))),
                }),
                VectorFilter::Comparison(ComparisonFilter {
                    key: "tag".into(),
                    operator: ComparisonOperator::In,
                    value: ComparisonValue::List(vec![
                        FilterListValue::Text("a".into()),
                        FilterListValue::Text("b".into()),
                    ]),
                }),
            ],
        });
        let request = VectorStoreSearchRequest {
            filters: Some(filter),
            rankingOptions: Some(RankingOptions {
                ranker: Some(SearchRanker::Auto),
                scoreThreshold: Some(0.5),
            }),
            ..VectorStoreSearchRequest::New("text")
        };
        assert_eq!(
            request.Body()?,
            json!({"query":"text","filters":{"type":"and","filters":[
            {"key":"number","type":"gte","value":9007199254740993u64},{"key":"tag","type":"in","value":["a","b"]}]},
            "ranking_options":{"ranker":"auto","score_threshold":0.5}})
        );
        let invalid = VectorStoreSearchRequest {
            rankingOptions: Some(RankingOptions {
                ranker: None,
                scoreThreshold: Some(f64::NAN),
            }),
            ..request
        };
        assert!(invalid.Body().is_err());
        Ok(())
    }
}
