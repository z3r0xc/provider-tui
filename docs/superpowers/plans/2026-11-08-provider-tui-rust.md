# Provider TUI Rust Rewrite Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Python provider checker with a native Rust fullscreen TUI while preserving provider/model checks and adding safe, actionable error handling.

**Architecture:** Ratatui renders immutable application state; Crossterm supplies keyboard events. Tokio tasks perform Reqwest requests and report through one channel. Configuration, networking, application state and rendering remain separate.

**Tech Stack:** Rust 1.97.1, Ratatui 0.30, Crossterm 0.29, Tokio 1, Reqwest 0.13 with rustls, Clap 4, Serde 1, Serde JSON 1.

## Global Constraints

- Command name: `provider-tui`.
- Preserve `--base-url`, `--api-key`, `--provider`, `--providers-file`, `--config`, `--models`, `--prompt`, `--max-tokens`, `--concurrency`, `--timeout` and existing short variants.
- Preserve `PROVIDER_TUI_CONFIG`, `PROVIDER_API_KEY` and `~/.provider_tui.json` compatibility.
- Config JSON remains an array of `name`, `base_url`, `api_key` objects.
- Fullscreen TUI requires an interactive terminal; no separate CI/plain mode.
- No automatic retries, telemetry, run history or report export.
- Never port the hardcoded API key. Never print or commit a full API key.
- `401 invalid_api_key` must produce «API-ключ недействителен. Отредактируйте провайдера.» and must not cancel other providers.
- TPS is completion tokens divided by total end-to-end time.
- Delete Python only after functional parity and the real-TUI smoke test.
- Run `assay` before every commit; never lower its threshold or skip a failing check.

---

### Task 1: Cargo scaffold and safe configuration

**Files:**
- Create: `Cargo.toml`, `.gitignore`, `src/lib.rs`, `src/config.rs`, `tests/config.rs`
- Include in commit: `docs/superpowers/specs/2026-11-08-provider-tui-rust-design.md`

**Interfaces:**
- Produces: `Provider { name, base_url, api_key }`, `Provider::validate`, `Provider::masked_key`, `Provider::endpoint`, `provider_name`, `load_store`, `save_store`, `ConfigError`.
- `load_store(path: &Path) -> Result<Vec<Provider>, ConfigError>` returns an empty list only when the file is absent.
- `save_store(path: &Path, providers: &[Provider]) -> Result<(), ConfigError>` validates all entries and atomically replaces the file.

- [ ] **Step 1: Add the manifest and failing configuration tests**

`Cargo.toml`:

```toml
[package]
name = "provider-tui"
version = "0.2.0"
edition = "2024"
description = "Fullscreen health checker for OpenAI-compatible providers"
license = "MIT"

[dependencies]
clap = { version = "4", features = ["derive"] }
crossterm = { version = "0.29", features = ["event-stream"] }
dirs = "6"
futures-util = "0.3"
ratatui = "0.30"
reqwest = { version = "0.13", default-features = false, features = ["json", "stream", "rustls-tls"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread", "sync", "time"] }
```

`.gitignore`:

```gitignore
/target/
/.metrics/
/.belief_map.sexp
/lcov.info
/venv/
*.egg-info/
```

Before the first gate, verify `cargo llvm-cov --version`. If the subcommand is absent, install the standard coverage tool once with `cargo install cargo-llvm-cov --locked`. Every `coverage: run` call below must generate `lcov.info`; plain `cargo test` alone is not a coverage command.

`tests/config.rs`:

```rust
use provider_tui::config::{load_store, provider_name, save_store, Provider};
use std::{fs, path::PathBuf};

fn temp_config(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("provider-tui-{}-{name}.json", std::process::id()))
}

#[test]
fn masks_ascii_keys_without_exposing_the_middle() {
    let provider = Provider {
        name: "samp".into(),
        base_url: "https://api.samp.team/v1".into(),
        api_key: "12345678-secret-tail".into(),
    };
    assert_eq!(provider.masked_key(), "12345678…tail");
    assert_eq!(provider.endpoint("models").unwrap().as_str(), "https://api.samp.team/v1/models");
}

#[test]
fn missing_store_is_empty_and_saved_store_round_trips() {
    let path = temp_config("round-trip");
    let _ = fs::remove_file(&path);
    assert!(load_store(&path).unwrap().is_empty());
    let providers = vec![Provider {
        name: "local".into(),
        base_url: "http://127.0.0.1:8080/v1".into(),
        api_key: "test-only-key".into(),
    }];
    save_store(&path, &providers).unwrap();
    assert_eq!(load_store(&path).unwrap(), providers);
    fs::remove_file(path).unwrap();
}

#[test]
fn missing_name_is_derived_from_the_base_url() {
    let path = temp_config("derived-name");
    fs::write(&path, "[{\"base_url\":\"https://api.example.com/v1\",\"api_key\":\"test-only-key\"}]").unwrap();
    let providers = load_store(&path).unwrap();
    assert_eq!(providers[0].name, "example");
    fs::remove_file(path).unwrap();
}

#[test]
fn derives_stable_names_and_rejects_userinfo() {
    assert_eq!(provider_name("https://api.example.com/v1"), "example");
    assert_eq!(provider_name("http://127.0.0.1:8080/v1"), "127.0.0.1");
    let invalid = Provider {
        name: "bad".into(),
        base_url: "https://user:secret@example.com/v1".into(),
        api_key: "test-only-key".into(),
    };
    assert!(invalid.validate().is_err());
}
```

