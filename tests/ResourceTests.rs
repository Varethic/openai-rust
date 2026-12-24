use openai::Chat::{
    ChatCompletionChunk, ChatCompletionCreateRequest, ChatInputMessage, ChatListQuery,
};
use openai::Models::{CursorQuery, Metadata, Optional, PageOrder};
use openai::Responses::{
    InputTokenCountRequest, ResponseCompactRequest, ResponseCreateRequest, ResponseInput,
    ResponseInputItemsQuery, ResponseRetrieveQuery, ResponseStreamEvent, ResponseTool,
};
use openai::{Client, Config, Error};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::error::Error as StdError;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

type TestResult = Result<(), Box<dyn StdError>>;

struct RecordedRequest {
    method: String,
    target: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

impl RecordedRequest {
    fn AssertRoute(&self, method: &str, path: &str) -> TestResult {
        assert_eq!(self.method, method);
        let url = reqwest::Url::parse(&format!("http://fixture{}", self.target))?;
        assert_eq!(url.path(), path);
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
        let url = reqwest::Url::parse(&format!("http://fixture{}", self.target))?;
        Ok(url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect())
    }

    fn Json(&self) -> Result<Value, serde_json::Error> {
        serde_json::from_slice(&self.body)
    }

    fn AssertSse(&self) {
        assert_eq!(
            self.headers.get("accept").map(String::as_str),
            Some("text/event-stream")
        );
    }
}

struct Mock {
    baseUrl: String,
    worker: JoinHandle<Result<RecordedRequest, String>>,
}

fn ReadRequest(stream: &mut TcpStream) -> Result<RecordedRequest, String> {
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
                .map(|s: &String| s.parse::<usize>())
                .transpose()
                .map_err(|err| err.to_string())?
                .unwrap_or(0);
            if length > 1_048_576 {
                return Err("Fixture request exceeded bound".into());
            }
            let mut body = vec![0; length];
            reader
                .read_exact(&mut body)
                .map_err(|err| err.to_string())?;
            return Ok(RecordedRequest {
                method,
                target,
                headers,
                body,
            });
        }
        let (name, value) = line.split_once(':').ok_or("Malformed header")?;
        headers.insert(name.to_ascii_lowercase(), value.trim().to_owned());
    }
    Err("Too many headers".into())
}

impl Mock {
    fn New(
        status: &'static str,
        contentType: &'static str,
        body: String,
    ) -> Result<Self, Box<dyn StdError>> {
        let listener = TcpListener::bind(("127.0.0.1", 0))?;
        let address = listener.local_addr()?;
        listener.set_nonblocking(true)?;
        let worker = thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(5);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(error)
                        if error.kind() == std::io::ErrorKind::WouldBlock
                            && Instant::now() < deadline =>
                    {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => return Err(format!("Fixture accept failed: {error}")),
                }
            };
            let request = ReadRequest(&mut stream)?;
            stream
                .set_write_timeout(Some(Duration::from_secs(5)))
                .map_err(|e| e.to_string())?;
            write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {contentType}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
                .map_err(|e| e.to_string())?;
            stream
                .write_all(body.as_bytes())
                .map_err(|e| e.to_string())?;
            stream.flush().map_err(|e| e.to_string())?;
            Ok(request)
        });
        Ok(Self {
            baseUrl: format!("http://{address}/v1"),
            worker,
        })
    }

    fn Json(body: Value) -> Result<Self, Box<dyn StdError>> {
        Self::New("200 OK", "application/json", body.to_string())
    }

    fn Client(&self) -> Result<Client, Error> {
        Client::New(
            Config::New("fixture")?
                .WithBaseUrl(&self.baseUrl)?
                .WithMaxRetries(0)?,
        )
    }

    fn Finish(self) -> Result<RecordedRequest, Box<dyn StdError>> {
        self.worker
            .join()
            .map_err(|_| "Fixture worker panicked")?
            .map_err(Into::into)
    }
}

