// Source-literal predispatch negative cases. No provider network.
use openai::{Client, Config, Error};
type TestResult = Result<(), Box<dyn std::error::Error>>;
use openai::StrictStableResources as StrictStable;
#[tokio::test]
async fn PinnedStrictStablePath04E0274C847F2345() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Uploads().PrepareCancel(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Uploads().Cancel("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath07E1D3EBEB7C757E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath16D2E587315A9C30() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Audio().VoiceConsents().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `consent_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Audio().VoiceConsents().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `consent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath189AD3D339160FE5() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareRetrieve("", "vsfb_abc123"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().Retrieve("", "vsfb_abc123").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath1936282C9CC787A4() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Models().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `model` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Models().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `model` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath1A7C3DC7D303675E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFilesUpdateRequest =
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareUpdate("", "file-abc123", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Update("", "file-abc123", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath1AACFD2ABEB22E00() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFileBatchesCreateRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath1EC7CAA7D8DF99A4() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareDelete("", "file_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Delete("", "file_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath2717D95D72BB164F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath33CD77D2337A3585() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareRetrieve("vs_abc123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().Retrieve("vs_abc123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath4686F07C61A70A84() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenUploadsCompleteRequest =
        serde_json::from_str(r#"{"part_ids":["string"]}"#)?;
    assert!(
        matches!(client.StrictStable().Uploads().PrepareComplete("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Uploads().Complete("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `upload_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath4A39A03E076ABEDD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenAudioVoiceConsentsUpdateRequest =
        serde_json::from_str(r#"{"name":"name"}"#)?;
    assert!(
        matches!(client.StrictStable().Audio().VoiceConsents().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `consent_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Audio().VoiceConsents().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `consent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath4ACE2908E0BB065D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Chat().Completions().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Chat().Completions().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath507ED685A2E30A2D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFilesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath532FFB6F0060C194() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareRetrieve("vs_abc123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Retrieve("vs_abc123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath5397D62479CB7BC5() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareContent("", "file-abc123"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Content("", "file-abc123").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath53B324622DB446AA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareDelete("vector_store_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Delete("vector_store_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath569644434FBCC424() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresSearchRequest =
        serde_json::from_str(r#"{"query":"string"}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().PrepareSearch("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Search("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath5B63383B4B7E63A3() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareCancel("", "batch_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().Cancel("", "batch_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath5F4A470AFA4CEE7E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFilesCreateRequest =
        serde_json::from_str(r#"{"file_id":"file_id"}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath63879CB8C248C340() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenResponsesRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().Responses().PrepareRetrieve("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Responses().Retrieve("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath63BE8B38046FD256() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Audio().Voices().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `voice_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Audio().Voices().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `voice_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath6EA1C1334EC02015() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Files().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Files().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath6F9BDE3397B6643F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Chat().Completions().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Chat().Completions().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePath90D3521333409ECA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFileBatchesListFilesRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareListFiles("vector_store_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().ListFiles("vector_store_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA14CEAB6A73C8F07() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenChatCompletionsUpdateRequest =
        serde_json::from_str(r#"{"metadata":{"foo":"string"}}"#)?;
    assert!(
        matches!(client.StrictStable().Chat().Completions().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Chat().Completions().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA4A9F661DD1A9269() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Files().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Files().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA536C292749DA0F5() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareRetrieve("", "file-abc123"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Retrieve("", "file-abc123").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA5781585ED97F813() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareCancel("vector_store_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().Cancel("vector_store_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA5B417C19EFF0C90() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenResponsesInputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().Responses().InputItems().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Responses().InputItems().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA70C199DEADD3DD7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Models().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `model` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Models().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `model` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA89AA7F38E99AB5B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenChatCompletionsMessagesListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().Chat().Completions().Messages().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Chat().Completions().Messages().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `completion_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathA9D7F1F88885A551() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Responses().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Responses().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathB4CF91CCB63561A2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFilesUpdateRequest =
        serde_json::from_str(r#"{"attributes":{"foo":"string"}}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareUpdate("vs_abc123", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Update("vs_abc123", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathB69E09B29AB4BC25() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Audio().VoiceConsents().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `consent_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Audio().VoiceConsents().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `consent_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathD207AD24B09FCEB7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Batches().PrepareCancel(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Batches().Cancel("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathD40E8404C4DCB2BE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenVectorStoresFileBatchesListFilesRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().PrepareListFiles("", "batch_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().FileBatches().ListFiles("", "batch_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathD5D125C927F08706() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Batches().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Batches().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `batch_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathE05076E2AD0241DA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().Files().PrepareContent("vs_abc123", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Files().Content("vs_abc123", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `file_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathF99B4CEAF43331A7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().VectorStores().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().VectorStores().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `vector_store_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedStrictStablePathFF0B37A87B09E307() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().Responses().PrepareCancel(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().Responses().Cancel("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `response_id` but received ''")
    );
    Ok(())
}