- [ ] **Step 2: Verify the tests are red**

Run: `cargo test --test config`
Expected: compilation fails because `provider_tui::config` does not exist.

- [ ] **Step 3: Implement the configuration boundary**

`src/lib.rs`:

```rust
pub mod config;
```

Implement all public items in `src/config.rs`. Required implementation rules:

```rust
use reqwest::Url;
use serde::{Deserialize, Serialize};
use std::{fmt, fs, io, path::Path};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provider {
    #[serde(default)]
    pub name: String,
    pub base_url: String,
    pub api_key: String,
}

impl Provider {
    pub fn masked_key(&self) -> String {
        if !self.api_key.is_ascii() || self.api_key.len() <= 14 {
            return "***".into();
        }
        format!("{}…{}", &self.api_key[..8], &self.api_key[self.api_key.len() - 4..])
    }

    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.name.trim().is_empty() || self.api_key.trim().is_empty() {
            return Err(ConfigError::Invalid("name and API key must not be empty".into()));
        }
        if self.api_key.chars().any(char::is_whitespace) {
            return Err(ConfigError::Invalid("API key must not contain whitespace".into()));
        }
        let url = Url::parse(self.base_url.trim())
            .map_err(|_| ConfigError::Invalid("base URL is invalid".into()))?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(ConfigError::Invalid("base URL must be an HTTP(S) origin and path without userinfo, query or fragment".into()));
        }
        Ok(())
    }

    pub fn endpoint(&self, suffix: &str) -> Result<Url, ConfigError> {
        self.validate()?;
        let mut url = Url::parse(self.base_url.trim())
            .map_err(|_| ConfigError::Invalid("base URL is invalid".into()))?;
        let path = format!("{}/{}", url.path().trim_end_matches('/'), suffix.trim_start_matches('/'));
        url.set_path(&path);
        Ok(url)
    }
}

#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    Json(serde_json::Error),
    Invalid(String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "configuration I/O failed: {error}"),
            Self::Json(error) => write!(f, "configuration JSON is invalid: {error}"),
            Self::Invalid(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ConfigError {}
impl From<io::Error> for ConfigError {
    fn from(value: io::Error) -> Self { Self::Io(value) }
}
impl From<serde_json::Error> for ConfigError {
    fn from(value: serde_json::Error) -> Self { Self::Json(value) }
}

pub fn provider_name(base_url: &str) -> String {
    let parsed = Url::parse(base_url).ok();
    let host = parsed.as_ref().and_then(Url::host_str).unwrap_or(base_url);
    let host = host.trim_matches(['[', ']']).strip_prefix("api.").unwrap_or(host);
    let name = if host.parse::<std::net::IpAddr>().is_ok() || host == "localhost" {
        host
    } else {
        host.split('.').next().unwrap_or(host)
    };
    if name.is_empty() { "provider".into() } else { name.into() }
}

pub fn load_store(path: &Path) -> Result<Vec<Provider>, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    let mut providers: Vec<Provider> = serde_json::from_str(&text)?;
    for provider in &mut providers {
        if provider.name.trim().is_empty() {
            provider.name = provider_name(&provider.base_url);
        }
        provider.validate()?;
    }
    Ok(providers)
}

pub fn save_store(path: &Path, providers: &[Provider]) -> Result<(), ConfigError> {
    for provider in providers { provider.validate()?; }
    if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
    let temporary = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(providers)? + "\n";
    fs::write(&temporary, body)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temporary, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(temporary, path)?;
    Ok(())
}
```

- [ ] **Step 4: Verify the tests are green**

Run: `cargo test --test config`
Expected: all four tests pass.

- [ ] **Step 5: Run the gate and commit**

Run `assay` with paths `src/config.rs,tests/config.rs`, threshold `10`, coverage `run`, coverage command `cargo llvm-cov --test config --lcov --output-path lcov.info`, duplication enabled and mutation `scan`. Fix every finding before staging.

```bash
git add Cargo.toml Cargo.lock .gitignore src/lib.rs src/config.rs tests/config.rs docs/superpowers/specs/2026-11-08-provider-tui-rust-design.md
git commit -m "feat(config): add safe provider storage"
```

---

### Task 2: Typed HTTP errors and model discovery

**Files:**
- Create: `src/api.rs`, `tests/api.rs`, `tests/common/mod.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: `Provider::endpoint` and `Provider::validate` from Task 1.
- Produces: `ApiError`, `ApiError::code`, `build_client`, `fetch_models`.
- `build_client(timeout: Duration) -> Result<reqwest::Client, ApiError>`.
- `fetch_models(client: &Client, provider: &Provider, filters: &[String]) -> impl Future<Output = Result<Vec<String>, ApiError>>`.

- [ ] **Step 1: Add a local HTTP server and failing 401/filter tests**

`tests/common/mod.rs` starts a local server. Each three string slices are one response: status line, content type and body. It reads the complete request, including a JSON POST body, before responding. No external service or real credential is allowed.

```rust
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::{SocketAddr, TcpListener},
    thread::{self, JoinHandle},
};