fn ModelFixture() -> Value {
    json!({"id":"fixture-model","object":"model","created":10,"owned_by":"fixture","shutdown_date":null})
}

fn ResponseFixture() -> Value {
    json!({
        "id":"resp_fixture","object":"response","created_at":1.5,"model":"fixture-model","status":"completed",
        "output":[{"id":"msg_1","type":"message","role":"assistant","status":"completed","content":[
            {"type":"output_text","text":"Hello","annotations":[]},{"type":"output_text","text":" World","annotations":[]}
        ]}],
        "usage":{"input_tokens":2,"output_tokens":3,"total_tokens":5,
            "input_tokens_details":{"cached_tokens":1,"cache_write_tokens":0},
            "output_tokens_details":{"reasoning_tokens":0}}
    })
}

fn ChatFixture() -> Value {
    json!({
        "id":"chat_fixture","object":"chat.completion","created":10,"model":"fixture-model",
        "choices":[{"index":0,"finish_reason":"stop","message":{"role":"assistant","content":"Hello","refusal":null}}],
        "usage":{"completion_tokens":2,"prompt_tokens":3,"total_tokens":5}
    })
}

#[tokio::test]
async fn ModelsListRetrieveAndDelete() -> TestResult {
    let fixture = Mock::Json(json!({"object":"list","data":[ModelFixture()]}))?;
    let client = fixture.Client()?;
    let list = client.Models().List().await?;
    assert_eq!(list.data[0].id, "fixture-model");
    fixture.Finish()?.AssertRoute("GET", "/v1/models")?;

    let fixture = Mock::Json(ModelFixture())?;
    let client = fixture.Client()?;
    let model = client.Models().Retrieve("a/b +%").await?;
    assert_eq!(model.ownedBy, "fixture");
    fixture
        .Finish()?
        .AssertRoute("GET", "/v1/models/a%2Fb%20%2B%25")?;

    let fixture = Mock::Json(json!({"id":"fixture-model","deleted":true,"object":"model"}))?;
    let client = fixture.Client()?;
    assert!(client.Models().Delete("fixture-model").await?.deleted);
    fixture
        .Finish()?
        .AssertRoute("DELETE", "/v1/models/fixture-model")?;
    Ok(())
}

#[tokio::test]
async fn ResponsesCreateAndRetrieve() -> TestResult {
    let fixture = Mock::Json(ResponseFixture())?;
    let client = fixture.Client()?;
    let request = ResponseCreateRequest {
        instructions: Optional::Null,
        maxOutputTokens: Optional::Value(32),
        store: Optional::Value(false),
        tools: Some(vec![ResponseTool::Function(
            "lookup",
            Some(json!({"type":"object"})),
            Some(true),
        )]),
        ..ResponseCreateRequest::New("fixture-model", "Hello")
    };
    let response = client.Responses().Create(&request).await?;
    assert_eq!(response.OutputText(), "Hello World");
    assert_eq!(
        response.usage.as_ref().map(|usage| usage.totalTokens),
        Some(5)
    );
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("POST", "/v1/responses")?;
    assert_eq!(
        recorded.Json()?,
        json!({"model":"fixture-model","input":"Hello","instructions":null,
        "max_output_tokens":32,"store":false,
        "tools":[{"type":"function","name":"lookup","parameters":{"type":"object"},"strict":true}]})
    );

    let fixture = Mock::Json(ResponseFixture())?;
    let client = fixture.Client()?;
    let query = ResponseRetrieveQuery {
        include: vec![
            "reasoning.encrypted_content".into(),
            "message.output_text.logprobs".into(),
        ],
        includeObfuscation: Some(false),
        startingAfter: Some(0),
    };
    assert_eq!(
        client.Responses().Retrieve("r/1", &query).await?.id,
        "resp_fixture"
    );
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("GET", "/v1/responses/r%2F1")?;
    assert_eq!(
        recorded.Query()?,
        vec![
            ("include".into(), "reasoning.encrypted_content".into()),
            ("include".into(), "message.output_text.logprobs".into()),
            ("include_obfuscation".into(), "false".into()),
            ("starting_after".into(), "0".into()),
        ]
    );
    Ok(())
}

