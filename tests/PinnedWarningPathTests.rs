// Source-literal predispatch negative cases. No provider network.
use openai::ExtraResources as Extra;
use openai::IndexedResources as Indexed;
use openai::{Client, Config, Error};
type TestResult = Result<(), Box<dyn std::error::Error>>;
#[tokio::test]
async fn PinnedWarningPath0345185FA680C1AE() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().PrepareRetrieve("", "run_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Retrieve("", "run_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath1264E17117FEE813() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().OutputItems().PrepareRetrieve("eval_id", "", "output_item_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().OutputItems().Retrieve("eval_id", "", "output_item_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath127B5E4CCE07EE9E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareRetrieve("thread_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `message_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Retrieve("thread_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `message_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath179F2CCC52D5C214() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath18D1B3FE179B3381() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenFineTuningJobsCheckpointsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().Checkpoints().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().Checkpoints().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath192CE9DCF219F64D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Videos().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    assert!(
        matches!(client.Videos().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath1E53BB427359C9B9() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().PrepareCancel("eval_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Cancel("eval_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath2656A7BCCF490B82() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenEvalsRunsOutputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Evals().Runs().OutputItems().PrepareList("", "run_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().OutputItems().List("", "run_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath2D934F254CF8415E() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().PrepareDelete("ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `permission_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().Delete("ft:gpt-4.1-mini-2025-04-14:org:weather:B7R9VjQd", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `permission_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath2EF03F5BDAF998AD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsMessagesListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath3472107C298C2B44() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenEvalsRunsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Evals().Runs().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath371267685AB7FA4D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().PrepareDelete("", "run_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Delete("", "run_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath40D08136B726BED6() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_str(r#"{"tool_outputs":[{}]}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareSubmitToolOutputs("", "run_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().SubmitToolOutputs("", "run_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath41E993E048766123() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareCancel("thread_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Cancel("thread_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath44B6FF1686E32237() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().PrepareDelete("", "cp_zc4Q7MP6XxulcVzj4MZdwsAB"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().Delete("", "cp_zc4Q7MP6XxulcVzj4MZdwsAB").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath49131A7E900FDEBA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaAssistantsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Assistants().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `assistant_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Assistants().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `assistant_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath50B582C892C435C0() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath56F3153ADD35F836() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Videos().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    assert!(
        matches!(client.Videos().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath57CDBA58CFD4FC5D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath73C6E86CA414CB1F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath78EDFCD85B8E48EB() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsStepsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().PrepareRetrieve("thread_id", "", "step_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().Retrieve("thread_id", "", "step_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath79A009B6B8BD5B34() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsCreateRequest =
        serde_json::from_str(r#"{"assistant_id":"assistant_id"}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath7F3D66F571973F15() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath831D2EA190AF66A2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().OutputItems().PrepareRetrieve("", "run_id", "output_item_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().OutputItems().Retrieve("", "run_id", "output_item_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath86A4C863DACEBFD7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsSubmitToolOutputsRequest =
        serde_json::from_str(r#"{"tool_outputs":[{}]}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareSubmitToolOutputs("thread_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().SubmitToolOutputs("thread_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath9172239129594AD6() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareUpdate("", "run_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Update("", "run_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPath9294C384081F7633() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().PrepareCancel(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().Cancel("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathA2333B0A47FB02C9() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenVideosRemixRequest = serde_json::from_str(r#"{"prompt":"x"}"#)?;
    assert!(
        matches!(client.Videos().PrepareRemix("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    assert!(
        matches!(client.Videos().Remix("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `video_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathA2FA64C899532C1B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsStepsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().PrepareRetrieve("", "run_id", "step_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().Retrieve("", "run_id", "step_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathA364611011B9278B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().PrepareDelete("eval_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Delete("eval_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathA3C8D30315E9A475() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().PrepareRetrieve("eval_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Retrieve("eval_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathAE63E874A91B4083() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().OutputItems().PrepareRetrieve("eval_id", "run_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `output_item_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().OutputItems().Retrieve("eval_id", "run_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `output_item_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathB2111B48C894864B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareRetrieve("", "run_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Retrieve("", "run_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathB57321CE4E7A20D1() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsStepsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().PrepareList("thread_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().List("thread_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathC97B4D04FDC3112F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Assistants().PrepareDelete(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `assistant_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Assistants().Delete("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `assistant_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathCC8C52762EB00AEF() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathCD22D91317B55D39() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenFineTuningCheckpointsPermissionsRetrieveRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().PrepareRetrieve("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().Retrieve("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathCF326D6F5063F66B() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().PrepareResume(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().Resume("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathCFA1C9060D8BC0DF() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsStepsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().PrepareList("", "run_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().List("", "run_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathCFAD5D3496CB50AD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsStepsRetrieveRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().PrepareRetrieve("thread_id", "run_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `step_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Steps().Retrieve("thread_id", "run_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `step_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathD10CD694B79FC334() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsMessagesUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareUpdate("", "message_id", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Update("", "message_id", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathD7FFF96FD1F44BD0() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().PreparePause(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().Pause("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathD907EFB19882900C() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsMessagesCreateRequest =
        serde_json::from_str(r#"{"content":"string","role":"user"}"#)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathD91E3A8F2A294085() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Videos().PrepareGetCharacter(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `character_id` but received ''")
    );
    assert!(
        matches!(client.Videos().GetCharacter("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `character_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathDB106FF48D1AD0BB() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathDB1720BA218474BA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenFineTuningCheckpointsPermissionsCreateRequest =
        serde_json::from_str(r#"{"project_ids":["string"]}"#)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathDEB23305FC6C6382() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenEvalsRunsOutputItemsListRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Evals().Runs().OutputItems().PrepareList("eval_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().OutputItems().List("eval_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathE5E1D8D8F011FAB7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Assistants().PrepareRetrieve(""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `assistant_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Assistants().Retrieve("").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `assistant_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathE91793DB3215C046() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareRetrieve("thread_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Retrieve("thread_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathE955A8DEAE1094FD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenFineTuningCheckpointsPermissionsListRequest =
        serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().PrepareList("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Checkpoints().Permissions().List("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuned_model_checkpoint` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathF23610C895496DFF() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsRunsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareUpdate("thread_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Update("thread_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `run_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathF25B2D86746DEE7F() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareDelete("", "message_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Delete("", "message_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathF36B0E0098B88C8C() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareDelete("thread_id", ""),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `message_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Delete("thread_id", "").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `message_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathF668FB454A5FFECA() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Extra::GenBetaThreadsMessagesUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareUpdate("thread_id", "", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `message_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Update("thread_id", "", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `message_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathF88C046D003DADD2() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Runs().PrepareCancel("", "run_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Runs().Cancel("", "run_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathF9C90CA4C8815B03() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: StrictStable::GenFineTuningJobsListEventsRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().PrepareListEvents("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    assert!(
        matches!(client.StrictStable().FineTuning().Jobs().ListEvents("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `fine_tuning_job_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathFC12FB2454CFFB0D() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenEvalsRunsCreateRequest = serde_json::from_str(
        r#"{"data_source":{"source":{"content":[{"item":{"foo":"bar"}}],"type":"file_content"},"type":"jsonl"}}"#,
    )?;
    assert!(
        matches!(client.Evals().Runs().PrepareCreate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Create("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathFCA925B10B855490() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Evals().Runs().PrepareCancel("", "run_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Runs().Cancel("", "run_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathFDEDD31CE84870CD() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let params: Indexed::GenEvalsUpdateRequest = serde_json::from_str(r#"{}"#)?;
    assert!(
        matches!(client.Evals().PrepareUpdate("", &params),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    assert!(
        matches!(client.Evals().Update("", &params).await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `eval_id` but received ''")
    );
    Ok(())
}
#[tokio::test]
async fn PinnedWarningPathFE93F742114E7EF7() -> TestResult {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    assert!(
        matches!(client.Beta().Threads().Messages().PrepareRetrieve("", "message_id"),Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    assert!(
        matches!(client.Beta().Threads().Messages().Retrieve("", "message_id").await,Err(Error::InvalidRequest(message)) if message=="Expected a non-empty value for `thread_id` but received ''")
    );
    Ok(())
}
use openai::StrictStableResources as StrictStable;
