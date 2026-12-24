use openai::FineTuning::*;
use openai::Models::{CursorQuery, Metadata, Optional, PageOrder};
use openai::VectorStores::*;
use openai::{Client, Config, Error};
use serde_json::{Number, Value, json};
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type TestResult = Result<(), Box<dyn StdError>>;

struct Call {
    method: String,
    target: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

impl Call {
    fn Url(&self) -> Result<reqwest::Url, Box<dyn StdError>> {
        Ok(reqwest::Url::parse(&format!(
            "http://fixture{}",
            self.target
        ))?)
    }
    fn Route(&self, method: &str, path: &str) -> TestResult {
        assert_eq!(self.method, method);
        assert_eq!(self.Url()?.path(), path);
        assert_eq!(
            self.headers.get("authorization").map(String::as_str),
            Some("Bearer fixture")
        );
        assert_eq!(
            self.headers.get("x-stainless-lang").map(String::as_str),
            Some("rust")
        );
        Ok(())
    }
    fn Query(&self) -> Result<Vec<(String, String)>, Box<dyn StdError>> {
        Ok(self
            .Url()?
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect())
    }
    fn Json(&self) -> Result<Value, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }
}

fn ReadCall(stream: &mut TcpStream) -> Result<Call, String> {
    stream.set_nonblocking(false).map_err(|e| e.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    let mut reader = BufReader::new(stream);
    let mut first = String::new();
    reader.read_line(&mut first).map_err(|e| e.to_string())?;
    let mut words = first.split_whitespace();
    let method = words.next().ok_or("Missing method")?.to_owned();
    let target = words.next().ok_or("Missing target")?.to_owned();
    let mut headers = BTreeMap::new();
    for _ in 0..128 {
        let mut line = String::new();
        if reader.read_line(&mut line).map_err(|e| e.to_string())? == 0 {
            return Err("Unexpected header EOF".into());
        }
        if line == "\r\n" {
            let length = headers
                .get("content-length")
                .map(|value: &String| value.parse::<usize>())
                .transpose()
                .map_err(|e| e.to_string())?
                .unwrap_or(0);
            if length > 1_048_576 {
                return Err("Fixture body limit".into());
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).map_err(|e| e.to_string())?;
            return Ok(Call {
                method,
                target,
                headers,
                body,
            });
        }
        let (name, value) = line.split_once(':').ok_or("Malformed header")?;
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    Err("Fixture header limit".into())
}

struct JobMock {
    baseUrl: String,
    worker: JoinHandle<Result<Vec<Call>, String>>,
}
impl JobMock {
    fn New(replies: Vec<Value>) -> Result<Self, Box<dyn StdError>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let worker = thread::spawn(move || {
            let mut calls = Vec::new();
            for reply in replies {
                let deadline = Instant::now() + Duration::from_secs(5);
                let mut stream = loop {
                    match listener.accept() {
                        Ok((stream, _)) => break stream,
                        Err(error)
                            if error.kind() == std::io::ErrorKind::WouldBlock
                                && Instant::now() < deadline =>
                        {
                            thread::sleep(Duration::from_millis(3))
                        }
                        Err(error) => return Err(format!("Fixture accept failed: {error}")),
                    }
                };
                calls.push(ReadCall(&mut stream)?);
                stream
                    .set_write_timeout(Some(Duration::from_secs(5)))
                    .map_err(|e| e.to_string())?;
                let body = reply.to_string();
                write!(stream,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",body.len()).map_err(|e|e.to_string())?;
                stream
                    .write_all(body.as_bytes())
                    .map_err(|e| e.to_string())?;
                stream.flush().map_err(|e| e.to_string())?;
            }
            Ok(calls)
        });
        Ok(Self {
            baseUrl: format!("http://{address}/v1"),
            worker,
        })
    }
    fn Client(&self) -> Result<Client, Error> {
        Client::New(
            Config::New("fixture")?
                .WithBaseUrl(&self.baseUrl)?
                .WithMaxRetries(0)?,
        )
    }
    fn Finish(self) -> Result<Vec<Call>, Box<dyn StdError>> {
        self.worker
            .join()
            .map_err(|_| "Fixture worker panicked")?
            .map_err(Into::into)
    }
}

fn Counts() -> Value {
    json!({"cancelled":0,"completed":1,"failed":0,"in_progress":1,"total":2})
}
fn StoreFixture() -> Value {
    json!({"id":"vs_fixture","object":"vector_store","created_at":1,"name":"fixture","status":"completed","usage_bytes":20,
        "file_counts":Counts(),"last_active_at":2,"metadata":null,"expires_after":{"anchor":"last_active_at","days":7},"expires_at":10})
}
fn VectorFileFixture() -> Value {
    json!({"id":"file_fixture","object":"vector_store.file","created_at":1,"vector_store_id":"vs_fixture","status":"completed",
        "usage_bytes":3,"last_error":null,"attributes":{"label":"fixture","score":9007199254740993u64,"enabled":true},
        "chunking_strategy":{"type":"static","static":{"max_chunk_size_tokens":800,"chunk_overlap_tokens":100}}})
}
fn VectorBatchFixture(status: &str) -> Value {
    json!({"id":"batch_fixture","object":"vector_store.files_batch","created_at":1,"vector_store_id":"vs_fixture",
        "status":status,"file_counts":Counts()})
}
fn JobFixture(status: &str) -> Value {
    json!({"id":"job_fixture","object":"fine_tuning.job","model":"fixture-model","created_at":1,"organization_id":"org_fixture",
        "status":status,"seed":0,"training_file":"file_fixture","result_files":[],"error":null,"fine_tuned_model":null,
        "finished_at":null,"trained_tokens":null,"validation_file":null,
        "hyperparameters":{"batch_size":"auto","learning_rate_multiplier":0.1,"n_epochs":3}})
}
fn PermissionFixture() -> Value {
    json!({"id":"permission_fixture","object":"checkpoint.permission","created_at":1,"project_id":"project_fixture"})
}
fn Attributes() -> VectorAttributes {
    VectorAttributes::from([
        ("label".into(), AttributeValue::Text("fixture".into())),
        (
            "score".into(),
            AttributeValue::Number(Number::from(9007199254740993u64)),
        ),
        ("enabled".into(), AttributeValue::Boolean(true)),
    ])
}
fn StaticStrategy() -> ChunkingStrategy {
    ChunkingStrategy::Static {
        settings: StaticChunking {
            maxChunkSizeTokens: 800,
            chunkOverlapTokens: 100,
        },
    }
}
fn ListQuery() -> VectorListQuery {
    VectorListQuery {
        page: CursorQuery {
            after: Some("after".into()),
            limit: Some(0),
            order: Some(PageOrder::Asc),
        },
        before: Some("before".into()),
    }
}

#[tokio::test]
async fn VectorStoresSixRoutes() -> TestResult {
    let fixture = JobMock::New(vec![
        StoreFixture(),
        StoreFixture(),
        StoreFixture(),
        json!({"has_more":true,"last_id":"opaque","data":[StoreFixture()]}),
        json!({"id":"vs_fixture","object":"vector_store.deleted","deleted":true}),
        json!({"object":"list","data":[{"file_id":"file_fixture","filename":"fixture.txt","score":0.9,"attributes":{"enabled":true},
            "content":[{"type":"text","text":"result"}]}]}),
    ])?;
    let client = fixture.Client()?;
    let request = VectorStoreCreateRequest {
        chunkingStrategy: Some(StaticStrategy()),
        description: Some("description".into()),
        expiresAfter: Some(VectorExpiry::LastActive(7)),
        fileIds: Some(vec!["file_fixture".into()]),
        metadata: Optional::Value(Metadata::from([("key".into(), "value".into())])),
        name: Some("fixture".into()),
    };
    assert_eq!(
        client
            .VectorStores()
            .Create(&request)
            .await?
            .fileCounts
            .total,
        2
    );
    assert_eq!(
        client
            .VectorStores()
            .Retrieve("vs/fixture")
            .await?
            .usageBytes,
        20
    );
    let update = VectorStoreUpdateRequest {
        expiresAfter: Optional::Null,
        name: Optional::Value("renamed".into()),
        metadata: Optional::Null,
    };
    assert_eq!(
        client
            .VectorStores()
            .Update("vs/fixture", &update)
            .await?
            .id,
        "vs_fixture"
    );
    assert_eq!(
        client
            .VectorStores()
            .List(&ListQuery())
            .await?
            .NextAfter()?,
        Some("vs_fixture")
    );
    assert!(client.VectorStores().Delete("vs/fixture").await?.deleted);
    let filter = VectorFilter::Compound(CompoundFilter {
        operator: CompoundOperator::And,
        filters: vec![
            VectorFilter::Comparison(ComparisonFilter {
                key: "enabled".into(),
                operator: ComparisonOperator::Eq,
                value: ComparisonValue::Scalar(AttributeValue::Boolean(true)),
            }),
            VectorFilter::Comparison(ComparisonFilter {
                key: "label".into(),
                operator: ComparisonOperator::In,
                value: ComparisonValue::List(vec![
                    FilterListValue::Text("a".into()),
                    FilterListValue::Text("b".into()),
                ]),
            }),
        ],
    });
    let search = VectorStoreSearchRequest {
        filters: Some(filter),
        maxNumResults: Some(5),
        rankingOptions: Some(RankingOptions {
            ranker: Some(SearchRanker::Auto),
            scoreThreshold: Some(0.5),
        }),
        rewriteQuery: Some(false),
        ..VectorStoreSearchRequest::New("question")
    };
    assert_eq!(
        client
            .VectorStores()
            .Search("vs/fixture", &search)
            .await?
            .data[0]
            .content[0]
            .text,
        "result"
    );
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 6);
    calls[0].Route("POST", "/v1/vector_stores")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"chunking_strategy":{"type":"static","static":{"max_chunk_size_tokens":800,"chunk_overlap_tokens":100}},
        "description":"description","expires_after":{"anchor":"last_active_at","days":7},"file_ids":["file_fixture"],"metadata":{"key":"value"},"name":"fixture"})
    );
    calls[1].Route("GET", "/v1/vector_stores/vs%2Ffixture")?;
    calls[2].Route("POST", "/v1/vector_stores/vs%2Ffixture")?;
    assert_eq!(
        calls[2].Json()?,
        json!({"expires_after":null,"metadata":null,"name":"renamed"})
    );
    calls[3].Route("GET", "/v1/vector_stores")?;
    assert_eq!(
        calls[3].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into()),
            ("order".into(), "asc".into()),
            ("before".into(), "before".into())
        ]
    );
    calls[4].Route("DELETE", "/v1/vector_stores/vs%2Ffixture")?;
    calls[5].Route("POST", "/v1/vector_stores/vs%2Ffixture/search")?;
    assert_eq!(
        calls[5].Json()?,
        json!({"query":"question","max_num_results":5,"ranking_options":{"ranker":"auto","score_threshold":0.5},
        "rewrite_query":false,"filters":{"type":"and","filters":[{"key":"enabled","type":"eq","value":true},{"key":"label","type":"in","value":["a","b"]}]}})
    );
    Ok(())
}