#[tokio::test]
async fn ResponsesDeleteCancelCompactAndCount() -> TestResult {
    let fixture = Mock::New("204 No Content", "application/json", String::new())?;
    let client = fixture.Client()?;
    client.Responses().Delete("resp_fixture").await?;
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("DELETE", "/v1/responses/resp_fixture")?;
    assert!(recorded.body.is_empty());

    let mut cancelled = ResponseFixture();
    cancelled["status"] = json!("cancelled");
    let fixture = Mock::Json(cancelled)?;
    let client = fixture.Client()?;
    assert_eq!(
        client
            .Responses()
            .Cancel("resp_fixture")
            .await?
            .status
            .as_deref(),
        Some("cancelled")
    );
    fixture
        .Finish()?
        .AssertRoute("POST", "/v1/responses/resp_fixture/cancel")?;

    let fixture = Mock::Json(
        json!({"id":"compacted","object":"response.compaction","created_at":1,
        "output":[],"usage":{"input_tokens":3,"output_tokens":2,"total_tokens":5}}),
    )?;
    let client = fixture.Client()?;
    let compact = ResponseCompactRequest {
        model: None,
        input: Optional::Value(ResponseInput::Text("shorten".into())),
        ..ResponseCompactRequest::default()
    };
    assert_eq!(
        client
            .Responses()
            .Compact(&compact)
            .await?
            .usage
            .totalTokens,
        5
    );
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("POST", "/v1/responses/compact")?;
    assert_eq!(recorded.Json()?, json!({"model":null,"input":"shorten"}));

    let fixture = Mock::Json(json!({"object":"response.input_tokens","input_tokens":7}))?;
    let client = fixture.Client()?;
    let count = InputTokenCountRequest {
        model: Optional::Value("fixture-model".into()),
        input: Optional::Value("Hello".into()),
        ..InputTokenCountRequest::default()
    };
    assert_eq!(
        client
            .Responses()
            .CountInputTokens(&count)
            .await?
            .inputTokens,
        7
    );
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("POST", "/v1/responses/input_tokens")?;
    assert_eq!(
        recorded.Json()?,
        json!({"model":"fixture-model","input":"Hello"})
    );
    Ok(())
}

#[tokio::test]
async fn ResponsesInputItemsCursor() -> TestResult {
    let fixture = Mock::Json(
        json!({"object":"list","has_more":true,"last_id":"opaque","data":[
            {"id":"item_1","type":"message","role":"user","content":[{"type":"input_text","text":"Hello"}]}
        ]}),
    )?;
    let client = fixture.Client()?;
    let query = ResponseInputItemsQuery {
        page: CursorQuery {
            after: Some("previous".into()),
            limit: Some(1),
            order: Some(PageOrder::Asc),
        },
        include: vec!["reasoning.encrypted_content".into()],
    };
    let page = client.Responses().ListInputItems("resp/1", &query).await?;
    assert_eq!(page.NextAfter()?, Some("item_1"));
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("GET", "/v1/responses/resp%2F1/input_items")?;
    assert_eq!(
        recorded.Query()?,
        vec![
            ("after".into(), "previous".into()),
            ("limit".into(), "1".into()),
            ("order".into(), "asc".into()),
            ("include".into(), "reasoning.encrypted_content".into())
        ]
    );
    Ok(())
}