pub struct MockServer {
    address: SocketAddr,
    thread: Option<JoinHandle<()>>,
}

impl MockServer {
    pub fn start(responses: Vec<&str>) -> Self {
        assert_eq!(responses.len() % 3, 0, "each response needs status, content type and body");
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let responses: Vec<String> = responses.into_iter().map(str::to_owned).collect();
        let thread = thread::spawn(move || {
            for response in responses.chunks_exact(3) {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut content_length = 0usize;
                loop {
                    let mut line = String::new();
                    reader.read_line(&mut line).unwrap();
                    if line == "\r\n" || line.is_empty() { break; }
                    if let Some((name, value)) = line.split_once(':') {
                        if name.eq_ignore_ascii_case("content-length") {
                            content_length = value.trim().parse().unwrap();
                        }
                    }
                }
                let mut request_body = vec![0; content_length];
                reader.read_exact(&mut request_body).unwrap();
                let body = &response[2];
                let head = format!(
                    "{}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    response[0], response[1], body.len()
                );
                stream.write_all(head.as_bytes()).unwrap();
                stream.write_all(body.as_bytes()).unwrap();
            }
        });
        Self { address, thread: Some(thread) }
    }

    pub fn address(&self) -> SocketAddr { self.address }

    pub fn finish(mut self) {
        self.thread.take().unwrap().join().unwrap();
    }
}
```

`tests/api.rs`:

```rust
mod common;
use common::MockServer;
use provider_tui::{api::{build_client, fetch_models, ApiError}, config::Provider};
use std::time::Duration;

fn provider(address: std::net::SocketAddr) -> Provider {
    Provider {
        name: "samp".into(),
        base_url: format!("http://{address}/v1"),
        api_key: "test-only-invalid-key".into(),
    }
}

#[tokio::test]
async fn invalid_api_key_is_actionable_and_keeps_its_code() {
    let server = MockServer::start(vec!["HTTP/1.1 401 Unauthorized", "application/json", "{\"error\":{\"code\":\"invalid_api_key\",\"message\":\"API-ключ недействителен.\"}}"]);
    let error = fetch_models(&build_client(Duration::from_secs(2)).unwrap(), &provider(server.address()), &[]).await.unwrap_err();
    assert_eq!(error.code(), Some("invalid_api_key"));
    assert_eq!(error.to_string(), "API-ключ недействителен. Отредактируйте провайдера.");
    server.finish();
}

#[tokio::test]
async fn model_filters_are_case_insensitive() {
    let server = MockServer::start(vec!["HTTP/1.1 200 OK", "application/json", "{\"data\":[{\"id\":\"Kimi-K3\"},{\"id\":\"glm-5\"},{\"id\":\"kimi-mini\"}]}"]);
    let filters = vec!["kimi".into()];
    let models = fetch_models(&build_client(Duration::from_secs(2)).unwrap(), &provider(server.address()), &filters).await.unwrap();
    assert_eq!(models, vec!["Kimi-K3", "kimi-mini"]);
    server.finish();
}
```

- [ ] **Step 2: Verify both tests fail**

Run: `cargo test --test api`
Expected: compilation fails because `provider_tui::api` does not exist.

- [ ] **Step 3: Implement bounded error-body parsing and discovery**

Export `pub mod api;` from `src/lib.rs`. Use these exact error variants and display behavior:

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ApiError {
    Http { status: u16, code: Option<String>, message: String },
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
```

For `401` plus `invalid_api_key`, display exactly the required Russian message. For other HTTP responses, display status, code when present and the server message. Read at most 16 KiB of an error body using `Response::chunk`; do not call unbounded `Response::text`.

Deserialize this private envelope:

```rust
#[derive(serde::Deserialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(serde::Deserialize)]
struct ErrorBody {
    code: Option<String>,
    message: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
}
```

Map Reqwest errors by `is_timeout`, `is_connect`, `is_decode` and the source chain. The source chain is used only to classify TLS/certificate failures; displayed messages must not include request headers. Configure total timeout and `connect_timeout = min(timeout, 15s)` in `build_client`.

Model discovery uses this shape and sorts IDs before filtering:

```rust
#[derive(serde::Deserialize)]
struct ModelsResponse {
    data: Vec<ModelEntry>,
}

#[derive(serde::Deserialize)]
struct ModelEntry {
    id: String,
}
```

- [ ] **Step 4: Verify both tests pass**

Run: `cargo test --test api`
Expected: 401 mapping and filtering tests pass without internet access.

- [ ] **Step 5: Run the gate and commit**

Run `assay` on `src/api.rs,tests/api.rs,tests/common/mod.rs` with coverage `run`, coverage command `cargo llvm-cov --test api --lcov --output-path lcov.info`, duplication enabled and mutation `scan`.

```bash
git add src/lib.rs src/api.rs tests/api.rs tests/common/mod.rs
git commit -m "feat(api): explain provider discovery failures"
```

---

### Task 3: Metrics, SSE streaming and plain fallback

**Files:**
- Modify: `src/api.rs`
- Create: `tests/streaming.rs`

**Interfaces:**
- Produces: `ModelMetrics`, `CheckOptions`, `ModelProgress`, `test_model`.
- `ModelMetrics::tps() -> Option<f64>` uses `tokens / total`.
- `test_model(client, provider, model, options, progress) -> Result<ModelMetrics, ApiError>` sends `Started` and `Chunk` events and performs plain fallback only when the stream produced neither chunks nor usage tokens.

