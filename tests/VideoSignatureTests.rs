use openai::{
    Client, Config,
    Files::FileData,
    SpecialResources::{VideoCreateRequest, VideoInputReference, VideoSeconds, VideoSize},
    Workflows::PollOptions,
};
#[test]
fn PinnedVideoCreateAndPollSharedRequestSurface() -> Result<(), openai::Error> {
    let client = Client::New(Config::New("fixture")?.WithBaseUrl("http://127.0.0.1:1/v1")?)?;
    let resource = client.Videos();
    let request = VideoCreateRequest {
        prompt: "x".into(),
        inputReference: Some(VideoInputReference::File(FileData::New(
            "upload",
            b"Example data".to_vec(),
        ))),
        model: Some("sora-2".into()),
        seconds: Some(VideoSeconds::Four),
        size: Some(VideoSize::Portrait),
    };
    // Both public methods accept exactly the same typed creation fields.
    // Inspecting Python signatures has no literal Rust runtime equivalent.
    let direct = resource.Create(&request);
    let managed = resource.CreateAndPoll(&request, PollOptions::default());
    drop(direct);
    drop(managed);
    Ok(())
}
