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
pub use ConfigModule::Config;
pub use ErrorModule::{ApiError, ApiErrorBody, ApiErrorKind, Error, TransportKind};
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

pub mod Audio;
pub mod Images;

pub mod FineTuning;
pub mod VectorStores;

#[path = "IndexedRequest.rs"]
mod IndexedRequestModule;
pub use IndexedRequestModule::{
    IndexedList, IndexedNextPage, IndexedPage, IndexedRequest, RequiredNullable,
};

pub mod AdminResources;
pub mod ExtraResources;
pub mod IndexedResources;
pub mod SpecialResources;
pub mod Webhook;
pub mod WebhookTypes;
pub mod Workflows;
