// Deterministic bounded public source type cohort.
use crate::Models::Optional;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveAudioFormatAudioPCMATypeLiteral {
    #[serde(rename = "audio/pcma")]
    AudioPcma,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveAudioFormatAudioPCMTypeLiteral {
    #[serde(rename = "audio/pcm")]
    AudioPcm,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveAudioFormatAudioPCMUTypeLiteral {
    #[serde(rename = "audio/pcmu")]
    AudioPcmu,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveClientDelegationTypeLiteral {
    #[serde(rename = "client")]
    Client,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveCommentaryAppendEventTypeLiteral {
    #[serde(rename = "session.commentary.append")]
    SessionCommentaryAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveCommentaryAppendedEventTypeLiteral {
    #[serde(rename = "session.commentary.appended")]
    SessionCommentaryAppended,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectClientEventTransportDtmfSendTypeLiteral {
    #[serde(rename = "transport.dtmf.send")]
    TransportDtmfSend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventSessionInputAudioAppendTypeLiteral {
    #[serde(rename = "session.input_audio.append")]
    SessionInputAudioAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventSessionPausedTypeLiteral {
    #[serde(rename = "session.paused")]
    SessionPaused,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventSessionResumedTypeLiteral {
    #[serde(rename = "session.resumed")]
    SessionResumed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportAnsweredTypeLiteral {
    #[serde(rename = "transport.answered")]
    TransportAnswered,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportDtmfReceivedTypeLiteral {
    #[serde(rename = "transport.dtmf.received")]
    TransportDtmfReceived,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportDtmfSendTypeLiteral {
    #[serde(rename = "transport.dtmf.send")]
    TransportDtmfSend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportDtmfSentTypeLiteral {
    #[serde(rename = "transport.dtmf.sent")]
    TransportDtmfSent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportFailedErrorTypeLiteral {
    #[serde(rename = "call_error")]
    CallError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportFailedTypeLiteral {
    #[serde(rename = "transport.failed")]
    TransportFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveConnectServerEventTransportRingingTypeLiteral {
    #[serde(rename = "transport.ringing")]
    TransportRinging,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDataChannelConfigAllowedClientEventsArm0Literal {
    #[serde(rename = "all")]
    All,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDataChannelConfigAllowedServerEventsArm0Literal {
    #[serde(rename = "all")]
    All,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionAssistantMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionAssistantMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionAssistantMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionCreateEventTypeLiteral {
    #[serde(rename = "decision.create")]
    DecisionCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionDeveloperMessageRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionDeveloperMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionEventEventTypeLiteral {
    #[serde(rename = "decision.completed")]
    DecisionCompleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionEventSourceEventTypeLiteral {
    #[serde(rename = "session.input_transcript.delta")]
    SessionInputTranscriptDelta,
    #[serde(rename = "session.output_transcript.delta")]
    SessionOutputTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionEventTypeLiteral {
    #[serde(rename = "decision.event")]
    DecisionEvent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionInputTextTypeLiteral {
    #[serde(rename = "input_text")]
    InputText,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionItemCreateEventTypeLiteral {
    #[serde(rename = "decision.item.create")]
    DecisionItemCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionItemCreatedEventTypeLiteral {
    #[serde(rename = "decision.item.created")]
    DecisionItemCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionItemDeleteEventTypeLiteral {
    #[serde(rename = "decision.item.delete")]
    DecisionItemDelete,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionItemDeletedEventTypeLiteral {
    #[serde(rename = "decision.item.deleted")]
    DecisionItemDeleted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionQuestionChoiceTypeLiteral {
    #[serde(rename = "choice")]
    Choice,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionQuestionPredicateTypeLiteral {
    #[serde(rename = "predicate")]
    Predicate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionQuestionScoreTypeLiteral {
    #[serde(rename = "score")]
    Score,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredAssistantMessagePhaseLiteral {
    #[serde(rename = "commentary")]
    Commentary,
    #[serde(rename = "final_answer")]
    FinalAnswer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredAssistantMessageRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredAssistantMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredDeveloperMessageRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredDeveloperMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredSystemMessageRoleLiteral {
    #[serde(rename = "system")]
    System,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredSystemMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionStoredUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionSystemMessageRoleLiteral {
    #[serde(rename = "system")]
    System,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionSystemMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionTriggerEventTypeLiteral {
    #[serde(rename = "session.input_transcript.delta")]
    SessionInputTranscriptDelta,
    #[serde(rename = "session.output_transcript.delta")]
    SessionOutputTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionTriggerTypeLiteral {
    #[serde(rename = "decisions")]
    Decisions,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionUserMessageRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDecisionUserMessageTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDelegationCreatedEventDelegationTargetLiteral {
    #[serde(rename = "client")]
    Client,
    #[serde(rename = "responses")]
    Responses,
    #[serde(rename = "decisions")]
    Decisions,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDelegationCreatedEventDelegationTypeLiteral {
    #[serde(rename = "delegation")]
    Delegation,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveDelegationCreatedEventTypeLiteral {
    #[serde(rename = "session.delegation.created")]
    SessionDelegationCreated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveErrorEventTypeLiteral {
    #[serde(rename = "error")]
    Error,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventSessionInputAudioAppendTypeLiteral {
    #[serde(rename = "session.input_audio.append")]
    SessionInputAudioAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportAnsweredTypeLiteral {
    #[serde(rename = "transport.answered")]
    TransportAnswered,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportDtmfReceivedTypeLiteral {
    #[serde(rename = "transport.dtmf.received")]
    TransportDtmfReceived,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportDtmfSendTypeLiteral {
    #[serde(rename = "transport.dtmf.send")]
    TransportDtmfSend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportDtmfSentTypeLiteral {
    #[serde(rename = "transport.dtmf.sent")]
    TransportDtmfSent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportFailedErrorTypeLiteral {
    #[serde(rename = "call_error")]
    CallError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportFailedTypeLiteral {
    #[serde(rename = "transport.failed")]
    TransportFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkServerEventTransportRingingTypeLiteral {
    #[serde(rename = "transport.ringing")]
    TransportRinging,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveForkSessionStartEventTypeLiteral {
    #[serde(rename = "session.start")]
    SessionStart,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveFunctionToolTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInfoEventTypeLiteral {
    #[serde(rename = "info")]
    Info,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemAssistantRoleLiteral {
    #[serde(rename = "assistant")]
    Assistant,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemAssistantStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemAssistantTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemDeveloperRoleLiteral {
    #[serde(rename = "developer")]
    Developer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemDeveloperStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemDeveloperTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemUserRoleLiteral {
    #[serde(rename = "user")]
    User,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemUserStatusLiteral {
    #[serde(rename = "incomplete")]
    Incomplete,
    #[serde(rename = "completed")]
    Completed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInitialItemUserTypeLiteral {
    #[serde(rename = "message")]
    Message,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInputAudioAppendEventTypeLiteral {
    #[serde(rename = "session.input_audio.append")]
    SessionInputAudioAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInputAudioMuteEventTypeLiteral {
    #[serde(rename = "session.input_audio.mute")]
    SessionInputAudioMute,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInputAudioMutedEventTypeLiteral {
    #[serde(rename = "session.input_audio.muted")]
    SessionInputAudioMuted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInputAudioUnmuteEventTypeLiteral {
    #[serde(rename = "session.input_audio.unmute")]
    SessionInputAudioUnmute,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInputAudioUnmutedEventTypeLiteral {
    #[serde(rename = "session.input_audio.unmuted")]
    SessionInputAudioUnmuted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInputTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "session.input_transcript.delta")]
    SessionInputTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInstructionsAppendEventTypeLiteral {
    #[serde(rename = "session.instructions.append")]
    SessionInstructionsAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveInstructionsAppendedEventTypeLiteral {
    #[serde(rename = "session.instructions.appended")]
    SessionInstructionsAppended,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveOutputAudioDeltaEventTypeLiteral {
    #[serde(rename = "session.output_audio.delta")]
    SessionOutputAudioDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveOutputAudioFixturePlayEventTypeLiteral {
    #[serde(rename = "session.output_audio.fixture.play")]
    SessionOutputAudioFixturePlay,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveOutputAudioFixturePlayedEventTypeLiteral {
    #[serde(rename = "session.output_audio.fixture.played")]
    SessionOutputAudioFixturePlayed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveOutputAudioFixturePlayingEventTypeLiteral {
    #[serde(rename = "session.output_audio.fixture.playing")]
    SessionOutputAudioFixturePlaying,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveOutputTranscriptDeltaEventTypeLiteral {
    #[serde(rename = "session.output_transcript.delta")]
    SessionOutputTranscriptDelta,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponseCreateEventTypeLiteral {
    #[serde(rename = "response.create")]
    ResponseCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponseEventTypeLiteral {
    #[serde(rename = "response.event")]
    ResponseEvent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponseItemCreateEventTypeLiteral {
    #[serde(rename = "response.item.create")]
    ResponseItemCreate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigReasoningEffortLiteral {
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
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigReasoningSummaryLiteral {
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "fast_tier_temp_pilot")]
    FastTierTempPilot,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigTextVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceApplyPatchTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceArm0Literal {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceComputerTypeLiteral {
    #[serde(rename = "computer")]
    Computer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceCustomTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceFileSearchTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceShellTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceWebSearchPreviewTypeLiteral {
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationConfigToolChoiceWebSearchTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigReasoningEffortLiteral {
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
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigReasoningSummaryLiteral {
    #[serde(rename = "concise")]
    Concise,
    #[serde(rename = "detailed")]
    Detailed,
    #[serde(rename = "auto")]
    Auto,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigServiceTierLiteral {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "fast_tier_temp_pilot")]
    FastTierTempPilot,
    #[serde(rename = "flex")]
    Flex,
    #[serde(rename = "priority")]
    Priority,
    #[serde(rename = "ultrafast")]
    Ultrafast,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigTextVerbosityLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatchTypeLiteral {
    #[serde(rename = "apply_patch")]
    ApplyPatch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceArm0Literal {
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreterTypeLiteral {
    #[serde(rename = "code_interpreter")]
    CodeInterpreter,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceComputerTypeLiteral {
    #[serde(rename = "computer")]
    Computer,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceCustomTypeLiteral {
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearchTypeLiteral {
    #[serde(rename = "file_search")]
    FileSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceImageGenerationTypeLiteral {
    #[serde(rename = "image_generation")]
    ImageGeneration,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "required")]
    Required,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral {
    #[serde(rename = "allowed_tools")]
    AllowedTools,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral {
    #[serde(rename = "function")]
    Function,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral {
    #[serde(rename = "mcp")]
    Mcp,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCallingTypeLiteral {
    #[serde(rename = "programmatic_tool_calling")]
    ProgrammaticToolCalling,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceShellTypeLiteral {
    #[serde(rename = "shell")]
    Shell,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreviewTypeLiteral {
    #[serde(rename = "web_search_preview")]
    WebSearchPreview,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchTypeLiteral {
    #[serde(rename = "web_search")]
    WebSearch,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventSessionInputAudioAppendTypeLiteral {
    #[serde(rename = "session.input_audio.append")]
    SessionInputAudioAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportAnsweredTypeLiteral {
    #[serde(rename = "transport.answered")]
    TransportAnswered,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportDtmfReceivedTypeLiteral {
    #[serde(rename = "transport.dtmf.received")]
    TransportDtmfReceived,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportDtmfSendTypeLiteral {
    #[serde(rename = "transport.dtmf.send")]
    TransportDtmfSend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportDtmfSentTypeLiteral {
    #[serde(rename = "transport.dtmf.sent")]
    TransportDtmfSent,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportFailedErrorTypeLiteral {
    #[serde(rename = "call_error")]
    CallError,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportFailedTypeLiteral {
    #[serde(rename = "transport.failed")]
    TransportFailed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveServerEventTransportRingingTypeLiteral {
    #[serde(rename = "transport.ringing")]
    TransportRinging,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionCloseEventTypeLiteral {
    #[serde(rename = "session.close")]
    SessionClose,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionClosedEventReasonLiteral {
    #[serde(rename = "close_requested")]
    CloseRequested,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "content")]
    Content,
    #[serde(rename = "remote_hangup")]
    RemoteHangup,
    #[serde(rename = "connection_lost")]
    ConnectionLost,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionClosedEventTypeLiteral {
    #[serde(rename = "session.closed")]
    SessionClosed,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionResourceStatusLiteral {
    #[serde(rename = "active")]
    Active,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionStartEventTypeLiteral {
    #[serde(rename = "session.start")]
    SessionStart,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionStartedEventTypeLiteral {
    #[serde(rename = "session.started")]
    SessionStarted,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionUpdateEventTypeLiteral {
    #[serde(rename = "session.update")]
    SessionUpdate,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionUpdatedEventTypeLiteral {
    #[serde(rename = "session.updated")]
    SessionUpdated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveSessionUsageUpdatedEventTypeLiteral {
    #[serde(rename = "session.usage.updated")]
    SessionUsageUpdated,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveThinkingAppendEventTypeLiteral {
    #[serde(rename = "session.thinking.append")]
    SessionThinkingAppend,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum GenLiveThinkingAppendedEventTypeLiteral {
    #[serde(rename = "session.thinking.appended")]
    SessionThinkingAppended,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicLiveBuiltInVoiceLiteral {
    #[serde(rename = "alloy")]
    Alloy,
    #[serde(rename = "ash")]
    Ash,
    #[serde(rename = "ballad")]
    Ballad,
    #[serde(rename = "beacon")]
    Beacon,
    #[serde(rename = "bossa")]
    Bossa,
    #[serde(rename = "cedar")]
    Cedar,
    #[serde(rename = "cinder")]
    Cinder,
    #[serde(rename = "coral")]
    Coral,
    #[serde(rename = "delta")]
    Delta,
    #[serde(rename = "echo")]
    Echo,
    #[serde(rename = "gleam")]
    Gleam,
    #[serde(rename = "marin")]
    Marin,
    #[serde(rename = "meridian")]
    Meridian,
    #[serde(rename = "quartz")]
    Quartz,
    #[serde(rename = "ripple")]
    Ripple,
    #[serde(rename = "sage")]
    Sage,
    #[serde(rename = "shida")]
    Shida,
    #[serde(rename = "shimmer")]
    Shimmer,
    #[serde(rename = "stone")]
    Stone,
    #[serde(rename = "tempo")]
    Tempo,
    #[serde(rename = "verse")]
    Verse,
    #[serde(rename = "vesper")]
    Vesper,
    #[serde(rename = "willow")]
    Willow,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub enum PublicLiveSpeechEagernessLiteral {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "medium")]
    Medium,
    #[serde(rename = "high")]
    High,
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
pub enum GenLiveDataChannelConfigAllowedClientEventsUnion {
    Alternative1(GenLiveDataChannelConfigAllowedClientEventsArm0Literal),
    Alternative2(Vec<String>),
}

impl<'de> Deserialize<'de> for GenLiveDataChannelConfigAllowedClientEventsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenLiveDataChannelConfigAllowedClientEventsArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<String>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDataChannelConfigAllowedServerEventsUnion {
    Alternative1(GenLiveDataChannelConfigAllowedServerEventsArm0Literal),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDataChannelConfigAllowedServerEventsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenLiveDataChannelConfigAllowedServerEventsArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionAssistantMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionAssistantMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionChoiceOptionValueUnion {
    Alternative1(String),
    Alternative2(bool),
}

impl<'de> Deserialize<'de> for GenLiveDecisionChoiceOptionValueUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<bool>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionDeveloperMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Box<GenLiveDecisionInputText>>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionDeveloperMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Box<GenLiveDecisionInputText>>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionQuestionChoiceInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionQuestionChoiceInstructionsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionQuestionPredicateInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionQuestionPredicateInstructionsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionQuestionScoreInstructionsUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionQuestionScoreInstructionsUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionStoredAssistantMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionStoredAssistantMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionStoredDeveloperMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Box<GenLiveDecisionInputText>>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionStoredDeveloperMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Box<GenLiveDecisionInputText>>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionStoredSystemMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Box<GenLiveDecisionInputText>>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionStoredSystemMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Box<GenLiveDecisionInputText>>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionStoredUserMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionStoredUserMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionSystemMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Box<GenLiveDecisionInputText>>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionSystemMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Box<GenLiveDecisionInputText>>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveDecisionUserMessageContentUnion {
    Alternative1(String),
    Alternative2(Vec<Value>),
}

impl<'de> Deserialize<'de> for GenLiveDecisionUserMessageContentUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<String>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Vec<Value>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveResponsesDelegationConfigToolChoiceUnion {
    Alternative1(GenLiveResponsesDelegationConfigToolChoiceArm0Literal),
    Alternative2(Box<GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParam>),
    Alternative3(Box<GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParam>),
    Alternative4(Box<GenLiveResponsesDelegationConfigToolChoiceFileSearch>),
    Alternative5(Box<GenLiveResponsesDelegationConfigToolChoiceWebSearch>),
    Alternative6(Box<GenLiveResponsesDelegationConfigToolChoiceWebSearchPreview>),
    Alternative7(Box<GenLiveResponsesDelegationConfigToolChoiceImageGeneration>),
    Alternative8(Box<GenLiveResponsesDelegationConfigToolChoiceComputer>),
    Alternative9(Box<GenLiveResponsesDelegationConfigToolChoiceCodeInterpreter>),
    Alternative10(Box<GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCalling>),
    Alternative11(Box<GenLiveResponsesDelegationConfigToolChoiceShell>),
    Alternative12(Box<GenLiveResponsesDelegationConfigToolChoiceCustom>),
    Alternative13(Box<GenLiveResponsesDelegationConfigToolChoiceApplyPatch>),
    Alternative14(Box<GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParam>),
}

impl<'de> Deserialize<'de> for GenLiveResponsesDelegationConfigToolChoiceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenLiveResponsesDelegationConfigToolChoiceArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParam>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParam>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceFileSearch>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceWebSearch>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceWebSearchPreview>>(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceImageGeneration>>(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceComputer>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceCodeInterpreter>>(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCalling>,
        >(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceShell>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceCustom>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationConfigToolChoiceApplyPatch>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParam>,
        >(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum GenLiveResponsesDelegationUpdateConfigToolChoiceUnion {
    Alternative1(GenLiveResponsesDelegationUpdateConfigToolChoiceArm0Literal),
    Alternative2(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParam>),
    Alternative3(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParam>),
    Alternative4(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearch>),
    Alternative5(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearch>),
    Alternative6(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreview>),
    Alternative7(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceImageGeneration>),
    Alternative8(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceComputer>),
    Alternative9(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreter>),
    Alternative10(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCalling>),
    Alternative11(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceShell>),
    Alternative12(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceCustom>),
    Alternative13(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatch>),
    Alternative14(Box<GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParam>),
}

impl<'de> Deserialize<'de> for GenLiveResponsesDelegationUpdateConfigToolChoiceUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) =
            TryUnionInput::<GenLiveResponsesDelegationUpdateConfigToolChoiceArm0Literal>(&value)
        {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParam>,
        >(&value)
        {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParam>,
        >(&value)
        {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearch>>(&value)
        {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearch>>(&value)
        {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreview>,
        >(&value)
        {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceImageGeneration>,
        >(&value)
        {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationUpdateConfigToolChoiceComputer>>(&value)
        {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreter>,
        >(&value)
        {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCalling>,
        >(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationUpdateConfigToolChoiceShell>>(&value)
        {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationUpdateConfigToolChoiceCustom>>(&value)
        {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatch>>(&value)
        {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<
            Box<GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParam>,
        >(&value)
        {
            return Ok(Self::Alternative14(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveAudioFormatUnion {
    Alternative1(Box<GenLiveAudioFormatAudioPCM>),
    Alternative2(Box<GenLiveAudioFormatAudioPCMU>),
    Alternative3(Box<GenLiveAudioFormatAudioPCMA>),
}

impl<'de> Deserialize<'de> for PublicLiveAudioFormatUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveAudioFormatAudioPCM>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveAudioFormatAudioPCMU>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveAudioFormatAudioPCMA>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveClientEventUnion {
    Alternative1(Box<GenLiveSessionStartEvent>),
    Alternative2(Box<GenLiveSessionUpdateEvent>),
    Alternative3(Box<GenLiveInputAudioAppendEvent>),
    Alternative4(Box<GenLiveInputAudioMuteEvent>),
    Alternative5(Box<GenLiveInputAudioUnmuteEvent>),
    Alternative6(Box<GenLiveOutputAudioFixturePlayEvent>),
    Alternative7(Box<GenLiveInstructionsAppendEvent>),
    Alternative8(Box<GenLiveThinkingAppendEvent>),
    Alternative9(Box<GenLiveCommentaryAppendEvent>),
    Alternative10(Box<GenLiveDecisionCreateEvent>),
    Alternative11(Box<GenLiveDecisionItemCreateEvent>),
    Alternative12(Box<GenLiveDecisionItemDeleteEvent>),
    Alternative13(Box<GenLiveResponseItemCreateEvent>),
    Alternative14(Box<GenLiveResponseCreateEvent>),
    Alternative15(Box<GenLiveSessionCloseEvent>),
}

impl<'de> Deserialize<'de> for PublicLiveClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionStartEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUpdateEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioAppendEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioMuteEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioUnmuteEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInstructionsAppendEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveThinkingAppendEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveCommentaryAppendEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionCreateEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemCreateEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemDeleteEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseItemCreateEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseCreateEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionCloseEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveConnectClientEventUnion {
    Alternative1(Box<GenLiveSessionUpdateEvent>),
    Alternative2(Box<GenLiveInputAudioMuteEvent>),
    Alternative3(Box<GenLiveInputAudioUnmuteEvent>),
    Alternative4(Box<GenLiveOutputAudioFixturePlayEvent>),
    Alternative5(Box<GenLiveConnectClientEventTransportDtmfSend>),
    Alternative6(Box<GenLiveInstructionsAppendEvent>),
    Alternative7(Box<GenLiveThinkingAppendEvent>),
    Alternative8(Box<GenLiveCommentaryAppendEvent>),
    Alternative9(Box<GenLiveDecisionCreateEvent>),
    Alternative10(Box<GenLiveDecisionItemCreateEvent>),
    Alternative11(Box<GenLiveDecisionItemDeleteEvent>),
    Alternative12(Box<GenLiveResponseItemCreateEvent>),
    Alternative13(Box<GenLiveResponseCreateEvent>),
    Alternative14(Box<GenLiveSessionCloseEvent>),
}

impl<'de> Deserialize<'de> for PublicLiveConnectClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUpdateEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioMuteEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioUnmuteEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectClientEventTransportDtmfSend>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInstructionsAppendEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveThinkingAppendEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveCommentaryAppendEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionCreateEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemCreateEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemDeleteEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseItemCreateEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseCreateEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionCloseEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveConnectServerEventUnion {
    Alternative1(Box<GenLiveSessionStartedEvent>),
    Alternative2(Box<GenLiveSessionUpdatedEvent>),
    Alternative3(Box<GenLiveConnectServerEventSessionResumed>),
    Alternative4(Box<GenLiveConnectServerEventSessionPaused>),
    Alternative5(Box<GenLiveInputAudioMutedEvent>),
    Alternative6(Box<GenLiveInputAudioUnmutedEvent>),
    Alternative7(Box<GenLiveOutputAudioFixturePlayingEvent>),
    Alternative8(Box<GenLiveOutputAudioFixturePlayedEvent>),
    Alternative9(Box<GenLiveInstructionsAppendedEvent>),
    Alternative10(Box<GenLiveThinkingAppendedEvent>),
    Alternative11(Box<GenLiveCommentaryAppendedEvent>),
    Alternative12(Box<GenLiveInputTranscriptDeltaEvent>),
    Alternative13(Box<GenLiveOutputTranscriptDeltaEvent>),
    Alternative14(Box<GenLiveDelegationCreatedEvent>),
    Alternative15(Box<GenLiveDecisionEvent>),
    Alternative16(Box<GenLiveDecisionItemCreatedEvent>),
    Alternative17(Box<GenLiveDecisionItemDeletedEvent>),
    Alternative18(Box<GenLiveResponseEvent>),
    Alternative19(Box<GenLiveSessionUsageUpdatedEvent>),
    Alternative20(Box<GenLiveSessionClosedEvent>),
    Alternative21(Box<GenLiveErrorEvent>),
    Alternative22(Box<GenLiveInfoEvent>),
    Alternative23(Box<GenLiveConnectServerEventSessionInputAudioAppend>),
    Alternative24(Box<GenLiveOutputAudioDeltaEvent>),
    Alternative25(Box<GenLiveConnectServerEventTransportDtmfReceived>),
    Alternative26(Box<GenLiveConnectServerEventTransportDtmfSend>),
    Alternative27(Box<GenLiveConnectServerEventTransportDtmfSent>),
    Alternative28(Box<GenLiveConnectServerEventTransportRinging>),
    Alternative29(Box<GenLiveConnectServerEventTransportAnswered>),
    Alternative30(Box<GenLiveConnectServerEventTransportFailed>),
}

impl<'de> Deserialize<'de> for PublicLiveConnectServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionStartedEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUpdatedEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventSessionResumed>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventSessionPaused>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioMutedEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioUnmutedEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayingEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayedEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInstructionsAppendedEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveThinkingAppendedEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveCommentaryAppendedEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputTranscriptDeltaEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputTranscriptDeltaEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDelegationCreatedEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemCreatedEvent>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemDeletedEvent>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseEvent>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUsageUpdatedEvent>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionClosedEvent>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveErrorEvent>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInfoEvent>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveConnectServerEventSessionInputAudioAppend>>(&value)
        {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioDeltaEvent>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) =
            TryUnionInput::<Box<GenLiveConnectServerEventTransportDtmfReceived>>(&value)
        {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventTransportDtmfSend>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventTransportDtmfSent>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventTransportRinging>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventTransportAnswered>>(&value) {
            return Ok(Self::Alternative29(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveConnectServerEventTransportFailed>>(&value) {
            return Ok(Self::Alternative30(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveDecisionQuestionUnion {
    Alternative1(Box<GenLiveDecisionQuestionChoice>),
    Alternative2(Box<GenLiveDecisionQuestionPredicate>),
    Alternative3(Box<GenLiveDecisionQuestionScore>),
}

impl<'de> Deserialize<'de> for PublicLiveDecisionQuestionUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionQuestionChoice>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionQuestionPredicate>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionQuestionScore>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveForkClientEventUnion {
    Alternative1(Box<GenLiveForkSessionStartEvent>),
    Alternative2(Box<GenLiveSessionUpdateEvent>),
    Alternative3(Box<GenLiveInputAudioAppendEvent>),
    Alternative4(Box<GenLiveInputAudioMuteEvent>),
    Alternative5(Box<GenLiveInputAudioUnmuteEvent>),
    Alternative6(Box<GenLiveOutputAudioFixturePlayEvent>),
    Alternative7(Box<GenLiveInstructionsAppendEvent>),
    Alternative8(Box<GenLiveThinkingAppendEvent>),
    Alternative9(Box<GenLiveCommentaryAppendEvent>),
    Alternative10(Box<GenLiveDecisionCreateEvent>),
    Alternative11(Box<GenLiveDecisionItemCreateEvent>),
    Alternative12(Box<GenLiveDecisionItemDeleteEvent>),
    Alternative13(Box<GenLiveResponseItemCreateEvent>),
    Alternative14(Box<GenLiveResponseCreateEvent>),
    Alternative15(Box<GenLiveSessionCloseEvent>),
}

impl<'de> Deserialize<'de> for PublicLiveForkClientEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveForkSessionStartEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUpdateEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioAppendEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioMuteEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioUnmuteEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInstructionsAppendEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveThinkingAppendEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveCommentaryAppendEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionCreateEvent>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemCreateEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemDeleteEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseItemCreateEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseCreateEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionCloseEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveForkServerEventUnion {
    Alternative1(Box<GenLiveSessionStartedEvent>),
    Alternative2(Box<GenLiveSessionUpdatedEvent>),
    Alternative3(Box<GenLiveInputAudioMutedEvent>),
    Alternative4(Box<GenLiveInputAudioUnmutedEvent>),
    Alternative5(Box<GenLiveOutputAudioFixturePlayingEvent>),
    Alternative6(Box<GenLiveOutputAudioFixturePlayedEvent>),
    Alternative7(Box<GenLiveInstructionsAppendedEvent>),
    Alternative8(Box<GenLiveThinkingAppendedEvent>),
    Alternative9(Box<GenLiveCommentaryAppendedEvent>),
    Alternative10(Box<GenLiveForkServerEventSessionInputAudioAppend>),
    Alternative11(Box<GenLiveOutputAudioDeltaEvent>),
    Alternative12(Box<GenLiveInputTranscriptDeltaEvent>),
    Alternative13(Box<GenLiveOutputTranscriptDeltaEvent>),
    Alternative14(Box<GenLiveDelegationCreatedEvent>),
    Alternative15(Box<GenLiveDecisionEvent>),
    Alternative16(Box<GenLiveDecisionItemCreatedEvent>),
    Alternative17(Box<GenLiveDecisionItemDeletedEvent>),
    Alternative18(Box<GenLiveResponseEvent>),
    Alternative19(Box<GenLiveSessionUsageUpdatedEvent>),
    Alternative20(Box<GenLiveSessionClosedEvent>),
    Alternative21(Box<GenLiveErrorEvent>),
    Alternative22(Box<GenLiveInfoEvent>),
    Alternative23(Box<GenLiveForkServerEventTransportDtmfReceived>),
    Alternative24(Box<GenLiveForkServerEventTransportDtmfSend>),
    Alternative25(Box<GenLiveForkServerEventTransportDtmfSent>),
    Alternative26(Box<GenLiveForkServerEventTransportRinging>),
    Alternative27(Box<GenLiveForkServerEventTransportAnswered>),
    Alternative28(Box<GenLiveForkServerEventTransportFailed>),
}

impl<'de> Deserialize<'de> for PublicLiveForkServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionStartedEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUpdatedEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioMutedEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioUnmutedEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayingEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayedEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInstructionsAppendedEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveThinkingAppendedEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveCommentaryAppendedEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventSessionInputAudioAppend>>(&value)
        {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioDeltaEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputTranscriptDeltaEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputTranscriptDeltaEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDelegationCreatedEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemCreatedEvent>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemDeletedEvent>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseEvent>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUsageUpdatedEvent>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionClosedEvent>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveErrorEvent>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInfoEvent>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventTransportDtmfReceived>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventTransportDtmfSend>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventTransportDtmfSent>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventTransportRinging>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventTransportAnswered>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveForkServerEventTransportFailed>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveInitialItemUnion {
    Alternative1(Box<GenLiveInitialItemDeveloper>),
    Alternative2(Box<GenLiveInitialItemUser>),
    Alternative3(Box<GenLiveInitialItemAssistant>),
}

impl<'de> Deserialize<'de> for PublicLiveInitialItemUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveInitialItemDeveloper>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInitialItemUser>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInitialItemAssistant>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum PublicLiveServerEventUnion {
    Alternative1(Box<GenLiveSessionStartedEvent>),
    Alternative2(Box<GenLiveSessionUpdatedEvent>),
    Alternative3(Box<GenLiveInputAudioMutedEvent>),
    Alternative4(Box<GenLiveInputAudioUnmutedEvent>),
    Alternative5(Box<GenLiveOutputAudioFixturePlayingEvent>),
    Alternative6(Box<GenLiveOutputAudioFixturePlayedEvent>),
    Alternative7(Box<GenLiveInstructionsAppendedEvent>),
    Alternative8(Box<GenLiveThinkingAppendedEvent>),
    Alternative9(Box<GenLiveCommentaryAppendedEvent>),
    Alternative10(Box<GenLiveServerEventSessionInputAudioAppend>),
    Alternative11(Box<GenLiveOutputAudioDeltaEvent>),
    Alternative12(Box<GenLiveInputTranscriptDeltaEvent>),
    Alternative13(Box<GenLiveOutputTranscriptDeltaEvent>),
    Alternative14(Box<GenLiveDelegationCreatedEvent>),
    Alternative15(Box<GenLiveDecisionEvent>),
    Alternative16(Box<GenLiveDecisionItemCreatedEvent>),
    Alternative17(Box<GenLiveDecisionItemDeletedEvent>),
    Alternative18(Box<GenLiveResponseEvent>),
    Alternative19(Box<GenLiveSessionUsageUpdatedEvent>),
    Alternative20(Box<GenLiveSessionClosedEvent>),
    Alternative21(Box<GenLiveErrorEvent>),
    Alternative22(Box<GenLiveInfoEvent>),
    Alternative23(Box<GenLiveServerEventTransportDtmfReceived>),
    Alternative24(Box<GenLiveServerEventTransportDtmfSend>),
    Alternative25(Box<GenLiveServerEventTransportDtmfSent>),
    Alternative26(Box<GenLiveServerEventTransportRinging>),
    Alternative27(Box<GenLiveServerEventTransportAnswered>),
    Alternative28(Box<GenLiveServerEventTransportFailed>),
}

impl<'de> Deserialize<'de> for PublicLiveServerEventUnion {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = Value::deserialize(d)?;
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionStartedEvent>>(&value) {
            return Ok(Self::Alternative1(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUpdatedEvent>>(&value) {
            return Ok(Self::Alternative2(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioMutedEvent>>(&value) {
            return Ok(Self::Alternative3(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputAudioUnmutedEvent>>(&value) {
            return Ok(Self::Alternative4(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayingEvent>>(&value) {
            return Ok(Self::Alternative5(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioFixturePlayedEvent>>(&value) {
            return Ok(Self::Alternative6(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInstructionsAppendedEvent>>(&value) {
            return Ok(Self::Alternative7(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveThinkingAppendedEvent>>(&value) {
            return Ok(Self::Alternative8(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveCommentaryAppendedEvent>>(&value) {
            return Ok(Self::Alternative9(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventSessionInputAudioAppend>>(&value) {
            return Ok(Self::Alternative10(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputAudioDeltaEvent>>(&value) {
            return Ok(Self::Alternative11(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInputTranscriptDeltaEvent>>(&value) {
            return Ok(Self::Alternative12(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveOutputTranscriptDeltaEvent>>(&value) {
            return Ok(Self::Alternative13(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDelegationCreatedEvent>>(&value) {
            return Ok(Self::Alternative14(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionEvent>>(&value) {
            return Ok(Self::Alternative15(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemCreatedEvent>>(&value) {
            return Ok(Self::Alternative16(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveDecisionItemDeletedEvent>>(&value) {
            return Ok(Self::Alternative17(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveResponseEvent>>(&value) {
            return Ok(Self::Alternative18(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionUsageUpdatedEvent>>(&value) {
            return Ok(Self::Alternative19(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveSessionClosedEvent>>(&value) {
            return Ok(Self::Alternative20(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveErrorEvent>>(&value) {
            return Ok(Self::Alternative21(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveInfoEvent>>(&value) {
            return Ok(Self::Alternative22(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventTransportDtmfReceived>>(&value) {
            return Ok(Self::Alternative23(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventTransportDtmfSend>>(&value) {
            return Ok(Self::Alternative24(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventTransportDtmfSent>>(&value) {
            return Ok(Self::Alternative25(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventTransportRinging>>(&value) {
            return Ok(Self::Alternative26(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventTransportAnswered>>(&value) {
            return Ok(Self::Alternative27(v));
        }
        if let Some(v) = TryUnionInput::<Box<GenLiveServerEventTransportFailed>>(&value) {
            return Ok(Self::Alternative28(v));
        }
        Err(serde::de::Error::custom(
            "No source union member preserves the supplied fields",
        ))
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenDecision {
    pub answers: Vec<Value>,
    pub model: String,
    pub usage: Value,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveAudioFormatAudioPCM {
    pub rate: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveAudioFormatAudioPCMTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveAudioFormatAudioPCMA {
    pub rate: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveAudioFormatAudioPCMATypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveAudioFormatAudioPCMU {
    pub rate: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveAudioFormatAudioPCMUTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveClientConfig {
    #[serde(rename = "data_channel")]
    pub dataChannel: Box<GenLiveDataChannelConfig>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveClientDelegation {
    #[serde(rename = "type")]
    pub wireType: GenLiveClientDelegationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "acknowledgement_delay_ms"
    )]
    pub acknowledgementDelayMs: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveCommentaryAppendEvent {
    pub content: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "delegation_id"
    )]
    pub delegationId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenLiveCommentaryAppendEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveCommentaryAppendedEvent {
    #[serde(rename = "end_ms")]
    pub endMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "start_ms")]
    pub startMs: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveCommentaryAppendedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectClientEventTransportDtmfSend {
    pub event: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectClientEventTransportDtmfSendTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventSessionInputAudioAppend {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventSessionInputAudioAppendTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventSessionPaused {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventSessionPausedTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventSessionResumed {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventSessionResumedTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportAnswered {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportAnsweredTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportDtmfReceived {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportDtmfReceivedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportDtmfSend {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportDtmfSendTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportDtmfSent {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportDtmfSentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportFailed {
    pub error: Box<GenLiveConnectServerEventTransportFailedError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportFailedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportFailedError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportFailedErrorTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveConnectServerEventTransportRinging {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveConnectServerEventTransportRingingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveCustomVoice {
    pub id: String,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDataChannelConfig {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_client_events"
    )]
    pub allowedClientEvents: Optional<GenLiveDataChannelConfigAllowedClientEventsUnion>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "allowed_server_events"
    )]
    pub allowedServerEvents: Optional<GenLiveDataChannelConfigAllowedServerEventsUnion>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionAssistantMessage {
    pub content: GenLiveDecisionAssistantMessageContentUnion,
    pub role: GenLiveDecisionAssistantMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenLiveDecisionAssistantMessagePhaseLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionAssistantMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionChoiceOption {
    pub value: GenLiveDecisionChoiceOptionValueUnion,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionCreateEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionCreateEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionDeveloperMessage {
    pub content: GenLiveDecisionDeveloperMessageContentUnion,
    pub role: GenLiveDecisionDeveloperMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionDeveloperMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionEvent {
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "delegation_id"
    )]
    pub delegationId: Optional<String>,
    pub event: Box<GenLiveDecisionEventEvent>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "source_event_id"
    )]
    pub sourceEventId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "source_event_type"
    )]
    pub sourceEventType: Optional<GenLiveDecisionEventSourceEventTypeLiteral>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "trigger_id"
    )]
    pub triggerId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionEventEvent {
    pub decision: Box<GenDecision>,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionEventEventTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionInputText {
    pub text: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionInputTextTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionItemCreateEvent {
    pub item: Value,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionItemCreateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionItemCreatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub item: Value,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionItemCreatedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionItemDeleteEvent {
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionItemDeleteEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionItemDeletedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "item_id")]
    pub itemId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionItemDeletedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionQuestionChoice {
    pub choices: Vec<Value>,
    pub instructions: GenLiveDecisionQuestionChoiceInstructionsUnion,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionQuestionChoiceTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionQuestionPredicate {
    pub instructions: GenLiveDecisionQuestionPredicateInstructionsUnion,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionQuestionPredicateTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionQuestionScore {
    pub instructions: GenLiveDecisionQuestionScoreInstructionsUnion,
    pub levels: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionQuestionScoreTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionStoredAssistantMessage {
    pub id: String,
    pub content: GenLiveDecisionStoredAssistantMessageContentUnion,
    pub role: GenLiveDecisionStoredAssistantMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub phase: Optional<GenLiveDecisionStoredAssistantMessagePhaseLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionStoredAssistantMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionStoredDeveloperMessage {
    pub id: String,
    pub content: GenLiveDecisionStoredDeveloperMessageContentUnion,
    pub role: GenLiveDecisionStoredDeveloperMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionStoredDeveloperMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionStoredSystemMessage {
    pub id: String,
    pub content: GenLiveDecisionStoredSystemMessageContentUnion,
    pub role: GenLiveDecisionStoredSystemMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionStoredSystemMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionStoredUserMessage {
    pub id: String,
    pub content: GenLiveDecisionStoredUserMessageContentUnion,
    pub role: GenLiveDecisionStoredUserMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionStoredUserMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionSystemMessage {
    pub content: GenLiveDecisionSystemMessageContentUnion,
    pub role: GenLiveDecisionSystemMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionSystemMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionTrigger {
    pub decisions: Box<GenLiveDecisionTriggerDecisions>,
    #[serde(rename = "event_type")]
    pub eventType: GenLiveDecisionTriggerEventTypeLiteral,
    #[serde(rename = "type")]
    pub wireType: GenLiveDecisionTriggerTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionTriggerDecisions {
    pub questions: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionUserMessage {
    pub content: GenLiveDecisionUserMessageContentUnion,
    pub role: GenLiveDecisionUserMessageRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveDecisionUserMessageTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionsDelegationConfig {
    pub model: String,
    pub questions: Vec<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDecisionsDelegationUpdateConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub questions: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDelegationCreatedEvent {
    pub delegation: Box<GenLiveDelegationCreatedEventDelegation>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "offset_ms")]
    pub offsetMs: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveDelegationCreatedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveDelegationCreatedEventDelegation {
    pub id: String,
    pub target: GenLiveDelegationCreatedEventDelegationTargetLiteral,
    #[serde(rename = "type")]
    pub wireType: GenLiveDelegationCreatedEventDelegationTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_id"
    )]
    pub responseId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveErrorEvent {
    pub error: Box<GenLiveError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveErrorEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventSessionInputAudioAppend {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventSessionInputAudioAppendTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportAnswered {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportAnsweredTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportDtmfReceived {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportDtmfReceivedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportDtmfSend {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportDtmfSendTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportDtmfSent {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportDtmfSentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportFailed {
    pub error: Box<GenLiveForkServerEventTransportFailedError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportFailedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportFailedError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportFailedErrorTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkServerEventTransportRinging {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkServerEventTransportRingingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkSessionConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub client: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delegation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveForkSessionStartEvent {
    pub session: Box<GenLiveForkSessionConfig>,
    #[serde(rename = "type")]
    pub wireType: GenLiveForkSessionStartEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveFunctionTool {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveFunctionToolTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub parameters: Optional<BTreeMap<String, Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub strict: Optional<bool>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInfoEvent {
    pub code: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveInfoEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInitialItemAssistant {
    pub content: Vec<Value>,
    pub role: GenLiveInitialItemAssistantRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenLiveInitialItemAssistantStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveInitialItemAssistantTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInitialItemDeveloper {
    pub content: Vec<Value>,
    pub role: GenLiveInitialItemDeveloperRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenLiveInitialItemDeveloperStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveInitialItemDeveloperTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInitialItemUser {
    pub content: Vec<Value>,
    pub role: GenLiveInitialItemUserRoleLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub status: Optional<GenLiveInitialItemUserStatusLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing", rename = "type")]
    pub wireType: Optional<GenLiveInitialItemUserTypeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInputAudioAppendEvent {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveInputAudioAppendEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInputAudioMuteEvent {
    #[serde(rename = "type")]
    pub wireType: GenLiveInputAudioMuteEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInputAudioMutedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveInputAudioMutedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInputAudioUnmuteEvent {
    #[serde(rename = "type")]
    pub wireType: GenLiveInputAudioUnmuteEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInputAudioUnmutedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveInputAudioUnmutedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInputTranscriptDeltaEvent {
    pub delta: String,
    #[serde(rename = "end_ms")]
    pub endMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "start_ms")]
    pub startMs: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveInputTranscriptDeltaEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInstructionsAppendEvent {
    pub content: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "delegation_id"
    )]
    pub delegationId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenLiveInstructionsAppendEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveInstructionsAppendedEvent {
    #[serde(rename = "end_ms")]
    pub endMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "start_ms")]
    pub startMs: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveInstructionsAppendedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveOutputAudioDeltaEvent {
    pub delta: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveOutputAudioDeltaEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "end_ms"
    )]
    pub endMs: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "start_ms"
    )]
    pub startMs: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveOutputAudioFixturePlayEvent {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveOutputAudioFixturePlayEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveOutputAudioFixturePlayedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveOutputAudioFixturePlayedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveOutputAudioFixturePlayingEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveOutputAudioFixturePlayingEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveOutputTranscriptDeltaEvent {
    pub delta: String,
    #[serde(rename = "end_ms")]
    pub endMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "start_ms")]
    pub startMs: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveOutputTranscriptDeltaEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponseCreateEvent {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponseCreateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponseEvent {
    pub event: BTreeMap<String, Value>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponseEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "delegation_id"
    )]
    pub delegationId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponseItemCreateEvent {
    pub item: Value,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponseItemCreateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfig {
    pub model: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "include_input_audio"
    )]
    pub includeInputAudio: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenLiveResponsesDelegationConfigReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenLiveResponsesDelegationConfigServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenLiveResponsesDelegationConfigText>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<GenLiveResponsesDelegationConfigToolChoiceUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenLiveResponsesDelegationConfigReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenLiveResponsesDelegationConfigReasoningSummaryLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigText {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenLiveResponsesDelegationConfigTextVerbosityLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceApplyPatch {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceApplyPatchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceCodeInterpreter {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceCodeInterpreterTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceComputer {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceComputerTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceCustom {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceCustomTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceFileSearch {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceFileSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceImageGenerationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParam {
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode:
        Optional<GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParam {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParam {
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceShell {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceWebSearch {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceWebSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationConfigToolChoiceWebSearchPreview {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationConfigToolChoiceWebSearchPreviewTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "max_output_tokens"
    )]
    pub maxOutputTokens: Optional<i64>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub model: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "parallel_tool_calls"
    )]
    pub parallelToolCalls: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub reasoning: Optional<Box<GenLiveResponsesDelegationUpdateConfigReasoning>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "service_tier"
    )]
    pub serviceTier: Optional<GenLiveResponsesDelegationUpdateConfigServiceTierLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub text: Optional<Box<GenLiveResponsesDelegationUpdateConfigText>>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "tool_choice"
    )]
    pub toolChoice: Optional<GenLiveResponsesDelegationUpdateConfigToolChoiceUnion>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub tools: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigReasoning {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub effort: Optional<GenLiveResponsesDelegationUpdateConfigReasoningEffortLiteral>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub summary: Optional<GenLiveResponsesDelegationUpdateConfigReasoningSummaryLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigText {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub verbosity: Optional<GenLiveResponsesDelegationUpdateConfigTextVerbosityLiteral>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatch {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreter {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreterTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceComputer {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceComputerTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceCustom {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceCustomTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearch {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceImageGeneration {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceImageGenerationTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParam {
    pub tools: Vec<Value>,
    #[serde(rename = "type")]
    pub wireType:
        GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub mode: Optional<
        GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral,
    >,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParam {
    pub name: String,
    #[serde(rename = "type")]
    pub wireType:
        GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParam {
    pub name: String,
    #[serde(rename = "server_label")]
    pub serverLabel: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCalling {
    #[serde(rename = "type")]
    pub wireType:
        GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCallingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceShell {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceShellTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearch {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreview {
    #[serde(rename = "type")]
    pub wireType: GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreviewTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventSelector {
    #[serde(rename = "type")]
    pub wireType: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "response_event"
    )]
    pub responseEvent: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventSessionInputAudioAppend {
    pub audio: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventSessionInputAudioAppendTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportAnswered {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportAnsweredTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportDtmfReceived {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportDtmfReceivedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportDtmfSend {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportDtmfSendTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportDtmfSent {
    pub event: String,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportDtmfSentTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportFailed {
    pub error: Box<GenLiveServerEventTransportFailedError>,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportFailedTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportFailedError {
    pub code: String,
    pub message: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportFailedErrorTypeLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub param: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveServerEventTransportRinging {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "session_id")]
    pub sessionId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveServerEventTransportRingingTypeLiteral,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionCloseEvent {
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionCloseEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionClosedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub reason: GenLiveSessionClosedEventReasonLiteral,
    pub session: Box<GenLiveSessionResource>,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionClosedEventTypeLiteral,
    pub usage: Box<GenLiveSessionUsage>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionConfig {
    pub model: String,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub client: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delegation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "speech_eagerness"
    )]
    pub speechEagerness: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub triggers: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionResource {
    pub id: String,
    #[serde(rename = "expires_at")]
    pub expiresAt: i64,
    pub model: String,
    pub status: GenLiveSessionResourceStatusLiteral,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub audio: Optional<Box<GenLiveSessionResourceAudio>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub client: Optional<Box<GenLiveClientConfig>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delegation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub input: Optional<Vec<Value>>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub instructions: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "safety_identifier"
    )]
    pub safetyIdentifier: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "speech_eagerness"
    )]
    pub speechEagerness: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub store: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub triggers: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionResourceAudio {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub format: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub output: Optional<Value>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionStartEvent {
    pub session: Box<GenLiveSessionConfig>,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionStartEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionStartedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenLiveSessionResource>,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionStartedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionUpdateConfig {
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub delegation: Optional<Value>,
    #[serde(default, skip_serializing_if = "Optional::IsMissing")]
    pub triggers: Optional<Vec<Value>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionUpdateEvent {
    pub session: Box<GenLiveSessionUpdateConfig>,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionUpdateEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionUpdatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    pub session: Box<GenLiveSessionResource>,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionUpdatedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionUsage {
    pub seconds: f64,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "active_seconds"
    )]
    pub activeSeconds: Optional<i64>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "paused_seconds"
    )]
    pub pausedSeconds: Optional<i64>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionUsageUpdatedEvent {
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "type")]
    pub wireType: GenLiveSessionUsageUpdatedEventTypeLiteral,
    pub usage: Box<GenLiveSessionUsage>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "context_window"
    )]
    pub contextWindow: Optional<Box<GenLiveSessionUsageUpdatedEventContextWindow>>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveSessionUsageUpdatedEventContextWindow {
    #[serde(rename = "usage_ratio")]
    pub usageRatio: f64,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveThinkingAppendEvent {
    pub content: String,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "delegation_id"
    )]
    pub delegationId: Optional<String>,
    #[serde(rename = "type")]
    pub wireType: GenLiveThinkingAppendEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "event_id"
    )]
    pub eventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct GenLiveThinkingAppendedEvent {
    #[serde(rename = "end_ms")]
    pub endMs: i64,
    #[serde(rename = "event_id")]
    pub eventId: String,
    #[serde(rename = "start_ms")]
    pub startMs: i64,
    #[serde(rename = "type")]
    pub wireType: GenLiveThinkingAppendedEventTypeLiteral,
    #[serde(
        default,
        skip_serializing_if = "Optional::IsMissing",
        rename = "client_event_id"
    )]
    pub clientEventId: Optional<String>,
    #[serde(flatten)]
    pub additional: BTreeMap<String, Value>,
}

pub type PublicLiveAudioFormat = PublicLiveAudioFormatUnion;
pub type PublicLiveBuiltInVoice = PublicLiveBuiltInVoiceLiteral;
pub type PublicLiveClientEvent = PublicLiveClientEventUnion;
pub type PublicLiveConnectClientEvent = PublicLiveConnectClientEventUnion;
pub type PublicLiveConnectServerEvent = PublicLiveConnectServerEventUnion;
pub type PublicLiveDecisionJSONObject = BTreeMap<String, Value>;
pub type PublicLiveDecisionQuestion = PublicLiveDecisionQuestionUnion;
pub type PublicLiveForkClientEvent = PublicLiveForkClientEventUnion;
pub type PublicLiveForkServerEvent = PublicLiveForkServerEventUnion;
pub type PublicLiveInitialItem = PublicLiveInitialItemUnion;
pub type PublicLiveServerEvent = PublicLiveServerEventUnion;
pub type PublicLiveSpeechEagerness = PublicLiveSpeechEagernessLiteral;
impl std::fmt::Debug for GenDecision {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenDecision { .. }")
    }
}
impl std::fmt::Debug for GenLiveAudioFormatAudioPCM {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveAudioFormatAudioPCM { .. }")
    }
}
impl std::fmt::Debug for GenLiveAudioFormatAudioPCMA {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveAudioFormatAudioPCMA { .. }")
    }
}
impl std::fmt::Debug for GenLiveAudioFormatAudioPCMATypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveAudioFormatAudioPCMATypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveAudioFormatAudioPCMTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveAudioFormatAudioPCMTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveAudioFormatAudioPCMU {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveAudioFormatAudioPCMU { .. }")
    }
}
impl std::fmt::Debug for GenLiveAudioFormatAudioPCMUTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveAudioFormatAudioPCMUTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveClientConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveClientConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveClientDelegation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveClientDelegation { .. }")
    }
}
impl std::fmt::Debug for GenLiveClientDelegationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveClientDelegationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveCommentaryAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveCommentaryAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveCommentaryAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveCommentaryAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveCommentaryAppendedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveCommentaryAppendedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveCommentaryAppendedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveCommentaryAppendedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectClientEventTransportDtmfSend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectClientEventTransportDtmfSend { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectClientEventTransportDtmfSendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectClientEventTransportDtmfSendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventSessionInputAudioAppend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventSessionInputAudioAppend { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventSessionInputAudioAppendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventSessionInputAudioAppendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventSessionPaused {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventSessionPaused { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventSessionPausedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventSessionPausedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventSessionResumed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventSessionResumed { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventSessionResumedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventSessionResumedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportAnswered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportAnswered { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportAnsweredTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportAnsweredTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportDtmfReceived {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportDtmfReceived { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportDtmfReceivedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportDtmfReceivedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportDtmfSend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportDtmfSend { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportDtmfSendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportDtmfSendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportDtmfSent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportDtmfSent { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportDtmfSentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportDtmfSentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportFailed { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportFailedError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportFailedError { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportFailedErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportFailedErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportRinging {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportRinging { .. }")
    }
}
impl std::fmt::Debug for GenLiveConnectServerEventTransportRingingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveConnectServerEventTransportRingingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveCustomVoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveCustomVoice { .. }")
    }
}
impl std::fmt::Debug for GenLiveDataChannelConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDataChannelConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveDataChannelConfigAllowedClientEventsArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDataChannelConfigAllowedClientEventsArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenLiveDataChannelConfigAllowedClientEventsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDataChannelConfigAllowedClientEventsUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDataChannelConfigAllowedServerEventsArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDataChannelConfigAllowedServerEventsArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenLiveDataChannelConfigAllowedServerEventsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDataChannelConfigAllowedServerEventsUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionAssistantMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionAssistantMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionAssistantMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionAssistantMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionAssistantMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionAssistantMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionAssistantMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionAssistantMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionAssistantMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionAssistantMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionChoiceOption {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionChoiceOption { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionChoiceOptionValueUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionChoiceOptionValueUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionDeveloperMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionDeveloperMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionDeveloperMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionDeveloperMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionDeveloperMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionDeveloperMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionDeveloperMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionDeveloperMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionEventEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionEventEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionEventEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionEventEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionEventSourceEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionEventSourceEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionInputText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionInputText { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionInputTextTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionInputTextTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemDeleteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemDeleteEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemDeleteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemDeleteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemDeletedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemDeletedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionItemDeletedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionItemDeletedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionChoice {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionChoice { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionChoiceInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionChoiceInstructionsUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionChoiceTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionChoiceTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionPredicate {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionPredicate { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionPredicateInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionPredicateInstructionsUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionPredicateTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionPredicateTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionScore {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionScore { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionScoreInstructionsUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionScoreInstructionsUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionQuestionScoreTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionQuestionScoreTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredAssistantMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredAssistantMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredAssistantMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredAssistantMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredAssistantMessagePhaseLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredAssistantMessagePhaseLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredAssistantMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredAssistantMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredAssistantMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredAssistantMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredDeveloperMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredDeveloperMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredDeveloperMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredDeveloperMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredDeveloperMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredDeveloperMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredDeveloperMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredDeveloperMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredSystemMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredSystemMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredSystemMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredSystemMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredSystemMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredSystemMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredSystemMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredSystemMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredUserMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredUserMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionStoredUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionStoredUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionSystemMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionSystemMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionSystemMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionSystemMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionSystemMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionSystemMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionSystemMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionSystemMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionTrigger {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionTrigger { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionTriggerDecisions {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionTriggerDecisions { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionTriggerEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionTriggerEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionTriggerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionTriggerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionUserMessage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionUserMessage { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionUserMessageContentUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionUserMessageContentUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionUserMessageRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionUserMessageRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionUserMessageTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionUserMessageTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionsDelegationConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionsDelegationConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveDecisionsDelegationUpdateConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDecisionsDelegationUpdateConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveDelegationCreatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDelegationCreatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveDelegationCreatedEventDelegation {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDelegationCreatedEventDelegation { .. }")
    }
}
impl std::fmt::Debug for GenLiveDelegationCreatedEventDelegationTargetLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDelegationCreatedEventDelegationTargetLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDelegationCreatedEventDelegationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDelegationCreatedEventDelegationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveDelegationCreatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveDelegationCreatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveError { .. }")
    }
}
impl std::fmt::Debug for GenLiveErrorEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveErrorEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveErrorEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveErrorEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventSessionInputAudioAppend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventSessionInputAudioAppend { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventSessionInputAudioAppendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventSessionInputAudioAppendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportAnswered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportAnswered { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportAnsweredTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportAnsweredTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportDtmfReceived {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportDtmfReceived { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportDtmfReceivedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportDtmfReceivedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportDtmfSend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportDtmfSend { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportDtmfSendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportDtmfSendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportDtmfSent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportDtmfSent { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportDtmfSentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportDtmfSentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportFailed { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportFailedError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportFailedError { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportFailedErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportFailedErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportRinging {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportRinging { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkServerEventTransportRingingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkServerEventTransportRingingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkSessionConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkSessionConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkSessionStartEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkSessionStartEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveForkSessionStartEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveForkSessionStartEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveFunctionTool {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveFunctionTool { .. }")
    }
}
impl std::fmt::Debug for GenLiveFunctionToolTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveFunctionToolTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInfoEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInfoEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInfoEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInfoEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemAssistant {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemAssistant { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemAssistantRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemAssistantRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemAssistantStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemAssistantStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemAssistantTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemAssistantTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemDeveloper {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemDeveloper { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemDeveloperRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemDeveloperRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemDeveloperStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemDeveloperStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemDeveloperTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemDeveloperTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemUser {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemUser { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemUserRoleLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemUserRoleLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemUserStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemUserStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInitialItemUserTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInitialItemUserTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioMuteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioMuteEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioMuteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioMuteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioMutedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioMutedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioMutedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioMutedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioUnmuteEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioUnmuteEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioUnmuteEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioUnmuteEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioUnmutedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioUnmutedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputAudioUnmutedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputAudioUnmutedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInputTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInputTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInstructionsAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInstructionsAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInstructionsAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInstructionsAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveInstructionsAppendedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInstructionsAppendedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveInstructionsAppendedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveInstructionsAppendedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioFixturePlayEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioFixturePlayEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioFixturePlayEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioFixturePlayEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioFixturePlayedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioFixturePlayedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioFixturePlayedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioFixturePlayedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioFixturePlayingEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioFixturePlayingEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputAudioFixturePlayingEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputAudioFixturePlayingEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputTranscriptDeltaEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputTranscriptDeltaEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveOutputTranscriptDeltaEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveOutputTranscriptDeltaEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponseCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponseCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponseCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponseCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponseEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponseEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponseEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponseEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponseItemCreateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponseItemCreateEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponseItemCreateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponseItemCreateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigReasoning { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigText { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigTextVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigTextVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceApplyPatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceApplyPatch { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceApplyPatchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceApplyPatchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceCodeInterpreterTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceCodeInterpreterTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceComputer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceComputer { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceComputerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceComputerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceCustom { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceCustomTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceCustomTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceFileSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceFileSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceImageGeneration { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceImageGenerationTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceImageGenerationTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParam { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCalling { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCallingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationConfigToolChoiceProgrammaticToolCallingTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceShell { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceWebSearchPreview {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceWebSearchPreview { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceWebSearchPreviewTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationConfigToolChoiceWebSearchPreviewTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationConfigToolChoiceWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationConfigToolChoiceWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigReasoning {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigReasoning { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigReasoningEffortLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigReasoningEffortLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigReasoningSummaryLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigReasoningSummaryLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigServiceTierLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigServiceTierLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigText {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigText { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigTextVerbosityLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigTextVerbosityLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatch { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceApplyPatchTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceArm0Literal {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceArm0Literal { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreter {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreter { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreterTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceCodeInterpreterTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceComputer {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceComputer { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceComputerTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceComputerTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceCustom {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceCustom { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceCustomTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceCustomTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearch { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceFileSearchTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceImageGeneration {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceImageGeneration { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceImageGenerationTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceImageGenerationTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParam
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamModeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceLiveAllowedToolsChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParam
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceLiveFunctionToolChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParam {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParam { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceLiveMCPToolChoiceParamTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCalling {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCalling { .. }",
        )
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCallingTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceProgrammaticToolCallingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceShell {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceShell { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceShellTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceShellTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceUnion { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearch {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearch { .. }")
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreview {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreview { .. }")
    }
}
impl std::fmt::Debug
    for GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreviewTypeLiteral
{
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str(
            "GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchPreviewTypeLiteral { .. }",
        )
    }
}
impl std::fmt::Debug for GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveResponsesDelegationUpdateConfigToolChoiceWebSearchTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventSelector {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventSelector { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventSessionInputAudioAppend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventSessionInputAudioAppend { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventSessionInputAudioAppendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventSessionInputAudioAppendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportAnswered {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportAnswered { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportAnsweredTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportAnsweredTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportDtmfReceived {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportDtmfReceived { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportDtmfReceivedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportDtmfReceivedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportDtmfSend {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportDtmfSend { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportDtmfSendTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportDtmfSendTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportDtmfSent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportDtmfSent { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportDtmfSentTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportDtmfSentTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportFailed {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportFailed { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportFailedError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportFailedError { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportFailedErrorTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportFailedErrorTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportFailedTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportFailedTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportRinging {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportRinging { .. }")
    }
}
impl std::fmt::Debug for GenLiveServerEventTransportRingingTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveServerEventTransportRingingTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionCloseEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionCloseEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionCloseEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionCloseEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionClosedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionClosedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionClosedEventReasonLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionClosedEventReasonLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionClosedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionClosedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionResource {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionResource { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionResourceAudio {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionResourceAudio { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionResourceStatusLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionResourceStatusLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionStartEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionStartEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionStartEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionStartEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionStartedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionStartedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionStartedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionStartedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUpdateConfig {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUpdateConfig { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUpdateEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUpdateEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUpdateEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUpdateEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUpdatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUpdatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUpdatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUpdatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUsage {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUsage { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUsageUpdatedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUsageUpdatedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUsageUpdatedEventContextWindow {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUsageUpdatedEventContextWindow { .. }")
    }
}
impl std::fmt::Debug for GenLiveSessionUsageUpdatedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveSessionUsageUpdatedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveThinkingAppendEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveThinkingAppendEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveThinkingAppendEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveThinkingAppendEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for GenLiveThinkingAppendedEvent {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveThinkingAppendedEvent { .. }")
    }
}
impl std::fmt::Debug for GenLiveThinkingAppendedEventTypeLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("GenLiveThinkingAppendedEventTypeLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicLiveAudioFormatUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveAudioFormatUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveBuiltInVoiceLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveBuiltInVoiceLiteral { .. }")
    }
}
impl std::fmt::Debug for PublicLiveClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveConnectClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveConnectClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveConnectServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveConnectServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveDecisionQuestionUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveDecisionQuestionUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveForkClientEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveForkClientEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveForkServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveForkServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveInitialItemUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveInitialItemUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveServerEventUnion {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveServerEventUnion { .. }")
    }
}
impl std::fmt::Debug for PublicLiveSpeechEagernessLiteral {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        out.write_str("PublicLiveSpeechEagernessLiteral { .. }")
    }
}
