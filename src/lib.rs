#![doc = include_str!("../README.md")]

#[path = "Binary.rs"]
mod BinaryModule;
#[path = "Client.rs"]
mod ClientModule;
#[path = "Concurrency.rs"]
mod ConcurrencyModule;
#[path = "Config.rs"]
mod ConfigModule;
#[path = "Error.rs"]
mod ErrorModule;
#[path = "Multipart.rs"]
mod MultipartModule;
#[path = "Pagination.rs"]
mod PaginationModule;
#[path = "Streaming.rs"]
mod StreamingModule;

pub use BinaryModule::BinaryStream;
pub(crate) use ClientModule::EncodeSegment;
pub use ClientModule::{Client, RawResponse, RequestOptions};
pub use ConcurrencyModule::RunBounded;
pub use ConfigModule::{Config, DefaultUpdate};
pub use ErrorModule::{
    ApiError, ApiErrorBody, ApiErrorKind, ChatFinishFailure, ChatFinishReason, Error,
    ErrorBodyRetention, TransportKind,
};
pub use MultipartModule::MultipartBody;
pub use PaginationModule::PageCursor;
pub use StreamingModule::{SseEvent, SseStream};

pub mod Chat;
pub mod Models;
pub mod Responses;

pub mod Batches;
pub mod Embeddings;
pub mod Files;
pub mod Moderations;
pub mod Uploads;

#[path = "MediaForms.rs"]
mod MediaFormsModule;
pub use MediaFormsModule::NonStreamingFlag;
#[path = "RetryPolicy.rs"]
mod RetryPolicyModule;

pub mod Audio;
pub mod Images;

pub mod FineTuning;
pub mod VectorStores;

#[path = "IndexedRequest.rs"]
mod IndexedRequestModule;
pub use IndexedRequestModule::{
    IndexedItems, IndexedList, IndexedNextPage, IndexedPage, IndexedPages, IndexedRequest,
    RequiredNullable,
};

pub mod AdminResources;
pub mod ChatStreamEvents;
pub mod ExtraResources;
pub mod IndexedResources;
#[path = "Omittable.rs"]
mod OmittableModule;
pub mod PartialJson;
pub mod SpecialResources;
pub mod Structured;
pub mod StructuredChat;
pub mod StructuredResponses;
pub mod Webhook;
pub mod WebhookTypes;
pub mod Workflows;
pub use OmittableModule::Omittable;
pub mod AgentFiles;
pub mod AgentTurns;
pub mod AssistantWorkflows;
pub use openai_rust_types_common::CommonPublicTypes;
pub use openai_rust_types_common::DataPublic1Types;
pub use openai_rust_types_realtime::LivePublic1Types;
pub mod Providers;
pub mod QueryString;
pub use openai_rust_types_beta_one::{BetaPublic1Types, BetaPublic4Types};
pub use openai_rust_types_beta_three::BetaPublic3Types;
pub use openai_rust_types_beta_two::BetaPublic2Types;
pub use openai_rust_types_realtime::RealtimePublic1Types;
pub use openai_rust_types_realtime::RealtimePublic2Types;
pub use openai_rust_types_responses_one::ResponsePublic1Types;
pub use openai_rust_types_responses_three::ResponsePublic3Types;
pub use openai_rust_types_responses_two::ResponsePublic2Types;
pub mod Deprecation;
pub mod RateLimit;
pub mod RetryObservation;
pub use RateLimit::RateLimitBudget;
pub mod SigV4;
pub mod Socket;
pub mod StrictStableResources;

pub mod WireContract;

pub mod CanonicalItems;

pub mod WireModels;