#[tokio::test]
async fn VectorStoreFilesSixRoutes() -> TestResult {
    let fixture = JobMock::New(vec![
        VectorFileFixture(),
        VectorFileFixture(),
        VectorFileFixture(),
        json!({"has_more":true,"data":[VectorFileFixture()]}),
        json!({"id":"file_fixture","object":"vector_store.file.deleted","deleted":true}),
        json!({"object":"list","data":[{"type":"text","text":"file content"}]}),
    ])?;
    let client = fixture.Client()?;
    let resource = client.VectorStores();
    let files = resource.Files();
    let request = VectorFileCreateRequest {
        attributes: Optional::Value(Attributes()),
        chunkingStrategy: Some(StaticStrategy()),
        ..VectorFileCreateRequest::New("file_fixture")
    };
    assert_eq!(files.Create("vs/fixture", &request).await?.usageBytes, 3);
    let recovered = files.Retrieve("vs/fixture", "file/fixture").await?;
    assert_eq!(
        recovered
            .attributes
            .and_then(|values| values.get("score").cloned()),
        Some(AttributeValue::Number(Number::from(9007199254740993u64)))
    );
    assert_eq!(
        files.Update("vs/fixture", "file/fixture", None).await?.id,
        "file_fixture"
    );
    let query = VectorFileListQuery {
        list: ListQuery(),
        filter: Some(VectorFileFilter::Completed),
    };
    assert_eq!(
        files.List("vs/fixture", &query).await?.NextAfter()?,
        Some("file_fixture")
    );
    assert!(files.Delete("vs/fixture", "file/fixture").await?.deleted);
    assert_eq!(
        files.Content("vs/fixture", "file/fixture").await?.data[0]
            .text
            .as_deref(),
        Some("file content")
    );
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 6);
    calls[0].Route("POST", "/v1/vector_stores/vs%2Ffixture/files")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"file_id":"file_fixture","attributes":{"label":"fixture","score":9007199254740993u64,"enabled":true},
        "chunking_strategy":{"type":"static","static":{"max_chunk_size_tokens":800,"chunk_overlap_tokens":100}}})
    );
    calls[1].Route("GET", "/v1/vector_stores/vs%2Ffixture/files/file%2Ffixture")?;
    calls[2].Route(
        "POST",
        "/v1/vector_stores/vs%2Ffixture/files/file%2Ffixture",
    )?;
    assert_eq!(calls[2].Json()?, json!({"attributes":null}));
    calls[3].Route("GET", "/v1/vector_stores/vs%2Ffixture/files")?;
    assert_eq!(
        calls[3].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into()),
            ("order".into(), "asc".into()),
            ("before".into(), "before".into()),
            ("filter".into(), "completed".into())
        ]
    );
    calls[4].Route(
        "DELETE",
        "/v1/vector_stores/vs%2Ffixture/files/file%2Ffixture",
    )?;
    calls[5].Route(
        "GET",
        "/v1/vector_stores/vs%2Ffixture/files/file%2Ffixture/content",
    )?;
    Ok(())
}

