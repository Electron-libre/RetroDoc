//! The types shared by every provider: messages, requests, responses, the
//! error, and the [`LlmProvider`] contract.

use async_trait::async_trait;

use crate::usage::Usage;

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
    /// The tools an assistant message asked for, given back in the history
    /// of the next request (empty for every other message).
    pub tool_calls: Vec<ToolCall>,
    /// The call a [`Role::Tool`] message answers.
    pub tool_call_id: Option<String>,
    /// The reasoning a thinking model wrote before the calls of an assistant
    /// message, given back with them in the fields its server sent (TCL-18).
    pub reasoning: Option<Reasoning>,
}

impl ChatMessage {
    /// A message holding text only.
    #[must_use]
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            tool_calls: Vec::new(),
            tool_call_id: None,
            reasoning: None,
        }
    }

    /// An assistant answer that asked for tools, to give back in the history:
    /// its text (often empty) and its calls.
    #[must_use]
    pub fn assistant_calls(content: impl Into<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            tool_calls,
            ..Self::new(Role::Assistant, content)
        }
    }

    /// The same message with the reasoning of the answer it gives back
    /// (none: no reasoning field is sent, as a server may refuse one).
    #[must_use]
    pub fn with_reasoning(self, reasoning: Option<Reasoning>) -> Self {
        Self { reasoning, ..self }
    }

    /// The result of the call `call_id`.
    #[must_use]
    pub fn tool_result(call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            tool_call_id: Some(call_id.into()),
            ..Self::new(Role::Tool, content)
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    /// The result of a tool call (`specs/tool-calling.md`).
    Tool,
}

impl Role {
    pub(crate) fn as_api_str(self) -> &'static str {
        match self {
            Role::System => "system",
            Role::User => "user",
            Role::Assistant => "assistant",
            Role::Tool => "tool",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CompletionRequest {
    pub messages: Vec<ChatMessage>,
    /// Model to use; overrides the one from the config if present.
    pub model: Option<String>,
    /// Shape of the JSON answer the caller expects. A provider that supports
    /// it asks the server to constrain the answer to it; the caller still
    /// parses leniently, as the schema may be ignored or refused.
    pub json_schema: Option<ResponseSchema>,
    /// The tools the model may call instead of answering in text (none: no
    /// `tools` sent). ADR 0046, `specs/tool-calling.md`.
    pub tools: Vec<ToolSpec>,
}

/// A tool offered to the model.
#[derive(Debug, Clone)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// JSON schema of the arguments (an `object`).
    pub parameters: serde_json::Value,
}

/// A call to a tool the model asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    /// The id the server gave the call; its result names it back.
    pub id: String,
    pub name: String,
    /// The arguments as the raw text the server sent (meant to be a JSON
    /// object, never checked: the caller parses them).
    pub arguments: String,
}

/// The reasoning a thinking model sent with an answer, each field as its
/// server named it, so it goes back in the same fields and in no other
/// (TCL-17, TCL-18). A field the server did not send is `None`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Reasoning {
    /// `reasoning_content`, the field of `DeepSeek`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_content: Option<String>,
    /// `reasoning`, the field of `OpenRouter` and Ollama.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning: Option<String>,
    /// `reasoning_details`, the typed entries of `OpenRouter` (encrypted ones
    /// included), kept as the JSON the server sent (TCL-20).
    #[serde(
        default,
        rename = "reasoning_details",
        skip_serializing_if = "Option::is_none"
    )]
    pub details: Option<serde_json::Value>,
}

impl Reasoning {
    /// This reasoning, `None` when the server sent no field of it.
    pub(crate) fn if_sent(self) -> Option<Self> {
        (self != Self::default()).then_some(self)
    }
}

