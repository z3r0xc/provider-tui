use crate::config::Provider;
use reqwest::{Client, Response};
use serde::Deserialize;
use serde_json::json;
use std::{
    error::Error,
    fmt,
    time::{Duration, Instant},
};
use tokio::sync::mpsc::UnboundedSender;

const MAX_ERROR_BODY: usize = 16 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiError {
    Http {
        status: u16,
        code: Option<String>,
        message: String,
    },
    Timeout,
    Connection(String),
    Tls(String),
    InvalidResponse(String),
    EmptyStream,
    NoTokens,
}

impl ApiError {
    pub fn code(&self) -> Option<&str> {
        match self {
            Self::Http { code, .. } => code.as_deref(),
            _ => None,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Http {
                status: 401, code, ..
            } if code.as_deref() == Some("invalid_api_key") => {
                f.write_str("API-ключ недействителен. Отредактируйте провайдера.")
            }
            Self::Http {
                status,
                code: Some(code),
                message,
            } => {
                write!(f, "HTTP {status} ({code}): {message}")
            }
            Self::Http {
                status,
                code: None,
                message,
            } => {
                write!(f, "HTTP {status}: {message}")
            }
            Self::Timeout => f.write_str("запрос превысил таймаут"),
            Self::Connection(message) => write!(f, "ошибка соединения: {message}"),
            Self::Tls(message) => write!(f, "ошибка TLS-соединения: {message}"),
            Self::InvalidResponse(message) => write!(f, "некорректный ответ: {message}"),
            Self::EmptyStream => f.write_str("поток завершился без содержимого и usage"),
            Self::NoTokens => f.write_str("в ответе нет сгенерированных токенов"),
        }
    }
}

impl Error for ApiError {}

#[derive(Deserialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Deserialize)]
struct ErrorBody {
    code: Option<String>,
    message: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
}

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    id: String,
}

pub fn build_client(timeout: Duration) -> Result<Client, ApiError> {
    Client::builder()
        .timeout(timeout)
        .connect_timeout(timeout.min(Duration::from_secs(15)))
        .build()
        .map_err(map_reqwest)
}

pub async fn fetch_models(
    client: &Client,
    provider: &Provider,
    filters: &[String],
) -> Result<Vec<String>, ApiError> {
    let endpoint = provider
        .endpoint("models")
        .map_err(|error| ApiError::InvalidResponse(error.to_string()))?;
    let response = client
        .get(endpoint)
        .bearer_auth(&provider.api_key)
        .send()
        .await
        .map_err(map_reqwest)?;
    if !response.status().is_success() {
        return Err(http_error(response, provider).await);
    }
    let response = response
        .json::<ModelsResponse>()
        .await
        .map_err(map_reqwest)?;
    let filters: Vec<String> = filters.iter().map(|filter| filter.to_lowercase()).collect();
    let mut ids: Vec<String> = response.data.into_iter().map(|entry| entry.id).collect();
    ids.sort();
    ids.retain(|id| {
        filters.is_empty()
            || filters
                .iter()
                .any(|filter| id.to_lowercase().contains(filter))
    });
    Ok(ids)
}

async fn http_error(mut response: Response, provider: &Provider) -> ApiError {
    let status = response.status().as_u16();
    let mut bytes = Vec::new();
    while bytes.len() < MAX_ERROR_BODY {
        match response.chunk().await {
            Ok(Some(chunk)) => {
                let remaining = MAX_ERROR_BODY - bytes.len();
                bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
            }
            Ok(None) => break,
            Err(error) => return map_reqwest(error),
        }
    }
    let body = serde_json::from_slice::<ErrorEnvelope>(&bytes)
        .ok()
        .map(|envelope| envelope.error);
    let code = body
        .as_ref()
        .and_then(|body| body.code.clone())
        .map(|code| redact_server_text(&code, &provider.api_key));
    let message = body
        .and_then(|body| body.message.or(body.kind))
        .unwrap_or_else(|| "ошибка запроса".into());
    ApiError::Http {
        status,
        code,
        message: redact_server_text(&message, &provider.api_key),
    }
}

fn redact_server_text(text: &str, api_key: &str) -> String {
    let text = if api_key.is_empty() {
        text.to_owned()
    } else {
        text.replace(api_key, "[REDACTED]")
    };
    let text = redact_marked_values(&text, "Authorization:", true);
    redact_marked_values(&text, "Bearer ", true)
}