- [ ] **Step 1: Write failing metric and SSE tests**

`tests/streaming.rs` reuses `tests/common/mod.rs` and covers:

```rust
mod common;
use common::MockServer;
use provider_tui::{
    api::{build_client, test_model, CheckOptions, ModelMetrics, ModelProgress},
    config::Provider,
};
use std::{net::SocketAddr, time::Duration};

fn provider(address: SocketAddr) -> Provider {
    Provider {
        name: "local".into(),
        base_url: format!("http://{address}/v1"),
        api_key: "test-only-key".into(),
    }
}

#[test]
fn tps_uses_total_end_to_end_time() {
    let metrics = ModelMetrics {
        total: Some(Duration::from_secs(4)),
        tokens: 100,
        ..ModelMetrics::default()
    };
    assert_eq!(metrics.tps(), Some(25.0));
}

#[tokio::test]
async fn parses_chunked_sse_usage_and_reasoning() {
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"reasoning_content\":\"think\"}}]}\n\ndata: {\"usage\":{\"completion_tokens\":12,\"prompt_tokens\":3,\"completion_tokens_details\":{\"reasoning_tokens\":5}}}\n\ndata: [DONE]\n\n";
    let server = MockServer::start(vec!["HTTP/1.1 200 OK", "text/event-stream", body]);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let result = test_model(
        &build_client(Duration::from_secs(2)).unwrap(),
        &provider(server.address()),
        "test-model",
        &CheckOptions { prompt: "ping".into(), max_tokens: 32 },
        &tx,
    ).await.unwrap();
    assert_eq!(result.tokens, 12);
    assert_eq!(result.reasoning, 5);
    assert_eq!(result.prompt_tokens, 3);
    assert_eq!(result.chunks, 2);
    assert!(result.ttft.is_some());
    assert!(matches!(rx.recv().await, Some(ModelProgress::Started)));
    server.finish();
}

#[tokio::test]
async fn empty_stream_falls_back_to_plain_usage() {
    let server = MockServer::start(vec![
        "HTTP/1.1 200 OK", "text/event-stream", "data: [DONE]\n\n",
        "HTTP/1.1 200 OK", "application/json", "{\"choices\":[{\"message\":{\"content\":\"ok\"}}],\"usage\":{\"completion_tokens\":7,\"prompt_tokens\":2}}",
    ]);
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    let result = test_model(
        &build_client(Duration::from_secs(2)).unwrap(),
        &provider(server.address()),
        "test-model",
        &CheckOptions { prompt: "ping".into(), max_tokens: 32 },
        &tx,
    ).await.unwrap();
    assert_eq!(result.tokens, 7);
    assert!(!result.stream);
    assert_eq!(result.ttft, result.total);
    server.finish();
}
```

- [ ] **Step 2: Verify metric, SSE and fallback tests fail**

Run: `cargo test --test streaming`
Expected: compilation fails because metrics and `test_model` are absent.

- [ ] **Step 3: Implement metrics and bounded SSE line decoding**

Use these data shapes:

```rust
#[derive(Clone, Debug, PartialEq)]
pub struct ModelMetrics {
    pub ttft: Option<std::time::Duration>,
    pub generation: Option<std::time::Duration>,
    pub total: Option<std::time::Duration>,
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
            (tokens, Some(total)) if tokens > 0 && !total.is_zero() => Some(tokens as f64 / total.as_secs_f64()),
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
    Chunk { chunks: u64, ttft: Option<std::time::Duration> },
}
```

Decode SSE with a `Vec<u8>` pending buffer. Search newline bytes, remove complete lines, accept `\\r\\n`, ignore malformed JSON, and process the final unterminated line. This avoids corrupting UTF-8 split across network chunks. Parse only `data:` lines and stop at `[DONE]`.

Count a chunk only when `delta.content` or `delta.reasoning_content` is nonempty. Set TTFT on the first such chunk. Use `completion_tokens_details.reasoning_tokens`, then top-level `reasoning_tokens`. When usage is absent, estimate completion tokens by chunks. If neither chunks nor tokens exist after the stream, run `plain_test`; plain responses without usage return `NoTokens`.

- [ ] **Step 4: Verify all streaming tests pass**

Run: `cargo test --test streaming`
Expected: TPS, SSE usage/reasoning and fallback tests pass.

- [ ] **Step 5: Run the gate and commit**

Run `assay` on `src/api.rs,tests/streaming.rs` with coverage `run`, coverage command `cargo llvm-cov --test streaming --lcov --output-path lcov.info`, duplication enabled and mutation `run`, test command `cargo test --test streaming`, maximum 25 sites.

```bash
git add src/api.rs tests/streaming.rs
git commit -m "feat(metrics): measure streamed model checks"
```

---

### Task 4: Provider management state and keyboard forms

**Files:**
- Create: `src/app.rs`, `tests/app_state.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: `Provider`, `ModelMetrics`, `ApiError`.
- Produces: `App`, `App::new`, `App::handle_key`, `AppAction`, `Screen`, `ProviderForm`, `ResultEntry`, `RunOptions`.
- `handle_key(KeyEvent) -> AppAction` never performs I/O.

- [ ] **Step 1: Write failing keyboard and editing tests**

`tests/app_state.rs`:

```rust
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use provider_tui::{app::{App, AppAction, RunOptions, Screen}, config::Provider};
use std::path::PathBuf;