/// A JSON schema the answer should follow (sent as `response_format`).
#[derive(Debug, Clone)]
pub struct ResponseSchema {
    /// Name of the schema (letters, digits, `_` and `-`).
    pub name: String,
    pub schema: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct CompletionResponse {
    pub content: String,
    pub model: String,
    /// Tokens the server billed for this call, when it says so. `None` when
    /// the server sends no (or an incomplete) `usage` block: never estimated.
    pub usage: Option<Usage>,
    /// The server cut the answer at its completion limit (`finish_reason=length`): `content` is
    /// incomplete, and asking the same question again would be cut at the same place.
    pub truncated: bool,
    /// The tools the model asked for, in the order of the answer (empty for
    /// a text answer).
    pub tool_calls: Vec<ToolCall>,
    /// The reasoning of a thinking model, to give back with its calls
    /// ([`ChatMessage::with_reasoning`]); none when the server sent none.
    pub reasoning: Option<Reasoning>,
}

#[derive(Debug, thiserror::Error)]
pub enum LlmError {
    /// The variable of the API key is unset; `other` is the default variable of the other
    /// provider when it is set, with the `provider` value that reads it (FRE-1, FRE-5).
    #[error(
        "environment variable {key_env} is not set: it holds the LLM API key (`export {key_env}=<key>`, \
         or a line `{key_env}=<key>` in a `.env` file of the current directory or a parent); \
         `api_key_env` in `[llm]` of `retrodoc.toml` names another variable{}",
        other_key(other.as_ref())
    )]
    MissingApiKey {
        key_env: String,
        other: Option<(String, String)>,
    },
    /// The server refused the key (HTTP 401): `account` is the provider or the server, `server`
    /// its message, `hint` the provider the shape of the key points to (FRE-2, FRE-6).
    #[error(
        "{account} refused the API key in {key_env} (HTTP 401: {server}): check the key, and that \
         `provider` in `[llm]` of `retrodoc.toml` is the provider it belongs to{hint}"
    )]
    KeyRefused {
        account: String,
        key_env: String,
        server: String,
        hint: String,
    },
    /// The account of the key has no credit left (HTTP 402, FRE-3).
    #[error(
        "the account of the API key in {key_env} has no credit left at {account} (HTTP 402: {server}): \
         add credit, then run the same command again (`generate` resumes where it stopped)"
    )]
    NoCredit {
        account: String,
        key_env: String,
        server: String,
    },
    /// The next call would take the tokens of the command past its cap (CAP-2).
    #[error(
        "the token cap stopped the command: {used} tokens used, and the next call would pass the cap of {cap} \
         (set by `token_cap` in `[llm]` of `retrodoc.toml`, or by `--token-cap` on the commands that take it)"
    )]
    TokenCap { used: u64, cap: u64 },
    /// Under a cap, a server answered `model` without token counts (CAP-8).
    #[error(
        "the server answering {model} reports no token counts, so the token cap cannot hold: remove the cap \
         (`token_cap` in `[llm]` of `retrodoc.toml`, and `--token-cap`) to run on this server"
    )]
    NoUsageUnderCap { model: String },
    #[error("network call to the LLM provider failed: {0}")]
    Transport(String),
    #[error("invalid response from the LLM provider: {0}")]
    InvalidResponse(String),
    #[error("LLM provider \"{0}\" is not supported (openrouter and deepseek are)")]
    UnsupportedProvider(String),
}

impl LlmError {
    /// The key, the account or the token cap refuses every call: going on without an answer would
    /// only repeat the refusal, so the run stops (FRE-10, CAP-7).
    #[must_use]
    pub fn refuses_every_call(&self) -> bool {
        matches!(
            self,
            Self::KeyRefused { .. }
                | Self::NoCredit { .. }
                | Self::TokenCap { .. }
                | Self::NoUsageUnderCap { .. }
        )
    }

    /// The token cap of the command refuses every call from now on: the command ends (CAP-9).
    #[must_use]
    pub fn ends_the_capped_command(&self) -> bool {
        matches!(self, Self::TokenCap { .. } | Self::NoUsageUnderCap { .. })
    }
}

/// The end of the message of a missing key that names the key of the other provider.
fn other_key(other: Option<&(String, String)>) -> String {
    other.map_or_else(String::new, |(variable, provider)| {
        format!(
            "; {variable} is set: for that key, set {} in `[llm]`",
            retrodoc_core::config::provider_settings(provider)
        )
    })
}

/// Contract shared by every LLM provider, so other providers than
/// `OpenRouter` can be added without touching the rest of the pipeline.
#[async_trait]
pub trait LlmProvider: Send + Sync {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, LlmError>;

    /// Tells the provider that the answer it just gave could not be parsed
    /// by the caller (`skipped`: the caller gave up on that unit instead of
    /// asking again). Providers that count things override it; the wrappers
    /// pass it on.
    fn note_unparseable_answer(&self, _skipped: bool) {}

    /// The model this provider asks for when a request names none. The
    /// passes put it in the fingerprint of their cached results, so a new
    /// model redoes them (ADR 0023). Empty when the provider has no fixed one.
    #[allow(clippy::unnecessary_literal_bound)] // implementations return a borrowed field
    fn model(&self) -> &str {
        ""
    }

    /// The language this provider asks the answers in, when it asks one (ADR 0041). The passes whose
    /// print holds no model put it in their print instead.
    fn language(&self) -> Option<&str> {
        None
    }
}

/// A shared provider is a provider: a wrapper such as [`crate::UsageProvider`] can take one.
#[async_trait]
impl<P: LlmProvider + ?Sized> LlmProvider for std::sync::Arc<P> {
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse, LlmError> {
        (**self).complete(request).await
    }

    fn note_unparseable_answer(&self, skipped: bool) {
        (**self).note_unparseable_answer(skipped);
    }

    fn model(&self) -> &str {
        (**self).model()
    }

    fn language(&self) -> Option<&str> {
        (**self).language()
    }
}