fn redact_marked_values(text: &str, marker: &str, authorization: bool) -> String {
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = find_ascii_case(rest, marker) {
        let prefix_end = start + marker.len();
        output.push_str(&rest[..prefix_end]);
        rest = &rest[prefix_end..];
        if authorization {
            let whitespace = rest.len() - rest.trim_start().len();
            output.push_str(&rest[..whitespace]);
            rest = &rest[whitespace..];
            if rest
                .get(..7)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("Bearer "))
            {
                output.push_str(&rest[..7]);
                rest = &rest[7..];
            }
        }
        let end = rest
            .char_indices()
            .find_map(|(index, character)| {
                (character.is_whitespace() || matches!(character, ',' | ';' | '"' | '\'' | '}'))
                    .then_some(index)
            })
            .unwrap_or(rest.len());
        if end > 0 {
            output.push_str("[REDACTED]");
        }
        rest = &rest[end..];
    }
    output.push_str(rest);
    output
}

fn find_ascii_case(text: &str, marker: &str) -> Option<usize> {
    text.as_bytes()
        .windows(marker.len())
        .position(|window| window.eq_ignore_ascii_case(marker.as_bytes()))
}

fn map_reqwest(error: reqwest::Error) -> ApiError {
    if error.is_timeout() {
        return ApiError::Timeout;
    }
    if has_tls_source(&error) {
        return ApiError::Tls(error.to_string());
    }
    if error.is_connect() {
        return ApiError::Connection(error.to_string());
    }
    if error.is_decode() {
        return ApiError::InvalidResponse(error.to_string());
    }
    ApiError::Connection(error.to_string())
}