fn app() -> App {
    App::new(
        vec![Provider { name: "samp".into(), base_url: "https://api.samp.team/v1".into(), api_key: "old-invalid-key".into() }],
        PathBuf::from("test-config.json"),
        RunOptions::default(),
    )
}

fn press(app: &mut App, code: KeyCode) -> AppAction {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
}

#[test]
fn edit_replaces_the_invalid_key_and_requests_save() {
    let mut app = app();
    assert_eq!(press(&mut app, KeyCode::Char('e')), AppAction::None);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Char('u'));
    for character in "new-valid-key".chars() { press(&mut app, KeyCode::Char(character)); }
    assert_eq!(press(&mut app, KeyCode::Enter), AppAction::SaveConfig);
    assert_eq!(app.providers[0].api_key, "new-valid-key");
    assert_eq!(app.screen, Screen::Providers);
}

#[test]
fn selection_and_delete_keep_the_cursor_valid() {
    let mut app = app();
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(press(&mut app, KeyCode::Enter), AppAction::None);
    press(&mut app, KeyCode::Char(' '));
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(press(&mut app, KeyCode::Char('y')), AppAction::SaveConfig);
    assert!(app.providers.is_empty());
    assert_eq!(app.provider_cursor, 0);
}
```

- [ ] **Step 2: Verify the state tests fail**

Run: `cargo test --test app_state`
Expected: compilation fails because `provider_tui::app` does not exist.

- [ ] **Step 3: Implement the state machine**

Use these public shapes:

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Providers,
    Running,
    Details(usize),
    Summary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppAction {
    None,
    Quit,
    StartRun,
    CancelRun,
    SaveConfig,
}

#[derive(Clone, Debug)]
pub struct RunOptions {
    pub filters: Vec<String>,
    pub prompt: String,
    pub max_tokens: u32,
    pub concurrency: usize,
    pub timeout: std::time::Duration,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            filters: Vec::new(),
            prompt: "Напиши один короткий абзац о будущем искусственного интеллекта.".into(),
            max_tokens: 128,
            concurrency: 3,
            timeout: std::time::Duration::from_secs(120),
        }
    }
}
```

Implement provider form fields `name`, `base_url`, `api_key`; `Tab` cycles fields, `Ctrl+U` clears the active field, `Esc` cancels, `Enter` validates and returns `SaveConfig`. The test uses `Ctrl+U` with `KeyModifiers::NONE` represented by plain `u`; accept both `Ctrl+u` and plain `u` only when a form modal is active.

Provider keys: `Up/Down`, `Space`, `a`, `e`, `d`, `Enter`, `q`. Delete requires `y`; `n` and `Esc` cancel. Result keys: `Up/Down`, `Enter`, `Esc`; `r` repeats from Summary. `Ctrl+C` always returns `Quit`.

Define `pub enum RunStatus { Waiting, Running, Done, Error }`. `ResultEntry` stores public `provider`, `model`, `status`, `metrics`, `error`, `started_at` and `last_chunk_at` fields. `ResultEntry::new(provider: String, model: String) -> Self` initializes `Waiting`, default metrics, no error and no timestamps. `App` exposes `pub providers`, `pub provider_cursor`, `pub results` and `pub screen` so rendering and behavior tests read the same state as the binary. Selection is a private `Vec<bool>` aligned with providers; deletion removes the matching flag.

- [ ] **Step 4: Verify the state tests pass**

Run: `cargo test --test app_state`
Expected: edit and selection/delete tests pass.

- [ ] **Step 5: Run the gate and commit**

Run `assay` on `src/app.rs,tests/app_state.rs` with coverage `run`, coverage command `cargo llvm-cov --test app_state --lcov --output-path lcov.info`, duplication enabled and mutation `scan`.

```bash
git add src/lib.rs src/app.rs tests/app_state.rs
git commit -m "feat(app): manage providers with keyboard forms"
```

---

### Task 5: Async orchestration and failure isolation

**Files:**
- Modify: `src/app.rs`, `src/api.rs`
- Create: `tests/orchestration.rs`

**Interfaces:**
- Consumes: `build_client`, `fetch_models`, `test_model`, `AppAction::StartRun`.
- Produces: `ApiEvent`, `round_robin_models`, `App::start_run`, `App::apply_api_event`, `App::cancel_tasks`, `App::run_terminal`.
- `round_robin_models(groups: &[Vec<String>]) -> Vec<(usize, String)>` returns `(provider_index, model)` pairs and is the single ordering source for spawned checks.

- [ ] **Step 1: Write the failing two-provider isolation test**

Start one mock returning the known 401 envelope and another returning models plus successful SSE. Build an `App` with both providers, start the run and drain events until `Screen::Summary`.