#[tokio::test]
async fn ResponsesCreateAndResumeStream() -> TestResult {
    let body = format!(
        "data: {}\r\n\r\ndata: {}\r\n\r\ndata: [DONE]\r\n\r\n",
        json!({"type":"response.output_text.delta","sequence_number":1,"delta":"Hello","item_id":"msg_1","output_index":0,"content_index":0}),
        json!({"type":"response.completed","sequence_number":2,"response":ResponseFixture()})
    );
    let fixture = Mock::New("200 OK", "text/event-stream", body.clone())?;
    let client = fixture.Client()?;
    let mut stream = client
        .Responses()
        .CreateStream(&ResponseCreateRequest::New("fixture-model", "Hello"))
        .await?;
    let delta = stream
        .NextJson::<ResponseStreamEvent>()
        .await?
        .ok_or("Missing delta")?;
    assert_eq!(delta.TextDelta(), Some("Hello"));
    let done = stream
        .NextJson::<ResponseStreamEvent>()
        .await?
        .ok_or("Missing completion")?;
    assert_eq!(
        done.response
            .map(|response| response.OutputText())
            .as_deref(),
        Some("Hello World")
    );
    assert!(stream.NextJson::<ResponseStreamEvent>().await?.is_none());
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("POST", "/v1/responses")?;
    recorded.AssertSse();
    assert_eq!(
        recorded.Json()?,
        json!({"model":"fixture-model","input":"Hello","stream":true})
    );

    let fixture = Mock::New("200 OK", "text/event-stream", body)?;
    let client = fixture.Client()?;
    let query = ResponseRetrieveQuery {
        startingAfter: Some(1),
        ..ResponseRetrieveQuery::default()
    };
    let mut stream = client
        .Responses()
        .RetrieveStream("resp_fixture", &query)
        .await?;
    assert_eq!(
        stream
            .NextJson::<ResponseStreamEvent>()
            .await?
            .and_then(|event| event.sequenceNumber),
        Some(1)
    );
    stream.Close();
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("GET", "/v1/responses/resp_fixture")?;
    recorded.AssertSse();
    assert_eq!(
        recorded.Query()?,
        vec![
            ("starting_after".into(), "1".into()),
            ("stream".into(), "true".into())
        ]
    );
    Ok(())
}

#[tokio::test]
async fn ChatCreateAndRetrieve() -> TestResult {
    let fixture = Mock::Json(ChatFixture())?;
    let client = fixture.Client()?;
    let request = ChatCompletionCreateRequest {
        maxCompletionTokens: Optional::Value(20),
        stop: Optional::Null,
        store: Optional::Value(true),
        ..ChatCompletionCreateRequest::New(
            "fixture-model",
            vec![
                ChatInputMessage::SystemText("Be concise"),
                ChatInputMessage::UserText("Hi"),
            ],
        )
    };
    let completion = client.ChatCompletions().Create(&request).await?;
    assert_eq!(
        completion.choices[0].message.content.as_deref(),
        Some("Hello")
    );
    assert_eq!(
        completion.usage.as_ref().map(|usage| usage.totalTokens),
        Some(5)
    );
    let captured = fixture.Finish()?;
    captured.AssertRoute("POST", "/v1/chat/completions")?;
    assert_eq!(
        captured.Json()?,
        json!({"model":"fixture-model","messages":[{"role":"system","content":"Be concise"},{"role":"user","content":"Hi"}],
        "max_completion_tokens":20,"stop":null,"store":true})
    );

    let fixture = Mock::Json(ChatFixture())?;
    let client = fixture.Client()?;
    assert_eq!(
        client.ChatCompletions().Retrieve("c/1").await?.id,
        "chat_fixture"
    );
    fixture
        .Finish()?
        .AssertRoute("GET", "/v1/chat/completions/c%2F1")?;
    Ok(())
}