fn has_tls_source(error: &reqwest::Error) -> bool {
    let mut current: Option<&dyn Error> = Some(error);
    while let Some(error) = current {
        let message = error.to_string().to_lowercase();
        if ["tls", "certificate", "rustls", "ssl"]
            .iter()
            .any(|needle| message.contains(needle))
        {
            return true;
        }
        current = error.source();
    }
    false
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModelMetrics {
    pub ttft: Option<Duration>,
    pub generation: Option<Duration>,
    pub total: Option<Duration>,
    pub tokens: u64,
    pub reasoning: u64,
    pub prompt_tokens: u64,
    pub chunks: u64,
    pub stream: bool,
}

impl Default for ModelMetrics {
    fn default() -> Self {
        Self {
            ttft: None,
            generation: None,
            total: None,
            tokens: 0,
            reasoning: 0,
            prompt_tokens: 0,
            chunks: 0,
            stream: true,
        }
    }
}

impl ModelMetrics {
    pub fn tps(&self) -> Option<f64> {
        match (self.tokens, self.total) {
            (tokens, Some(total)) if tokens > 0 && !total.is_zero() => {
                Some(tokens as f64 / total.as_secs_f64())
            }
            _ => None,
        }
    }
}

pub struct CheckOptions {
    pub prompt: String,
    pub max_tokens: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModelProgress {
    Started,
    Chunk { chunks: u64, ttft: Option<Duration> },
}

#[derive(Deserialize)]
struct StreamEvent {
    #[serde(default)]
    choices: Vec<StreamChoice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct StreamChoice {
    delta: StreamDelta,
}

#[derive(Deserialize)]
struct StreamDelta {
    content: Option<String>,
    reasoning_content: Option<String>,
}

#[derive(Deserialize)]
struct Usage {
    completion_tokens: Option<u64>,
    prompt_tokens: Option<u64>,
    completion_tokens_details: Option<CompletionTokensDetails>,
    reasoning_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct CompletionTokensDetails {
    reasoning_tokens: Option<u64>,
}

#[derive(Deserialize)]
struct PlainResponse {
    usage: Option<Usage>,
}

pub async fn test_model(
    client: &Client,
    provider: &Provider,
    model: &str,
    options: &CheckOptions,
    progress: &UnboundedSender<ModelProgress>,
) -> Result<ModelMetrics, ApiError> {
    let _ = progress.send(ModelProgress::Started);
    let start = Instant::now();
    let response = send_chat(client, provider, model, options, true).await?;
    let (mut metrics, usage) = stream_test(response, start, progress).await?;

    let has_usage_tokens = usage.as_ref().is_some_and(|usage| {
        usage.completion_tokens.unwrap_or(0) > 0
            || usage.prompt_tokens.unwrap_or(0) > 0
            || reasoning_tokens(usage) > 0
    });
    if metrics.chunks == 0 && !has_usage_tokens {
        return plain_test(client, provider, model, options, start).await;
    }

    metrics.tokens = match usage.as_ref() {
        Some(usage) => {
            metrics.reasoning = reasoning_tokens(usage);
            metrics.prompt_tokens = usage.prompt_tokens.unwrap_or(0);
            usage.completion_tokens.unwrap_or(metrics.chunks)
        }
        None => metrics.chunks,
    };
    metrics.total = Some(start.elapsed());
    metrics.generation = metrics
        .ttft
        .map(|ttft| metrics.total.unwrap().saturating_sub(ttft));
    Ok(metrics)
}

async fn stream_test(
    mut response: Response,
    start: Instant,
    progress: &UnboundedSender<ModelProgress>,
) -> Result<(ModelMetrics, Option<Usage>), ApiError> {
    let mut metrics = ModelMetrics::default();
    let mut usage = None;
    let mut pending = Vec::new();
    let mut done = false;

    while !done {
        let Some(chunk) = response.chunk().await.map_err(map_reqwest)? else {
            break;
        };
        pending.extend_from_slice(&chunk);
        let mut consumed = 0;
        while let Some(relative_end) = pending[consumed..].iter().position(|byte| *byte == b'\n') {
            let end = consumed + relative_end;
            let line = without_carriage_return(&pending[consumed..end]);
            done = process_sse_line(line, start, progress, &mut metrics, &mut usage);
            consumed = end + 1;
            if done {
                break;
            }
        }
        if consumed > 0 {
            pending.drain(..consumed);
        }
    }
    if !done && !pending.is_empty() {
        process_sse_line(
            without_carriage_return(&pending),
            start,
            progress,
            &mut metrics,
            &mut usage,
        );
    }
    Ok((metrics, usage))
}

async fn send_chat(
    client: &Client,
    provider: &Provider,
    model: &str,
    options: &CheckOptions,
    stream: bool,
) -> Result<Response, ApiError> {
    let endpoint = provider
        .endpoint("chat/completions")
        .map_err(|error| ApiError::InvalidResponse(error.to_string()))?;
    let mut body = json!({
        "model": model,
        "messages": [{"role": "user", "content": options.prompt}],
        "max_tokens": options.max_tokens,
        "stream": stream,
    });
    if stream {
        body["stream_options"] = json!({"include_usage": true});
    }
    let response = client
        .post(endpoint)
        .bearer_auth(&provider.api_key)
        .json(&body)
        .send()
        .await
        .map_err(map_reqwest)?;
    if !response.status().is_success() {
        return Err(http_error(response, provider).await);
    }
    Ok(response)
}

fn process_sse_line(
    line: &[u8],
    start: Instant,
    progress: &UnboundedSender<ModelProgress>,
    metrics: &mut ModelMetrics,
    usage: &mut Option<Usage>,
) -> bool {
    let Ok(line) = std::str::from_utf8(line) else {
        return false;
    };
    let Some(data) = line.strip_prefix("data:") else {
        return false;
    };
    let data = data.trim();
    if data == "[DONE]" {
        return true;
    }
    let Ok(StreamEvent {
        choices,
        usage: event_usage,
    }) = serde_json::from_str(data)
    else {
        return false;
    };
    if event_usage.is_some() {
        *usage = event_usage;
    }
    let has_content = choices.iter().any(|choice| {
        [&choice.delta.content, &choice.delta.reasoning_content]
            .into_iter()
            .any(|value| value.as_deref().is_some_and(|value| !value.is_empty()))
    });
    if has_content {
        metrics.chunks += 1;
        let ttft = *metrics.ttft.get_or_insert_with(|| start.elapsed());
        let _ = progress.send(ModelProgress::Chunk {
            chunks: metrics.chunks,
            ttft: Some(ttft),
        });
    }
    false
}

fn without_carriage_return(line: &[u8]) -> &[u8] {
    if line.last() == Some(&b'\r') {
        &line[..line.len() - 1]
    } else {
        line
    }
}

fn reasoning_tokens(usage: &Usage) -> u64 {
    usage
        .completion_tokens_details
        .as_ref()
        .and_then(|details| details.reasoning_tokens)
        .or(usage.reasoning_tokens)
        .unwrap_or(0)
}

async fn plain_test(
    client: &Client,
    provider: &Provider,
    model: &str,
    options: &CheckOptions,
    start: Instant,
) -> Result<ModelMetrics, ApiError> {
    let response = send_chat(client, provider, model, options, false)
        .await?
        .json::<PlainResponse>()
        .await
        .map_err(map_reqwest)?;
    let usage = response.usage.ok_or(ApiError::NoTokens)?;
    let tokens = usage.completion_tokens.ok_or(ApiError::NoTokens)?;
    let total = start.elapsed();
    Ok(ModelMetrics {
        ttft: Some(total),
        generation: Some(Duration::ZERO),
        total: Some(total),
        tokens,
        reasoning: reasoning_tokens(&usage),
        prompt_tokens: usage.prompt_tokens.unwrap_or(0),
        chunks: 0,
        stream: false,
    })
}
