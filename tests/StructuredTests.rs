#[allow(dead_code)]
#[path = "IndexedSupport/mod.rs"]
mod IndexedSupport;
use IndexedSupport::*;
use openai::{
    Chat::{ChatCompletionCreateRequest, ChatFunctionDefinition, ChatInputMessage, ChatTool},
    Client, Config, Error,
    Models::Optional,
    RequestOptions,
    Responses::{ResponseCreateRequest, ResponseTool},
    Structured::{NormalizeStrictJsonSchema, OpenAIJsonSchema, SchemaLimits},
    StructuredChat::{ChatAccumulator, StrictChatFunction},
    StructuredResponses::{
        LooseResponseOutputText, ParseStructuredResponse, ProjectResponseOutput,
        StrictResponseFunction,
    },
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Debug, PartialEq, Deserialize, Serialize)]
struct Location {
    city: String,
    temperature: f64,
    units: String,
}
impl OpenAIJsonSchema for Location {
    fn SchemaName() -> &'static str {
        "Location"
    }
    fn JsonSchema() -> Value {
        json!({"type":"object","properties":{"city":{"type":"string"},"temperature":{"type":"number"},"units":{"type":"string","enum":["c","f"]}}})
    }
}
#[derive(Debug, PartialEq, Deserialize, Serialize)]
struct WeatherArgs {
    city: String,
    state: String,
}
impl OpenAIJsonSchema for WeatherArgs {
    fn SchemaName() -> &'static str {
        "WeatherArgs"
    }
    fn JsonSchema() -> Value {
        json!({"type":"object","properties":{"city":{"type":"string"},"state":{"type":"string"}}})
    }
}
fn Limits() -> SchemaLimits {
    SchemaLimits::default()
}
fn ChatRequest() -> ChatCompletionCreateRequest {
    ChatCompletionCreateRequest::New(
        "gpt-4o-2024-08-06",
        vec![ChatInputMessage::UserText("What's the weather like in SF?")],
    )
}
fn Completion(choices: Value) -> Value {
    json!({"id":"chatcmpl_fixture","object":"chat.completion","created":1727346163,"model":"gpt-4o-2024-08-06","choices":choices,"usage":{"prompt_tokens":79,"completion_tokens":12,"total_tokens":91},"system_fingerprint":"fp_fixture"})
}
fn Choice(index: u32, message: Value, finish: &str) -> Value {
    json!({"index":index,"message":message,"finish_reason":finish,"logprobs":null})
}
fn Chunk(choices: Value) -> Value {
    json!({"object":"chat.completion.chunk","id":"chat_fixture","created":1,"model":"gpt-fixture","choices":choices,"obfuscation":"padding"})
}
fn Delta(index: u32, delta: Value, finish: Option<&str>) -> Value {
    json!({"index":index,"delta":delta,"finish_reason":finish})
}
fn Sse(values: &[Value], done: bool) -> String {
    let mut text = values
        .iter()
        .map(|value| format!("data: {}\r\n\r\n", value))
        .collect::<String>();
    if done {
        text.push_str("data: [DONE]\r\n\r\n");
    }
    text
}