#[tokio::test]
async fn VectorStoreFileBatchesFourRoutes() -> TestResult {
    let fixture = JobMock::New(vec![
        VectorBatchFixture("in_progress"),
        VectorBatchFixture("completed"),
        VectorBatchFixture("cancelled"),
        json!({"has_more":true,"data":[VectorFileFixture()]}),
    ])?;
    let client = fixture.Client()?;
    let stores = client.VectorStores();
    let batches = stores.FileBatches();
    let request = VectorFileBatchCreateRequest {
        attributes: Optional::Null,
        chunkingStrategy: Some(ChunkingStrategy::Auto),
        fileIds: Some(vec!["f1".into()]),
        files: Some(vec![VectorFileCreateRequest {
            attributes: Optional::Value(Attributes()),
            ..VectorFileCreateRequest::New("f2")
        }]),
    };
    assert_eq!(
        batches.Create("vs/fixture", &request).await?.status,
        "in_progress"
    );
    assert_eq!(
        batches
            .Retrieve("vs/fixture", "batch/fixture")
            .await?
            .fileCounts
            .completed,
        1
    );
    assert_eq!(
        batches.Cancel("vs/fixture", "batch/fixture").await?.status,
        "cancelled"
    );
    let query = VectorFileListQuery {
        list: ListQuery(),
        filter: Some(VectorFileFilter::Failed),
    };
    assert_eq!(
        batches
            .ListFiles("vs/fixture", "batch/fixture", &query)
            .await?
            .NextAfter()?,
        Some("file_fixture")
    );
    let calls = fixture.Finish()?;
    calls[0].Route("POST", "/v1/vector_stores/vs%2Ffixture/file_batches")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"attributes":null,"chunking_strategy":{"type":"auto"},"file_ids":["f1"],
        "files":[{"file_id":"f2","attributes":{"label":"fixture","score":9007199254740993u64,"enabled":true}}]})
    );
    calls[1].Route(
        "GET",
        "/v1/vector_stores/vs%2Ffixture/file_batches/batch%2Ffixture",
    )?;
    calls[2].Route(
        "POST",
        "/v1/vector_stores/vs%2Ffixture/file_batches/batch%2Ffixture/cancel",
    )?;
    calls[3].Route(
        "GET",
        "/v1/vector_stores/vs%2Ffixture/file_batches/batch%2Ffixture/files",
    )?;
    assert_eq!(
        calls[3].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into()),
            ("order".into(), "asc".into()),
            ("before".into(), "before".into()),
            ("filter".into(), "failed".into())
        ]
    );
    Ok(())
}

