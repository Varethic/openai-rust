// Exact pinned public source runtime deprecations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeprecationNotice {
    pub operation: &'static str,
    pub message: &'static str,
}
pub static Notices: &[DeprecationNotice] = &[
    DeprecationNotice {
        operation: "client.audio.translations.create",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.beta.assistants.create",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.beta.assistants.delete",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.beta.assistants.list",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.beta.assistants.retrieve",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.beta.assistants.update",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.beta.threads.create",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.create_and_run",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.create_and_run_poll",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.create_and_run_stream",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.delete",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.messages.create",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.messages.delete",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.messages.list",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.messages.retrieve",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.messages.update",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.retrieve",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.cancel",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.create",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.create_and_poll",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.create_and_stream",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.list",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.poll",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.retrieve",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.steps.list",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.steps.retrieve",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.stream",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.submit_tool_outputs",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.submit_tool_outputs_and_poll",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.submit_tool_outputs_stream",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.runs.update",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.beta.threads.update",
        message: "The Assistants API is deprecated in favor of the Responses API",
    },
    DeprecationNotice {
        operation: "client.completions.create",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.evals.create",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.delete",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.list",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.retrieve",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.cancel",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.create",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.delete",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.list",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.output_items.list",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.output_items.retrieve",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.runs.retrieve",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.evals.update",
        message: "The Evals API is deprecated. OpenAI scheduled its shutdown for November 30, 2026. Use Promptfoo instead.",
    },
    DeprecationNotice {
        operation: "client.files.retrieve_content",
        message: "The `.content()` method should be used instead",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.alpha.graders.run",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.alpha.graders.validate",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.checkpoints.permissions.create",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.checkpoints.permissions.delete",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.checkpoints.permissions.list",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.checkpoints.permissions.retrieve",
        message: "Retrieve is deprecated. Please swap to the paginated list method instead.",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.cancel",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.checkpoints.list",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.create",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.list",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.list_events",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.pause",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.resume",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.fine_tuning.jobs.retrieve",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.images.create_variation",
        message: "deprecated",
    },
    DeprecationNotice {
        operation: "client.videos.create",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.create_and_poll",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.create_character",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.delete",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.download_content",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.edit",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.extend",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.get_character",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.list",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.poll",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.remix",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
    DeprecationNotice {
        operation: "client.videos.retrieve",
        message: "The Sora API is scheduled to permanently shut down on September 24, 2026.",
    },
];
pub fn OperationDeprecation(operation: &str) -> Option<&'static DeprecationNotice> {
    Notices
        .binary_search_by(|n| n.operation.cmp(operation))
        .ok()
        .and_then(|idx| Notices.get(idx))
}
pub type DeprecationObserver = std::sync::Arc<dyn Fn(DeprecationNotice) + Send + Sync + 'static>;