#[tokio::test]
async fn ChatUpdateListDeleteAndMessages() -> TestResult {
    let fixture = Mock::Json(ChatFixture())?;
    let client = fixture.Client()?;
    client
        .ChatCompletions()
        .Update("chat_fixture", None)
        .await?;
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("POST", "/v1/chat/completions/chat_fixture")?;
    assert_eq!(recorded.Json()?, json!({"metadata":null}));

    let fixture = Mock::Json(json!({"object":"list","has_more":true,"data":[ChatFixture()]}))?;
    let client = fixture.Client()?;
    let query = ChatListQuery {
        page: CursorQuery {
            after: Some("previous".into()),
            limit: Some(0),
            order: Some(PageOrder::Desc),
        },
        model: Some("fixture model".into()),
        metadata: Some(Metadata::from([("key with space".into(), "A+B".into())])),
    };
    let page = client.ChatCompletions().List(&query).await?;
    assert_eq!(page.NextAfter()?, Some("chat_fixture"));
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("GET", "/v1/chat/completions")?;
    assert_eq!(
        recorded.Query()?,
        vec![
            ("after".into(), "previous".into()),
            ("limit".into(), "0".into()),
            ("order".into(), "desc".into()),
            ("model".into(), "fixture model".into()),
            ("metadata[key with space]".into(), "A+B".into())
        ]
    );

    let fixture =
        Mock::Json(json!({"object":"chat.completion.deleted","id":"chat_fixture","deleted":true}))?;
    let client = fixture.Client()?;
    assert!(
        client
            .ChatCompletions()
            .Delete("chat_fixture")
            .await?
            .deleted
    );
    fixture
        .Finish()?
        .AssertRoute("DELETE", "/v1/chat/completions/chat_fixture")?;

    let fixture = Mock::Json(
        json!({"object":"list","has_more":true,"data":[{"id":"msg","role":"assistant","content":"Hello","content_parts":[]}]}),
    )?;
    let client = fixture.Client()?;
    let messages = client
        .ChatCompletions()
        .ListMessages("chat_fixture", &CursorQuery::default())
        .await?;
    assert_eq!(messages.NextAfter()?, Some("msg"));
    assert_eq!(messages.data[0].message.content.as_deref(), Some("Hello"));
    fixture
        .Finish()?
        .AssertRoute("GET", "/v1/chat/completions/chat_fixture/messages")?;
    Ok(())
}

#[tokio::test]
async fn ChatStreamTypedChunksAndDone() -> TestResult {
    let chunk = json!({"id":"chunk","object":"chat.completion.chunk","created":1,"model":"fixture-model",
        "choices":[{"index":0,"delta":{"role":"assistant","content":"Hi","tool_calls":[{"index":0,"id":"call","type":"function","function":{"name":"lookup","arguments":"{\"x\":"}}]},"finish_reason":null}]} );
    let finalChunk = json!({"id":"chunk","object":"chat.completion.chunk","created":1,"model":"fixture-model",
        "choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"function":{"arguments":"1}"}}]},"finish_reason":"tool_calls"}],
        "usage":{"completion_tokens":3,"prompt_tokens":4,"total_tokens":7}});
    let body = format!("data: {chunk}\n\ndata: {finalChunk}\n\ndata: [DONE]\n\n");
    let fixture = Mock::New("200 OK", "text/event-stream", body)?;
    let client = fixture.Client()?;
    let mut stream = client
        .ChatCompletions()
        .CreateStream(&ChatCompletionCreateRequest::New(
            "fixture-model",
            vec![ChatInputMessage::UserText("Hi")],
        ))
        .await?;
    let first = stream
        .NextJson::<ChatCompletionChunk>()
        .await?
        .ok_or("Missing first chunk")?;
    assert_eq!(first.choices[0].delta.content.as_deref(), Some("Hi"));
    let tools = first.choices[0]
        .delta
        .toolCalls
        .as_ref()
        .ok_or("Missing tools")?;
    assert_eq!(tools[0].id.as_deref(), Some("call"));
    let last = stream
        .NextJson::<ChatCompletionChunk>()
        .await?
        .ok_or("Missing last chunk")?;
    assert_eq!(last.choices[0].finishReason.as_deref(), Some("tool_calls"));
    assert_eq!(last.usage.map(|usage| usage.totalTokens), Some(7));
    assert!(stream.NextJson::<ChatCompletionChunk>().await?.is_none());
    let recorded = fixture.Finish()?;
    recorded.AssertRoute("POST", "/v1/chat/completions")?;
    recorded.AssertSse();
    assert_eq!(
        recorded.Json()?,
        json!({"model":"fixture-model","messages":[{"role":"user","content":"Hi"}],"stream":true})
    );
    Ok(())
}