#[tokio::test]
async fn FineTuningJobsAndCheckpointsEightRoutes() -> TestResult {
    let fixture = JobMock::New(vec![
        JobFixture("queued"),
        JobFixture("running"),
        json!({"has_more":true,"data":[JobFixture("running")]}),
        JobFixture("cancelled"),
        json!({"has_more":false,"data":[{"id":"event_fixture","object":"fine_tuning.job.event","created_at":2,"level":"info","message":"progress","type":"metrics","data":{"step":1}}]}),
        JobFixture("paused"),
        JobFixture("running"),
        json!({"has_more":true,"data":[{"id":"checkpoint_fixture","object":"fine_tuning.job.checkpoint","created_at":3,
            "fine_tuned_model_checkpoint":"checkpoint-model","fine_tuning_job_id":"job_fixture","step_number":1,"metrics":{"train_loss":0.2,"step":1.0}}]}),
    ])?;
    let client = fixture.Client()?;
    let fine = client.FineTuning();
    let jobs = fine.Jobs();
    let request = FineTuningJobCreateRequest {
        hyperparameters: Some(FineTuningHyperparameters {
            batchSize: Some(AutoValue::Auto(AutoSelection::Auto)),
            nEpochs: Some(AutoValue::Value(3)),
            ..FineTuningHyperparameters::default()
        }),
        integrations: Optional::Value(vec![FineTuningIntegration::Wandb {
            wandb: WandbConfig {
                project: "fixture-project".into(),
                entity: Optional::Null,
                name: Optional::Missing,
                tags: Some(vec!["tag".into()]),
            },
        }]),
        metadata: Optional::Null,
        method: Some(FineTuningMethod {
            kind: FineTuningMethodKind::Dpo,
            supervised: None,
            reinforcement: None,
            dpo: Some(FineTuningMethodBlock {
                hyperparameters: Some(FineTuningHyperparameters {
                    beta: Some(AutoValue::Value(Number::from(1))),
                    ..FineTuningHyperparameters::default()
                }),
            }),
        }),
        seed: Optional::Value(0),
        suffix: Optional::Value("suffix".into()),
        validationFile: Optional::Null,
        ..FineTuningJobCreateRequest::New("fixture-model", "file_fixture")
    };
    assert_eq!(jobs.Create(&request).await?.status, "queued");
    assert_eq!(
        jobs.Retrieve("job/fixture")
            .await?
            .hyperparameters
            .batchSize,
        Some(AutoValue::Auto(AutoSelection::Auto))
    );
    let page = JobPageQuery {
        after: Some("after".into()),
        limit: Some(0),
    };
    let query = FineTuningJobListQuery {
        page: page.clone(),
        metadata: Some(Metadata::from([("key with space".into(), "A+B".into())])),
    };
    assert_eq!(jobs.List(&query).await?.NextAfter()?, Some("job_fixture"));
    assert_eq!(jobs.Cancel("job/fixture").await?.status, "cancelled");
    assert_eq!(
        jobs.ListEvents("job/fixture", &page).await?.data[0]
            .data
            .as_ref()
            .and_then(|data| data.get("step")),
        Some(&json!(1))
    );
    assert_eq!(jobs.Pause("job/fixture").await?.status, "paused");
    assert_eq!(jobs.Resume("job/fixture").await?.status, "running");
    assert_eq!(
        jobs.Checkpoints()
            .List("job/fixture", &page)
            .await?
            .NextAfter()?,
        Some("checkpoint_fixture")
    );
    let calls = fixture.Finish()?;
    assert_eq!(calls.len(), 8);
    calls[0].Route("POST", "/v1/fine_tuning/jobs")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"model":"fixture-model","training_file":"file_fixture","hyperparameters":{"batch_size":"auto","n_epochs":3},
        "integrations":[{"type":"wandb","wandb":{"project":"fixture-project","entity":null,"tags":["tag"]}}],"metadata":null,
        "method":{"type":"dpo","dpo":{"hyperparameters":{"beta":1}}},"seed":0,"suffix":"suffix","validation_file":null})
    );
    calls[1].Route("GET", "/v1/fine_tuning/jobs/job%2Ffixture")?;
    calls[2].Route("GET", "/v1/fine_tuning/jobs")?;
    assert_eq!(
        calls[2].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into()),
            ("metadata[key with space]".into(), "A+B".into())
        ]
    );
    calls[3].Route("POST", "/v1/fine_tuning/jobs/job%2Ffixture/cancel")?;
    calls[4].Route("GET", "/v1/fine_tuning/jobs/job%2Ffixture/events")?;
    assert_eq!(
        calls[4].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into())
        ]
    );
    calls[5].Route("POST", "/v1/fine_tuning/jobs/job%2Ffixture/pause")?;
    calls[6].Route("POST", "/v1/fine_tuning/jobs/job%2Ffixture/resume")?;
    calls[7].Route("GET", "/v1/fine_tuning/jobs/job%2Ffixture/checkpoints")?;
    assert_eq!(
        calls[7].Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into())
        ]
    );
    Ok(())
}