#[test]
fn StrictSchemaNormalizesNestedPropertiesDefinitionsAllOfAndRefSiblings() -> TestResult {
    let input = json!({"type":"object","$defs":{"A":{"type":"object","properties":{"name":{"type":"string","default":null}}}},
        "properties":{"wrapped":{"$ref":"#/$defs/A","description":"override"},"sequence":{"type":"array","items":{"type":"object","properties":{"x":{"type":"boolean"}}}},"single":{"allOf":[{"type":"object","properties":{"a":{"anyOf":[{"type":"string"},{"type":"null","default":null}]}}}]}}});
    let original = input.clone();
    let output = NormalizeStrictJsonSchema(&input, Limits())?;
    assert_eq!(input, original);
    assert_eq!(output["additionalProperties"], false);
    assert_eq!(output["required"], json!(["sequence", "single", "wrapped"]));
    assert_eq!(output.pointer("/$defs/A/required"), Some(&json!(["name"])));
    assert_eq!(
        output.pointer("/properties/wrapped/description"),
        Some(&json!("override"))
    );
    assert!(output.pointer("/properties/wrapped/$ref").is_none());
    assert_eq!(
        output.pointer("/properties/wrapped/additionalProperties"),
        Some(&json!(false))
    );
    assert!(output.pointer("/$defs/A/properties/name/default").is_none());
    assert!(output.pointer("/properties/single/allOf").is_none());
    assert_eq!(
        output.pointer("/properties/single/required"),
        Some(&json!(["a"]))
    );
    assert_eq!(
        output.pointer("/properties/sequence/items/additionalProperties"),
        Some(&json!(false))
    );
    Ok(())
}
fn Discriminated() -> Value {
    json!({"$defs":{"Cat":{"type":"object","properties":{"kind":{"type":"string","const":"cat"}}},"Dog":{"type":"object","properties":{"kind":{"type":"string","const":"dog"}}}},
        "type":"object","properties":{"pet":{"oneOf":[{"$ref":"#/$defs/Cat"},{"$ref":"#/$defs/Dog"}],"discriminator":{"propertyName":"kind","mapping":{"cat":"#/$defs/Cat","dog":"#/$defs/Dog"}}}}})
}
#[test]
fn StrictSchemaDisjointTagGuardAndReferenceBounds() -> TestResult {
    let schema = Discriminated();
    let normalized = NormalizeStrictJsonSchema(&schema, Limits())?;
    assert_eq!(
        normalized["properties"]["pet"]["anyOf"],
        schema["properties"]["pet"]["oneOf"]
    );
    assert!(normalized["properties"]["pet"].get("oneOf").is_none());
    let mut overlapping = schema.clone();
    overlapping["$defs"]["Dog"]["properties"]["kind"]["const"] = json!("cat");
    assert!(
        NormalizeStrictJsonSchema(&overlapping, Limits())?["properties"]["pet"]
            .get("oneOf")
            .is_some()
    );
    let mut external = schema.clone();
    external["$id"] = json!("example");
    assert!(
        NormalizeStrictJsonSchema(&external, Limits())?["properties"]["pet"]
            .get("oneOf")
            .is_some()
    );
    let cyclic = json!({"$defs":{"A":{"type":"object","properties":{"child":{"$ref":"#/$defs/A","description":"recursive sibling"}}}},"$ref":"#/$defs/A","description":"root"});
    assert!(
        NormalizeStrictJsonSchema(
            &cyclic,
            SchemaLimits {
                maxRefExpansions: 2,
                ..Limits()
            }
        )
        .is_err()
    );
    assert!(
        NormalizeStrictJsonSchema(
            &json!({"$ref":"https://example.invalid/schema","description":"no fetch"}),
            Limits()
        )
        .is_err()
    );
    assert!(
        NormalizeStrictJsonSchema(
            &schema,
            SchemaLimits {
                maxNodes: 2,
                ..Limits()
            }
        )
        .is_err()
    );
    Ok(())
}
#[tokio::test]
async fn PinnedChatTypedMultipleChoicesRefusalStrictArgumentsAndHelperHeader() -> TestResult {
    let body = Completion(json!([
        Choice(
            0,
            json!({"role":"assistant","content":"{\"city\":\"San Francisco\",\"temperature\":20.0,\"units\":\"c\"}"}),
            "stop"
        ),
        Choice(
            1,
            json!({"role":"assistant","content":null,"refusal":"refused"}),
            "stop"
        ),
        Choice(
            2,
            json!({"role":"assistant","tool_calls":[{"id":"call_fixture","type":"function","function":{"name":"get_weather","arguments":"{\"city\":\"San Francisco\",\"state\":\"CA\"}"}}]}),
            "tool_calls"
        )
    ]));
    let mock = Mock::New(&body.to_string())?;
    let client = mock.Client()?;
    let mut request = ChatRequest();
    request.tools = Some(vec![StrictChatFunction::<WeatherArgs>(
        "get_weather",
        None,
        Limits(),
    )?]);
    let result = client
        .ChatCompletions()
        .Parse::<Location>(&request, Limits(), RequestOptions::New())
        .await?;
    assert_eq!(
        result.choices[0].parsed,
        Some(Location {
            city: "San Francisco".into(),
            temperature: 20.0,
            units: "c".into()
        })
    );
    assert_eq!(result.choices[1].parsed, None);
    assert_eq!(
        result.completion.choices[1].message.refusal.as_deref(),
        Some("refused")
    );
    assert_eq!(
        result.choices[2].functionArguments[0].Decode::<WeatherArgs>()?,
        Some(WeatherArgs {
            city: "San Francisco".into(),
            state: "CA".into()
        })
    );
    let record = mock.Finish()?;
    let wire: Value = serde_json::from_slice(&record.body)?;
    assert_eq!(record.target, "/v1/chat/completions");
    assert_eq!(
        record
            .headers
            .get("x-stainless-helper-method")
            .map(String::as_str),
        Some("chat.completions.parse")
    );
    assert_eq!(wire["response_format"]["json_schema"]["name"], "Location");
    assert_eq!(wire["response_format"]["json_schema"]["strict"], true);
    assert_eq!(
        wire["response_format"]["json_schema"]["schema"]["additionalProperties"],
        false
    );
    assert_eq!(
        wire["tools"][0]["function"]["parameters"]["required"],
        json!(["city", "state"])
    );
    assert!(request.responseFormat.is_none());
    Ok(())
}
#[tokio::test]
async fn PinnedChatNonStrictPreflightAndLengthFailure() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let mut req = ChatRequest();
    req.messages.clear();
    req.tools = Some(vec![ChatTool::Function(ChatFunctionDefinition {
        name: "get_weather".into(),
        description: None,
        parameters: Some(json!({})),
        strict: Optional::Missing,
    })]);
    assert!(matches!(
        client
            .ChatCompletions()
            .Parse::<Location>(&req, Limits(), RequestOptions::New())
            .await,
        Err(Error::InvalidRequest(ref message)) if message=="`get_weather` is not strict. Only `strict` function tools can be auto-parsed"
    ));
    let body = Completion(json!([Choice(
        0,
        json!({"role":"assistant","content":"{\""}),
        "length"
    )]));
    let mock = Mock::New(&body.to_string())?;
    let client = mock.Client()?;
    let mut lengthRequest = ChatRequest();
    lengthRequest.maxTokens = Optional::Value(1);
    let error = client
        .ChatCompletions()
        .Parse::<Location>(&lengthRequest, Limits(), RequestOptions::New())
        .await
        .unwrap_err();
    let Error::ChatFinish(failure) = error else {
        panic!("Unexpected error");
    };
    assert_eq!(failure.reason, openai::ChatFinishReason::Length);
    assert_eq!(failure.Snapshot()["choices"][0]["finish_reason"], "length");
    assert!(!format!("{failure:?}").contains("chatcmpl_fixture"));
    let record = mock.Finish()?;
    assert_eq!(record.target, "/v1/chat/completions");
    assert_eq!(
        serde_json::from_slice::<Value>(&record.body)?["max_tokens"],
        1
    );
    Ok(())
}
#[tokio::test]
async fn ParseToolsDoesNotParsePlainTextAndPreservesUnknownTool() -> TestResult {
    let body = Completion(json!([Choice(
        0,
        json!({"role":"assistant","content":"plain text","tool_calls":[{"id":"call_fixture","type":"function","function":{"name":"unknown","arguments":"not json"}}]}),
        "stop"
    )]));
    let mock = Mock::New(&body.to_string())?;
    let client = mock.Client()?;
    let result = client
        .ChatCompletions()
        .ParseTools(&ChatRequest(), RequestOptions::New())
        .await?;
    assert!(result.choices[0].parsed.is_none());
    assert!(result.choices[0].functionArguments[0].arguments.is_none());
    assert_eq!(
        result.completion.choices[0].message.content.as_deref(),
        Some("plain text")
    );
    let req: Value = serde_json::from_slice(&mock.Finish()?.body)?;
    assert!(req.get("response_format").is_none());
    Ok(())
}
#[tokio::test]
async fn ChatManagedStreamDuplicateInitialToolIndexFragmentsAndUsage() -> TestResult {
    let first = Chunk(json!([Delta(
        0,
        json!({"role":"assistant","content":"{\"city\":","future":{"value":"a"},"tool_calls":[
            {"index":0,"id":"call_","type":"function","function":{"name":"get_","arguments":"{\"city\":\"San "}},
            {"index":0,"id":"fixture","function":{"name":"weather","arguments":"Francisco\","}}
        ]}),
        None
    )]));
    let final_chunk = Chunk(json!([Delta(
        0,
        json!({"content":"\"SF\",\"temperature\":20,\"units\":\"c\"}","future":{"value":"b"},"tool_calls":[{"index":0,"function":{"arguments":"\"state\":\"CA\"}"}}]}),
        Some("tool_calls")
    )]));
    let mut usage = Chunk(json!([]));
    usage["usage"] = json!({"prompt_tokens":2,"completion_tokens":3,"total_tokens":5});
    let mock = Mock::Sse(&Sse(&[first, final_chunk, usage], true))?;
    let client = mock.Client()?;
    let mut req = ChatRequest();
    req.tools = Some(vec![StrictChatFunction::<WeatherArgs>(
        "get_weather",
        None,
        Limits(),
    )?]);
    let mut reader = client
        .ChatCompletions()
        .Stream::<Location>(&req, Limits(), RequestOptions::New())
        .await?;
    assert!(!reader.IsClosed());
    assert!(reader.Next().await?.is_some());
    let snapshot = reader.Snapshot().ok_or("missing snapshot")?;
    assert_eq!(
        snapshot["choices"][0]["message"]["tool_calls"][0]["id"],
        "call_fixture"
    );
    assert_eq!(
        snapshot["choices"][0]["message"]["tool_calls"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert!(snapshot.get("obfuscation").is_none());
    let result = reader.Collect().await?;
    assert_eq!(result.choices[0].parsed.as_ref().unwrap().city, "SF");
    assert_eq!(
        result.choices[0].functionArguments[0].Decode::<WeatherArgs>()?,
        Some(WeatherArgs {
            city: "San Francisco".into(),
            state: "CA".into()
        })
    );
    assert_eq!(result.completion.usage.as_ref().unwrap().totalTokens, 5);
    assert_eq!(
        result.completion.choices[0].message.additional["future"],
        json!({"value":"ab"})
    );
    let record = mock.Finish()?;
    assert_eq!(
        record
            .headers
            .get("x-stainless-helper-method")
            .map(String::as_str),
        Some("chat.completions.stream")
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&record.body)?["stream"],
        true
    );
    Ok(())
}
#[test]
fn ChatAccumulatorRejectsSparseIndexAndPreservesPreviousSnapshot() -> TestResult {
    let mut acc = ChatAccumulator::New(Limits())?;
    acc.Accept(&Chunk(json!([Delta(
        0,
        json!({"role":"assistant","content":"ok"}),
        None
    )])))?;
    let before = acc.Snapshot();
    assert!(
        acc.Accept(&Chunk(json!([Delta(
            0,
            json!({"tool_calls":[{"index":2,"id":"invalid","type":"function"}]}),
            None
        )])))
        .is_err()
    );
    assert_eq!(acc.Snapshot(), before);
    assert!(acc.Finish().is_err());
    Ok(())
}
#[tokio::test]
async fn ManagedChatRejectsEofBeforeDoneAndCloses() -> TestResult {
    let mock = Mock::Sse(&Sse(
        &[Chunk(json!([Delta(
            0,
            json!({"role":"assistant","content":"{}"}),
            Some("stop")
        )]))],
        false,
    ))?;
    let client = mock.Client()?;
    let mut reader = client
        .ChatCompletions()
        .Stream::<Location>(&ChatRequest(), Limits(), RequestOptions::New())
        .await?;
    assert!(reader.Next().await?.is_some());
    assert!(reader.Next().await.is_err());
    assert!(reader.IsClosed());
    mock.Finish()?;
    Ok(())
}
fn Response(output: Value) -> Value {
    json!({"id":"resp_fixture","object":"response","created_at":1,"model":"gpt-fixture","status":"completed","output":output})
}
#[tokio::test]
async fn ResponseStructuredPhaseNamespaceAndRawPreservation() -> TestResult {
    let raw = Response(json!([
        {"type":"message","phase":"commentary","content":[{"type":"output_text","text":"not JSON"}]},
        {"type":"message","phase":"final_answer","content":[{"type":"output_text","text":"{\"city\":\"SF\",\"temperature\":20,\"units\":\"c\"}"}]},
        {"type":"message","phase":null,"content":[{"type":"output_text","text":"{\"city\":\"NY\",\"temperature\":5,\"units\":\"c\"}"},{"type":"refusal","refusal":"no"}]},
        {"type":"function_call","name":"get_weather","namespace":"weather","call_id":"call_fixture","arguments":"{\"city\":\"SF\",\"state\":\"CA\"}"},
        {"type":"function_call","name":"get_weather","namespace":"foreign","call_id":"call_unknown","arguments":"not JSON"},
        {"type":"future","x":{"unknown":true}}
    ]));
    let mock = Mock::New(&raw.to_string())?;
    let client = mock.Client()?;
    let mut req = ResponseCreateRequest::New("gpt-fixture", "Weather");
    req.tools = Some(vec![
        ResponseTool::Raw(
            json!({"type":"namespace","name":"weather","tools":[{"type":"function","name":"get_weather","strict":true,"parameters":WeatherArgs::JsonSchema()}]}),
        ),
        StrictResponseFunction::<WeatherArgs>("get_weather", Limits())?,
    ]);
    let parsed = client
        .Responses()
        .Parse::<Location>(&req, Limits(), RequestOptions::New())
        .await?;
    assert_eq!(parsed.raw, raw);
    assert_eq!(parsed.texts.len(), 2);
    assert_eq!(parsed.OutputParsed().unwrap().city, "SF");
    assert_eq!(parsed.texts[1].value.city, "NY");
    assert_eq!(
        parsed.functions[0].Decode::<WeatherArgs>()?,
        Some(WeatherArgs {
            city: "SF".into(),
            state: "CA".into()
        })
    );
    assert!(parsed.functions[1].arguments.is_none());
    assert_eq!(
        parsed.response.output[5].additional["x"],
        json!({"unknown":true})
    );
    let record = mock.Finish()?;
    let wire: Value = serde_json::from_slice(&record.body)?;
    assert_eq!(wire["text"]["format"]["strict"], true);
    assert_eq!(wire["text"]["format"]["name"], "Location");
    assert_eq!(
        wire["text"]["format"]["schema"]["additionalProperties"],
        false
    );
    Ok(())
}
#[test]
fn LooseNullableResponseOutputDoesNotMutateRaw() -> TestResult {
    let raw = json!({"output":[{"type":"message","content":[{"type":"output_text","text":null},{"type":"output_text"},{"type":"output_text","text":"A"},{"type":"refusal","refusal":"no"},{"type":"output_text","text":"B"}]},{"type":"message","content":null}]});
    let before = raw.clone();
    assert_eq!(LooseResponseOutputText(&raw), "AB");
    assert_eq!(raw, before);
    let minimal = json!({"output":null});
    let projection =
        ProjectResponseOutput::<Value>(&minimal, &ResponseCreateRequest::default(), false)?;
    assert!(projection.output.is_empty());
    assert_eq!(minimal, json!({"output":null}));
    let item = json!({"type":"program","custom":{"future":true}});
    let minimal = json!({"output":[item.clone()]});
    let projected =
        ProjectResponseOutput::<Value>(&minimal, &ResponseCreateRequest::default(), false)?;
    assert_eq!(projected.output, vec![item]);
    let raw = Response(Value::Null);
    let parsed = ParseStructuredResponse::<Location>(
        raw.clone(),
        &ResponseCreateRequest::New("gpt-fixture", "fixture"),
    )?;
    assert_eq!(parsed.raw, raw);
    assert!(parsed.response.output.is_empty());
    assert!(parsed.texts.is_empty());
    Ok(())
}
#[tokio::test]
async fn ResponseManagedStreamCompletedOnlyAndClosed() -> TestResult {
    let response = Response(
        json!([{"type":"message","content":[{"type":"output_text","text":"{\"city\":\"SF\",\"temperature\":20,\"units\":\"c\"}"}]}]),
    );
    for kind in [
        "response.completed",
        "response.incomplete",
        "response.failed",
    ] {
        let mock = Mock::Sse(&Sse(
            &[json!({"type":kind,"response":response,"sequence_number":1})],
            false,
        ))?;
        let client = mock.Client()?;
        let mut stream = client
            .Responses()
            .Stream::<Location>(
                &ResponseCreateRequest::New("gpt-fixture", "fixture"),
                Limits(),
                RequestOptions::New(),
            )
            .await?;
        let event = stream.Next().await?.ok_or("missing terminal event")?;
        assert_eq!(event.kind, kind);
        assert!(stream.IsClosed());
        assert!(stream.Next().await?.is_none());
        if kind == "response.completed" {
            assert_eq!(
                stream
                    .Final()
                    .and_then(|v| v.OutputParsed())
                    .map(|v| v.city.as_str()),
                Some("SF")
            );
            assert_eq!(stream.Collect().await?.raw, response);
        } else {
            assert!(stream.Final().is_none());
            assert!(stream.Collect().await.is_err());
        }
        assert_eq!(
            serde_json::from_slice::<Value>(&mock.Finish()?.body)?["stream"],
            true
        );
    }
    Ok(())
}

#[tokio::test]
async fn PinnedResponseNullableOutputAllSixSourceCases() -> TestResult {
    let cases = [
        (
            json!([{"text":"hello"},{"text":null},{"text":" world"}]),
            "hello world",
        ),
        (json!([{"text":null},{"text":null}]), ""),
        (json!([{},{"text":"hello"}]), "hello"),
        (json!([{"text":"hello"},{"text":" world"}]), "hello world"),
        (json!([{"text":""}]), ""),
        (json!([]), ""),
    ];
    for (fields, expected) in cases {
        let content = fields
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let mut item = json!({"type":"output_text","annotations":[]});
                for (k, v) in f.as_object().unwrap() {
                    item[k] = v.clone();
                }
                item
            })
            .collect::<Vec<_>>();
        let original = json!({"output":[{"type":"message","role":"assistant","content":content}]});
        let mock = Mock::New(&original.to_string())?;
        let client = mock.Client()?;
        let value = client
            .Responses()
            .CreateLoose(
                &ResponseCreateRequest::New("gpt-4o-mini", "Say hello"),
                RequestOptions::New(),
            )
            .await?;
        assert_eq!(value, original);
        assert_eq!(LooseResponseOutputText(&value), expected);
        assert_eq!(value, original);
        let record = mock.Finish()?;
        assert_eq!(record.target, "/v1/responses");
        assert_eq!(
            serde_json::from_slice::<Value>(&record.body)?["input"],
            "Say hello"
        );
    }
    Ok(())
}
#[test]
fn PinnedResponseProgramItemsExactBothVariantsAndNullOutput() -> TestResult {
    let items = [
        json!({"id":"prog_123","call_id":"call_123","code":"return 42","fingerprint":"fp_123","type":"program"}),
        json!({"id":"prog_out_123","call_id":"call_123","result":"42","status":"completed","type":"program_output"}),
    ];
    for item in items {
        let raw = json!({"output":[item.clone()]});
        let projected =
            ProjectResponseOutput::<Value>(&raw, &ResponseCreateRequest::default(), false)?;
        assert_eq!(projected.output, vec![item]);
    }
    let raw = json!({"output":null});
    assert!(
        ProjectResponseOutput::<Value>(&raw, &ResponseCreateRequest::default(), false)?
            .output
            .is_empty()
    );
    Ok(())
}
#[tokio::test]
async fn StrictCommonConversationTypeConsumerRetypesActualPreparedRoute() -> TestResult {
    use openai::{
        CommonPublicTypes::PublicConversationsConversationItem,
        IndexedResources::GenConversationsItemsRetrieveRequest,
    };
    let raw = json!({"id":"prog_123","call_id":"call_123","code":"return 42","fingerprint":"fp_123","type":"program"});
    let mock = Mock::New(&raw.to_string())?;
    let client = mock.Client()?;
    let params: GenConversationsItemsRetrieveRequest =
        serde_json::from_value(json!({"include":["file_search_call.results"]}))?;
    let plan = client
        .Conversations()
        .Items()
        .PrepareRetrieve("conv_fixture", "item_fixture", &params)?
        .DecodeAs::<PublicConversationsConversationItem>();
    let result = plan.Send(&client).await?;
    assert_eq!(serde_json::to_value(result)?["code"], "return 42");
    let record = mock.Finish()?;
    let url = reqwest::Url::parse(&format!("http://fixture{}", record.target))?;
    assert_eq!(
        url.path(),
        "/v1/conversations/conv_fixture/items/item_fixture"
    );
    assert_eq!(
        url.query_pairs()
            .find(|(k, _)| k == "include")
            .map(|(_, v)| v.into_owned())
            .as_deref(),
        Some("file_search_call.results")
    );
    Ok(())
}