```rust
mod common;
use common::MockServer;
use provider_tui::{
    api::ApiError,
    app::{round_robin_models, App, RunOptions, RunStatus, Screen},
    config::Provider,
};
use std::{net::SocketAddr, path::PathBuf, time::Duration};

fn provider_for(name: &str, address: SocketAddr) -> Provider {
    Provider {
        name: name.into(),
        base_url: format!("http://{address}/v1"),
        api_key: "test-only-key".into(),
    }
}

#[tokio::test]
async fn invalid_provider_does_not_cancel_a_healthy_provider() {
    let unauthorized = MockServer::start(vec!["HTTP/1.1 401 Unauthorized", "application/json", "{\"error\":{\"code\":\"invalid_api_key\",\"message\":\"API-ключ недействителен.\"}}"]);
    let healthy = MockServer::start(vec![
        "HTTP/1.1 200 OK", "application/json", "{\"data\":[{\"id\":\"healthy-model\"}]}",
        "HTTP/1.1 200 OK", "text/event-stream", "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: {\"usage\":{\"completion_tokens\":2}}\n\ndata: [DONE]\n\n",
    ]);
    let mut app = App::new(vec![provider_for("bad", unauthorized.address()), provider_for("good", healthy.address())], PathBuf::from("unused.json"), RunOptions::default());
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    app.start_run(tx);
    while app.screen != Screen::Summary {
        let event = tokio::time::timeout(Duration::from_secs(3), rx.recv()).await.unwrap().unwrap();
        app.apply_api_event(event);
    }
    assert!(app.results.iter().any(|row| row.provider == "bad" && row.error.as_ref().and_then(ApiError::code) == Some("invalid_api_key")));
    assert!(app.results.iter().any(|row| row.provider == "good" && row.status == RunStatus::Done));
    unauthorized.finish();
    healthy.finish();
}

#[test]
fn model_queue_alternates_providers_before_repeating_one() {
    let groups = vec![vec!["a1".into(), "a2".into()], vec!["b1".into(), "b2".into()]];
    let order = round_robin_models(&groups);
    let labels: Vec<&str> = order.iter().map(|(_, model)| model.as_str()).collect();
    assert_eq!(labels, vec!["a1", "b1", "a2", "b2"]);
    assert_eq!(order.iter().map(|(provider, _)| *provider).collect::<Vec<_>>(), vec![0, 1, 0, 1]);
}
```

- [ ] **Step 2: Verify the isolation test fails**

Run: `cargo test --test orchestration`
Expected: compilation fails because orchestration methods and events are absent.

- [ ] **Step 3: Implement channel-driven execution**

Define:

```rust
#[derive(Debug)]
pub enum ApiEvent {
    ModelsLoaded { provider: String, result: Result<Vec<String>, ApiError> },
    ModelStarted { provider: String, model: String },
    ModelChunk { provider: String, model: String, chunks: u64, ttft: Option<std::time::Duration> },
    ModelFinished { provider: String, model: String, result: Result<ModelMetrics, ApiError> },
}
```

`start_run` spawns all discovery tasks and stores their `JoinHandle`s. Once every provider has reported discovery, create result rows in round-robin order and spawn all model tasks. Each model task acquires one fair Tokio semaphore permit before sending `ModelStarted`.

Every task sends its final event even on error. `apply_api_event` updates exactly the matching provider/model row and moves to Summary only when discovery is complete and every row is terminal. Provider discovery failure creates one error row with model `—` so its details remain reachable.

`cancel_tasks` aborts all stored handles and clears them. `run_terminal` owns a Crossterm `EventStream`, a 100 ms Tokio interval and the API receiver. Its `tokio::select!` branches handle keyboard input, API events and redraw ticks. `Quit` and `CancelRun` call `cancel_tasks`; all exits return after terminal restoration is delegated to Task 7.

- [ ] **Step 4: Verify isolation and ordering**

Run: `cargo test --test orchestration`
Expected: bad provider shows `invalid_api_key`, good provider finishes, ordering is round-robin.

- [ ] **Step 5: Run the gate and commit**

Run `assay` on `src/app.rs,src/api.rs,tests/orchestration.rs` with coverage `run`, coverage command `cargo llvm-cov --test orchestration --lcov --output-path lcov.info`, duplication enabled and mutation `run`, test command `cargo test --test orchestration`, maximum 25 sites.

```bash
git add src/app.rs src/api.rs tests/orchestration.rs
git commit -m "feat(run): isolate concurrent provider failures"
```

---

### Task 6: Ratatui dashboard, details and summary

**Files:**
- Create: `src/ui.rs`, `tests/ui_render.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: read-only `&App` state.
- Produces: `pub fn render(frame: &mut ratatui::Frame, app: &App)`.

- [ ] **Step 1: Write failing rendering tests**

Use `TestBackend::new(110, 32)` and `Terminal::new(backend)`. Convert buffer cells to text only for assertions about consumer-visible content.

```rust
use provider_tui::{
    api::{ApiError, ModelMetrics},
    app::{App, ResultEntry, RunOptions, RunStatus, Screen},
    config::Provider,
    ui::render,
};
use ratatui::{backend::TestBackend, Terminal};
use std::{path::PathBuf, time::Duration};

fn base_app() -> App {
    App::new(
        vec![Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "12345678-secret-tail".into(),
        }],
        PathBuf::from("unused.json"),
        RunOptions::default(),
    )
}

fn app_with_successful_result() -> App {
    let mut app = base_app();
    let mut row = ResultEntry::new("local".into(), "healthy-model".into());
    row.status = RunStatus::Done;
    row.metrics = ModelMetrics {
        ttft: Some(Duration::from_millis(100)),
        generation: Some(Duration::from_secs(3)),
        total: Some(Duration::from_secs(4)),
        tokens: 100,
        ..ModelMetrics::default()
    };
    app.results.push(row);
    app.screen = Screen::Running;
    app
}