#[tokio::test]
async fn FineTuningCheckpointPermissionsFourBindings() -> TestResult {
    let fixture = JobMock::New(vec![
        json!({"object":"list","data":[PermissionFixture()]}),
        json!({"object":"list","has_more":true,"last_id":"opaque","first_id":"permission_fixture","data":[PermissionFixture()]}),
        json!({"has_more":true,"last_id":"opaque","data":[PermissionFixture()]}),
        json!({"id":"permission_fixture","object":"checkpoint.permission","deleted":true}),
    ])?;
    let client = fixture.Client()?;
    let fine = client.FineTuning();
    let permissions = fine.CheckpointPermissions();
    let projects = vec!["project_b".into(), "project_a".into()];
    assert_eq!(
        permissions
            .Create("checkpoint/model", &projects)
            .await?
            .data[0]
            .projectId,
        "project_fixture"
    );
    let query = PermissionQuery {
        page: JobPageQuery {
            after: Some("after".into()),
            limit: Some(0),
        },
        order: Some(PermissionOrder::Ascending),
        projectId: Some("project".into()),
    };
    let retrieved = permissions.Retrieve("checkpoint/model", &query).await?;
    assert!(retrieved.hasMore);
    assert_eq!(retrieved.lastId.as_deref(), Some("opaque"));
    let listed = permissions.List("checkpoint/model", &query).await?;
    assert_eq!(listed.NextAfter()?, Some("opaque"));
    assert!(
        permissions
            .Delete("checkpoint/model", "permission/id")
            .await?
            .deleted
    );
    let calls = fixture.Finish()?;
    calls[0].Route(
        "POST",
        "/v1/fine_tuning/checkpoints/checkpoint%2Fmodel/permissions",
    )?;
    assert_eq!(
        calls[0].Json()?,
        json!({"project_ids":["project_b","project_a"]})
    );
    for call in &calls[1..3] {
        call.Route(
            "GET",
            "/v1/fine_tuning/checkpoints/checkpoint%2Fmodel/permissions",
        )?;
        assert_eq!(
            call.Query()?,
            vec![
                ("after".into(), "after".into()),
                ("limit".into(), "0".into()),
                ("order".into(), "ascending".into()),
                ("project_id".into(), "project".into())
            ]
        );
    }
    calls[3].Route(
        "DELETE",
        "/v1/fine_tuning/checkpoints/checkpoint%2Fmodel/permissions/permission%2Fid",
    )?;
    Ok(())
}