#[tokio::test]
async fn RejectsMissingIdsAndInvalidRequestBeforeDispatch() -> TestResult {
    let client = Client::New(
        Config::New("fixture")?
            .WithBaseUrl("http://127.0.0.1:1/v1")?
            .WithMaxRetries(0)?,
    )?;
    assert!(matches!(
        client.Models().Retrieve("").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .Responses()
            .Retrieve("..", &ResponseRetrieveQuery::default())
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client.Responses().Cancel("").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client.ChatCompletions().Delete("").await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .ChatCompletions()
            .Create(&ChatCompletionCreateRequest::New(
                "",
                vec![ChatInputMessage::UserText("fixture")]
            ))
            .await,
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        client
            .Responses()
            .Create(&ResponseCreateRequest::New("", "input"))
            .await,
        Err(Error::InvalidRequest(_))
    ));
    Ok(())
}

#[tokio::test]
async fn PinnedResponseRetrieveIncludeRepeatedAndStreamMode() -> TestResult {
    let id = "resp_677efb5139a88190b512bc3fef8e535d";
    let query = ResponseRetrieveQuery {
        include: vec!["file_search_call.results".into()],
        includeObfuscation: Some(true),
        startingAfter: Some(0),
    };
    let fixture = Mock::Json(ResponseFixture())?;
    let response = fixture.Client()?.Responses().Retrieve(id, &query).await?;
    assert_eq!(response.id, "resp_fixture");
    let call = fixture.Finish()?;
    call.AssertRoute("GET", &format!("/v1/responses/{id}"))?;
    assert_eq!(
        call.Query()?,
        vec![
            ("include".into(), "file_search_call.results".into()),
            ("include_obfuscation".into(), "true".into()),
            ("starting_after".into(), "0".into())
        ]
    );
    let fixture = Mock::New("200 OK", "text/event-stream", "data: [DONE]\n\n".into())?;
    let mut stream = fixture
        .Client()?
        .Responses()
        .RetrieveStream(id, &query)
        .await?;
    stream.Close();
    assert!(stream.IsClosed());
    let call = fixture.Finish()?;
    call.AssertRoute("GET", &format!("/v1/responses/{id}"))?;
    call.AssertSse();
    assert_eq!(
        call.Query()?,
        vec![
            ("include".into(), "file_search_call.results".into()),
            ("include_obfuscation".into(), "true".into()),
            ("starting_after".into(), "0".into()),
            ("stream".into(), "true".into())
        ]
    );
    Ok(())
}

#[tokio::test]
async fn PinnedResponseInputItemsExplicitZeroAndInclude() -> TestResult {
    let fixture = Mock::Json(
        json!({"object":"list","data":[{"id":"item_fixture","type":"message","role":"assistant","status":"completed","content":[]}],"has_more":false}),
    )?;
    let query = ResponseInputItemsQuery {
        page: CursorQuery {
            after: Some("after".into()),
            limit: Some(0),
            order: Some(PageOrder::Asc),
        },
        include: vec!["file_search_call.results".into()],
    };
    let page = fixture
        .Client()?
        .Responses()
        .ListInputItems("response_id", &query)
        .await?;
    assert_eq!(page.data.len(), 1);
    let call = fixture.Finish()?;
    call.AssertRoute("GET", "/v1/responses/response_id/input_items")?;
    assert_eq!(
        call.Query()?,
        vec![
            ("after".into(), "after".into()),
            ("limit".into(), "0".into()),
            ("order".into(), "asc".into()),
            ("include".into(), "file_search_call.results".into())
        ]
    );
    Ok(())
}