fn app_with_error(message: &str) -> App {
    let mut app = base_app();
    let mut row = ResultEntry::new("samp".into(), "—".into());
    row.status = RunStatus::Error;
    row.error = Some(ApiError::InvalidResponse(message.into()));
    app.results.push(row);
    app.screen = Screen::Details(0);
    app
}

fn render_text(app: &App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| render(frame, app)).unwrap();
    terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn dashboard_shows_metrics_and_never_the_full_key() {
    let app = app_with_successful_result();
    let text = render_text(&app, 110, 32);
    assert!(text.contains("healthy-model"));
    assert!(text.contains("25.0"));
    assert!(text.contains("TTFT"));
    assert!(!text.contains("12345678-secret-tail"));
}

#[test]
fn details_show_the_complete_actionable_error() {
    let app = app_with_error("API-ключ недействителен. Отредактируйте провайдера. Повторный запрос не изменит отказ сервера.");
    let text = render_text(&app, 90, 24);
    assert!(text.contains("API-ключ недействителен"));
    assert!(text.contains("Повторный запрос не изменит отказ сервера"));
}

#[test]
fn tiny_terminal_gets_a_resize_hint() {
    let text = render_text(&app_with_successful_result(), 40, 8);
    assert!(text.contains("Увеличьте окно терминала"));
}
```

- [ ] **Step 2: Verify rendering tests fail**

Run: `cargo test --test ui_render`
Expected: compilation fails because `provider_tui::ui` does not exist.

- [ ] **Step 3: Implement all screens**

Use a vertical `Length(3), Min(5), Length(2)` dashboard layout. Render header metrics, a table and a key footer. Table columns are provider, model, status, TTFT, generation, tokens, reasoning, TPS and a 14-cell speed bar. Waiting, running, done and error use `⏳`, `●`, `✔`, `✖` plus different styles.

Use `Table::new(rows, constraints)`, `Row`, `Cell`, `Paragraph`, `Block::bordered`, `Wrap` and `Layout`. The selected result row receives a distinct background. `Details(index)` uses wrapping text rather than truncation. Summary lists each provider's best model and the overall top three. Provider and form screens include masked keys and visible field focus.

When `frame.area().width < 60 || frame.area().height < 12`, render exactly one centered `Paragraph` containing `Увеличьте окно терминала` instead of clipping widgets.

No network, filesystem or key handling belongs in `ui.rs`.

- [ ] **Step 4: Verify rendering tests pass**

Run: `cargo test --test ui_render`
Expected: dashboard, complete error details and resize hint tests pass.

- [ ] **Step 5: Run the gate and commit**

Run `assay` on `src/ui.rs,tests/ui_render.rs` with coverage `run`, coverage command `cargo llvm-cov --test ui_render --lcov --output-path lcov.info`, duplication enabled and mutation `scan`.

```bash
git add src/lib.rs src/ui.rs tests/ui_render.rs
git commit -m "feat(ui): render responsive provider dashboard"
```

---

### Task 7: CLI compatibility and terminal lifecycle

**Files:**
- Create: `src/cli.rs`, `src/main.rs`, `tests/cli.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Consumes: all previous modules.
- Produces: `Cli`, `resolve_providers`, `main` binary entry point.

- [ ] **Step 1: Write failing CLI tests**

`tests/cli.rs`:

```rust
use provider_tui::cli::{resolve_providers, Cli};
use clap::Parser;

#[test]
fn repeated_provider_flags_keep_their_pairs() {
    let cli = Cli::try_parse_from([
        "provider-tui",
        "--provider", "https://one.example/v1", "key-one",
        "--provider", "https://two.example/v1", "key-two",
        "--models", "kimi", "glm",
        "-c", "5",
    ]).unwrap();
    let providers = resolve_providers(&cli).unwrap();
    assert_eq!(providers.len(), 2);
    assert_eq!(providers[0].base_url, "https://one.example/v1");
    assert_eq!(providers[1].api_key, "key-two");
    assert_eq!(cli.options().concurrency, 5);
    assert_eq!(cli.options().filters, vec!["kimi", "glm"]);
}

#[test]
fn zero_concurrency_is_rejected() {
    assert!(Cli::try_parse_from(["provider-tui", "-c", "0"]).is_err());
}

#[test]
fn duplicate_derived_names_get_stable_suffixes() {
    let cli = Cli::try_parse_from([
        "provider-tui",
        "--provider", "https://api.example.com/v1", "key-one",
        "--provider", "https://example.com/v1", "key-two",
    ]).unwrap();
    let names: Vec<_> = resolve_providers(&cli).unwrap().into_iter().map(|provider| provider.name).collect();
    assert_eq!(names, vec!["example", "example-2"]);
}
```

- [ ] **Step 2: Verify CLI tests fail**

Run: `cargo test --test cli`
Expected: compilation fails because `provider_tui::cli` does not exist.

- [ ] **Step 3: Implement parsing and the real binary**