#[tokio::test]
#[allow(deprecated)]
async fn FineTuningAlphaGradersTwoExplicitRoutes() -> TestResult {
    let wire = json!({"type":"string_check","name":"fixture","input":"input","reference":"reference","operation":"eq"});
    let fixture = JobMock::New(vec![
        json!({"metadata":{"errors":{"formula_parse_error":false},"execution_time":0.1,"name":"fixture","type":"string_check","scores":{}},
        "model_grader_token_usage_per_model":{"fixture":{"total_tokens":2}},"reward":1.0,"sub_rewards":{}}),
        json!({"grader":wire.clone()}),
    ])?;
    let client = fixture.Client()?;
    let fine = client.FineTuning();
    let graders = fine.AlphaGraders();
    let grader = GraderConfig::StringCheck(StringCheckGrader::New(
        "fixture",
        "input",
        "reference",
        "eq",
    ));
    let request = GraderRunRequest {
        grader: grader.clone(),
        modelSample: "sample".into(),
        item: Some(json!({})),
    };
    let response = graders.Run(&request).await?;
    assert_eq!(response.reward, 1.0);
    assert_eq!(
        response.modelGraderTokenUsagePerModel["fixture"]["total_tokens"],
        2
    );
    assert_eq!(graders.Validate(&grader).await?.grader, Some(grader));
    let calls = fixture.Finish()?;
    calls[0].Route("POST", "/v1/fine_tuning/alpha/graders/run")?;
    assert_eq!(
        calls[0].Json()?,
        json!({"grader":wire.clone(),"model_sample":"sample","item":{}})
    );
    calls[1].Route("POST", "/v1/fine_tuning/alpha/graders/validate")?;
    assert_eq!(calls[1].Json()?, json!({"grader":wire}));
    Ok(())
}

