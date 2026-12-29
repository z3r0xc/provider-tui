use crate::{
    config::ConfigError,
    run::{ResultEntry, RunOptions, RunStatus},
    settings::SavedOptions,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryMetrics {
    pub ttft_ms: Option<u64>,
    pub generation_ms: Option<u64>,
    pub total_ms: Option<u64>,
    pub tokens: u64,
    pub reasoning: u64,
    pub prompt_tokens: u64,
    pub chunks: u64,
    pub stream: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub provider: String,
    pub model: String,
    pub status: String,
    pub metrics: HistoryMetrics,
    pub error: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub id: String,
    pub started_at_ms: u64,
    pub duration_ms: u64,
    pub options: SavedOptions,
    pub results: Vec<HistoryEntry>,
}

impl HistoryRecord {
    pub fn from_run(
        id: String,
        started_at_ms: u64,
        duration_ms: u64,
        options: &RunOptions,
        results: &[ResultEntry],
    ) -> Self {
        let results = results
            .iter()
            .map(|entry| HistoryEntry {
                provider: entry.provider.clone(),
                model: entry.model.clone(),
                status: match entry.status {
                    RunStatus::Done => "done",
                    RunStatus::Error => "error",
                    RunStatus::Running => "running",
                    RunStatus::Waiting => "waiting",
                }
                .into(),
                metrics: HistoryMetrics {
                    ttft_ms: entry.metrics.ttft.map(|value| value.as_millis() as u64),
                    generation_ms: entry
                        .metrics
                        .generation
                        .map(|value| value.as_millis() as u64),
                    total_ms: entry.metrics.total.map(|value| value.as_millis() as u64),
                    tokens: entry.metrics.tokens,
                    reasoning: entry.metrics.reasoning,
                    prompt_tokens: entry.metrics.prompt_tokens,
                    chunks: entry.metrics.chunks,
                    stream: entry.metrics.stream,
                },
                error: entry.error.as_ref().map(ToString::to_string),
            })
            .collect();
        Self {
            id,
            started_at_ms,
            duration_ms,
            options: SavedOptions::from_options(options),
            results,
        }
    }
}

pub fn export_json(path: &Path, record: &HistoryRecord) -> Result<(), ConfigError> {
    let body = serde_json::to_string_pretty(record)? + "\n";
    write_atomic(path, &body)
}

pub fn export_csv(path: &Path, record: &HistoryRecord) -> Result<(), ConfigError> {
    let mut body = String::from(
        "provider,model,status,ttft_ms,generation_ms,total_ms,tokens,reasoning,prompt_tokens,tps,error\n",
    );
    for entry in &record.results {
        let tps = match (entry.metrics.tokens, entry.metrics.total_ms) {
            (tokens, Some(total_ms)) if tokens > 0 && total_ms > 0 => {
                format!("{:.2}", tokens as f64 / total_ms as f64 * 1000.0)
            }
            _ => String::new(),
        };
        let fields = [
            csv_field(&entry.provider),
            csv_field(&entry.model),
            csv_field(&entry.status),
            entry
                .metrics
                .ttft_ms
                .map(|value| value.to_string())
                .unwrap_or_default(),
            entry
                .metrics
                .generation_ms
                .map(|value| value.to_string())
                .unwrap_or_default(),
            entry
                .metrics
                .total_ms
                .map(|value| value.to_string())
                .unwrap_or_default(),
            entry.metrics.tokens.to_string(),
            entry.metrics.reasoning.to_string(),
            entry.metrics.prompt_tokens.to_string(),
            tps,
            csv_field(entry.error.as_deref().unwrap_or("")),
        ];
        body.push_str(&fields.join(","));
        body.push('\n');
    }
    write_atomic(path, &body)
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn write_atomic(path: &Path, body: &str) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    fs::write(&temporary, body)?;
    fs::rename(temporary, path)?;
    Ok(())
}