Clap definitions must preserve current flags and defaults: prompt from the Python version, `max_tokens = 128`, `concurrency = 3`, `timeout = 120`. Reject zero/negative concurrency, zero max tokens and non-finite/non-positive timeouts. `--provider` accepts exactly two values per occurrence and may repeat.

`resolve_providers` combines file entries and repeated pairs, then uses explicit base URL/key fallback when no pair/file entries exist. Missing required credentials produce a validation error, never the old hardcoded key. Apply stable `-2`, `-3` suffixes after all entries are loaded.

`src/main.rs` uses synchronous `ratatui::run` for automatic terminal restoration and creates one Tokio runtime inside its closure:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = <provider_tui::cli::Cli as clap::Parser>::parse();
    let mut app = provider_tui::cli::into_app(cli)?;
    ratatui::run(|terminal| {
        let runtime = tokio::runtime::Runtime::new()?;
        runtime.block_on(app.run_terminal(terminal))
    })?;
    Ok(())
}
```

Any startup error is printed before fullscreen initialization. Runtime errors are sanitized and returned only after `ratatui::run` restores the terminal.

- [ ] **Step 4: Verify CLI and binary startup**

Run: `cargo test --test cli && cargo build`
Expected: CLI tests pass and `target/debug/provider-tui` builds without warnings.

- [ ] **Step 5: Run the gate and commit**

Run `assay` on `src/cli.rs,src/main.rs,tests/cli.rs` with coverage `run`, coverage command `cargo llvm-cov --test cli --lcov --output-path lcov.info`, duplication enabled and mutation `scan`.

```bash
git add src/lib.rs src/cli.rs src/main.rs tests/cli.rs Cargo.lock
git commit -m "feat(cli): launch native fullscreen provider checks"
```

---

### Task 8: End-to-end smoke, documentation and Python cutover

**Files:**
- Create: `README.md`
- Delete after smoke: `provider_tui.py`, `pyproject.toml`, `provider_tui.egg-info/`
- Modify: `docs/superpowers/specs/2026-11-08-provider-tui-rust-design.md` only if verified behavior differs from the approved design.

**Interfaces:**
- Consumes: complete Rust binary and all previous tests.
- Produces: final Python-free Rust application and verified documentation.

- [ ] **Step 1: Run the real TUI against local success and 401 servers**

Use the `MockServer` response bodies from Tasks 2, 3 and 5 in a throwaway local server. Start the actual binary with two test-only providers, one healthy and one returning `invalid_api_key`. Use desktop/browser-independent terminal observation and real key events:

```text
Down → Space → Enter → wait for Summary → Up/Down → Enter on error → Esc → r → q
```

Observe and record:

- dashboard updates without traceback;
- healthy model reaches Done;
- `samp` row reports «API-ключ недействителен. Отредактируйте провайдера.»;
- the other provider reaches Summary;
- full error details are readable;
- full keys never appear;
- `q` restores the original terminal screen and cursor.

Delete the throwaway server script and temporary configs immediately after observation.

- [ ] **Step 2: Remove the verified-old implementation and write usage docs**

Only after Step 1 passes, delete `provider_tui.py`, `pyproject.toml` and generated `provider_tui.egg-info/`. Keep `venv/`, images and unrelated user files untouched.

`README.md` must contain:

```markdown
# provider-tui

Native Rust fullscreen TUI for testing OpenAI-compatible providers.

## Install

cargo install --path .

## Run

provider-tui

Use `--help` for all flags. Existing `~/.provider_tui.json` files are supported.

## Keys

- Up/Down: navigate
- Space: select provider
- Enter: run or open details
- a/e/d: add, edit or delete provider
- Esc: back
- r: rerun results
- q or Ctrl+C: quit

## Security

API keys are masked in the UI. No key is embedded in the binary. Use `PROVIDER_API_KEY` for a direct CLI provider. HTTP 401 means the provider rejected the key; edit it in the provider screen.
```

- [ ] **Step 3: Run final static and behavioral checks**

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Expected: all commands exit 0 with no warnings. Run `cargo test` again after Python deletion to prove no test depends on it.

- [ ] **Step 4: Run the full quality gate**

Run `assay` on `src,tests` with threshold `10`, coverage `run`, coverage command `cargo llvm-cov --all-targets --lcov --output-path lcov.info`, duplication enabled and mutation `run`, test command `cargo test`, maximum 25 sites. Fix uncovered behavior, CRAP findings, duplicate structures and surviving mutants without suppressions.

- [ ] **Step 5: Commit the completed cutover**

```bash
git add README.md Cargo.toml Cargo.lock src tests docs/superpowers/specs/2026-11-08-provider-tui-rust-design.md
git add -u -- provider_tui.py pyproject.toml provider_tui.egg-info
git commit -m "feat!: replace Python checker with Rust TUI"
```

The commit body must state that Python is removed, provider config remains compatible, and the exact verification commands passed.

---

## Final traceability

- Config compatibility and secret masking: Tasks 1, 4, 7.
- Confirmed `invalid_api_key` handling: Tasks 2, 5, 6, 8.
- SSE, usage, TTFT, reasoning, end-to-end TPS and fallback: Task 3.
- Round-robin, concurrency and failure isolation: Task 5.
- Fullscreen provider management, dashboard, details and summary: Tasks 4, 6.
- CLI compatibility and terminal restoration: Task 7.
- Real-TUI verification, Python removal and documentation: Task 8.