#[tokio::test]
async fn MultiPathJobAndVectorPreflight() -> TestResult {
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxRetries(0)?,
    )?;
    let stores = client.VectorStores();
    assert!(matches!(
        stores.Retrieve("").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        stores.Files().Retrieve("store", "").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        stores.Files().Delete("", "file").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        stores.FileBatches().Cancel("store", "..").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        stores
            .FileBatches()
            .ListFiles("", "batch", &VectorFileListQuery::default())
            .await,
        Err(Error::InvalidRequest(_))
    ));
    let invalid = VectorStoreSearchRequest {
        rankingOptions: Some(RankingOptions {
            ranker: None,
            scoreThreshold: Some(f64::INFINITY),
        }),
        ..VectorStoreSearchRequest::New("query")
    };
    assert!(matches!(
        stores.Search("store", &invalid).await,
        Err(Error::InvalidRequest(_))
    ));
    let fine = client.FineTuning();
    assert!(matches!(
        fine.Jobs().Pause("..").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        fine.Jobs()
            .Checkpoints()
            .List("", &JobPageQuery::default())
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        fine.Jobs()
            .Create(&FineTuningJobCreateRequest::New("", "file"))
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        fine.CheckpointPermissions().Delete("checkpoint", "").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        fine.CheckpointPermissions().Delete("", "permission").await,
        Err(Error::InvalidRequest(_))
    ));
    Ok(())
}
